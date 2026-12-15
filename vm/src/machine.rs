use status::{Flag, Status};

use crate::{MachineError, Opcode};

pub const MEMORY_SIZE: usize = 65_536;
pub const PROGRAM_START: u16 = 0x0600;
const STACK_BASE: u16 = 0x0100;

fn stack_needs(opcode: Opcode) -> (u8, u8) {
    // (needed_values, needed_slots)
    match opcode {
        Opcode::PUSH | Opcode::LOAD => (0, 1),
        Opcode::DUP => (1, 1),
        Opcode::POP | Opcode::PRINT | Opcode::STORE => (1, 0),
        Opcode::SWAP | Opcode::ADD | Opcode::SUB => (2, 0),
        Opcode::JMP | Opcode::JZ | Opcode::JNZ | Opcode::HALT => (0, 0),
    }
}

#[derive(Debug, Eq, PartialEq)]
pub enum ProgramStatus {
    Running,
    Halted,
}

#[derive(Debug)]
pub struct Machine {
    stack: Vec<u8>,
    output: Vec<u8>,
    pc: u16,
    sp: u8,
    status: Status,
    has_halted: bool,
    step_count: usize,
    memory: Vec<u8>,
}

impl Machine {
    pub fn new() -> Self {
        Self {
            stack: vec![],
            output: vec![],
            pc: 0,
            sp: 0xFF,
            status: Status::new(),
            has_halted: false,
            step_count: 0,
            memory: vec![0u8; MEMORY_SIZE],
        }
    }

    fn check_stack(&self, opcode: Opcode) -> Result<(), MachineError> {
        let (needed_values, needed_slots) = stack_needs(opcode);

        if needed_values > 0xFFu8.wrapping_sub(self.sp) {
            return Err(MachineError::StackUnderflow(self.pc));
        }

        if needed_slots > self.sp {
            return Err(MachineError::StackOverflow(self.pc));
        }

        Ok(())
    }

    pub fn get_stack(&self) -> Vec<u8> {
        let mut stack: Vec<u8> = vec![];

        let number_of_values = 0xFFu16.wrapping_sub(u16::from(self.sp));
        for i in 0..number_of_values {
            let byte = self.read_byte((STACK_BASE + 0xFF) - i);
            stack.push(byte);
        }

        stack
    }

    pub fn get_output(&self) -> &Vec<u8> {
        &self.output
    }

    pub fn get_pc(&self) -> u16 {
        self.pc
    }

    pub fn get_sp(&self) -> u8 {
        self.sp
    }

    pub fn get_status(&self) -> &Status {
        &self.status
    }

    pub fn get_has_halted(&self) -> bool {
        self.has_halted
    }

    pub fn get_step_count(&self) -> usize {
        self.step_count
    }

    pub fn get_memory(&self) -> &Vec<u8> {
        &self.memory
    }

    pub fn read_byte(&self, address: u16) -> u8 {
        self.memory[usize::from(address)]
    }

    fn read_address(&self, address: u16) -> u16 {
        u16::from_le_bytes([
            self.read_byte(address),
            self.read_byte(address.wrapping_add(1)),
        ])
    }

    pub fn write_byte(&mut self, byte: u8, address: u16) {
        self.memory[usize::from(address)] = byte;
    }

    pub fn set_pc(&mut self, address: u16) {
        self.pc = address;
    }

    fn push_byte(&mut self, byte: u8) {
        self.memory[usize::from(STACK_BASE.wrapping_add(u16::from(self.sp)))] = byte;
        self.sp = self.sp.wrapping_sub(1);
    }

    fn pop_byte(&mut self) -> u8 {
        self.sp = self.sp.wrapping_add(1);
        self.memory[usize::from(STACK_BASE.wrapping_add(u16::from(self.sp)))]
    }

    pub fn load(&mut self, program: &[u8]) {
        for (index, byte) in program.iter().enumerate() {
            self.write_byte(*byte, PROGRAM_START.wrapping_add(index as u16));
        }

        self.set_pc(PROGRAM_START);
    }

    fn push(&mut self, byte: u8) {
        self.stack.push(byte);
    }

    fn add(&mut self) -> Result<(), MachineError> {
        if self.stack.len() < 2 {
            Err(MachineError::StackUnderflow(self.pc))
        } else {
            let bytes: Vec<u8> = self.stack.split_off(self.stack.len() - 2);
            let (sum, is_overflowing) = bytes[0].overflowing_add(bytes[1]);

            self.stack.push(sum);

            // After a successful ADD
            self.status.update_zn(sum);
            self.status.assign(Flag::Carry, is_overflowing);

            Ok(())
        }
    }

    fn sub(&mut self) -> Result<(), MachineError> {
        if self.stack.len() < 2 {
            Err(MachineError::StackUnderflow(self.pc))
        } else {
            let bytes: Vec<u8> = self.stack.split_off(self.stack.len() - 2);
            let (sum, is_underflowing) = bytes[0].overflowing_sub(bytes[1]);

            self.stack.push(sum);

            // After a successful SUB
            self.status.update_zn(sum);
            self.status.assign(Flag::Carry, !is_underflowing);

            Ok(())
        }
    }

    fn pop(&mut self) -> Result<(), MachineError> {
        if self.stack.is_empty() {
            Err(MachineError::StackUnderflow(self.pc))
        } else {
            self.stack.pop();
            Ok(())
        }
    }

    fn dup(&mut self) -> Result<(), MachineError> {
        match self.stack.last().cloned() {
            None => Err(MachineError::StackUnderflow(self.pc)),
            Some(byte) => {
                self.stack.push(byte);
                Ok(())
            }
        }
    }

    fn swap(&mut self) -> Result<(), MachineError> {
        if self.stack.len() < 2 {
            Err(MachineError::StackUnderflow(self.pc))
        } else {
            let bytes: Vec<u8> = self.stack.split_off(self.stack.len() - 2);

            self.stack.push(bytes[1]);
            self.stack.push(bytes[0]);
            Ok(())
        }
    }

    fn print(&mut self) -> Result<(), MachineError> {
        match self.stack.pop() {
            None => Err(MachineError::StackUnderflow(self.pc)),
            Some(byte) => {
                self.output.push(byte);
                Ok(())
            }
        }
    }

    pub fn step(&mut self) -> Result<ProgramStatus, MachineError> {
        if self.has_halted {
            return Ok(ProgramStatus::Halted);
        }

        let byte = self.read_byte(self.pc);

        let opcode = Opcode::from_byte(byte).ok_or(MachineError::InvalidOpcode(byte, self.pc))?;

        self.check_stack(opcode)?;

        let mut next_pc = self.pc.wrapping_add(u16::from(opcode.info().length));

        match opcode {
            Opcode::HALT => {
                self.has_halted = true;
                self.step_count += 1;
                return Ok(ProgramStatus::Halted);
            }
            Opcode::PUSH => {
                let byte_to_push = self.read_byte(self.pc.wrapping_add(1));
                self.push(byte_to_push)
            }
            Opcode::POP => self.pop()?,
            Opcode::DUP => self.dup()?,
            Opcode::SWAP => self.swap()?,
            Opcode::ADD => self.add()?,
            Opcode::SUB => self.sub()?,
            Opcode::LOAD => return Err(MachineError::InvalidOpcode(byte, self.pc)),
            Opcode::STORE => return Err(MachineError::InvalidOpcode(byte, self.pc)),
            Opcode::JMP => next_pc = self.read_address(self.pc.wrapping_add(1)),
            Opcode::JZ => {
                if self.status.is_set(Flag::Zero) {
                    next_pc = self.read_address(self.pc.wrapping_add(1))
                }
            }
            Opcode::JNZ => {
                if !self.status.is_set(Flag::Zero) {
                    next_pc = self.read_address(self.pc.wrapping_add(1))
                }
            }
            Opcode::PRINT => self.print()?,
        }

        self.pc = next_pc;
        self.step_count += 1;

        Ok(ProgramStatus::Running)
    }

    pub fn run(&mut self, limit: usize) -> Result<ProgramStatus, MachineError> {
        self.step_count = 0;
        self.has_halted = false;

        loop {
            if self.step_count >= limit {
                return Err(MachineError::StepLimit(limit));
            }

            let instruction_result = self.step();

            if !matches!(instruction_result, Ok(ProgramStatus::Running)) {
                return instruction_result;
            }
        }
    }
}

impl Default for Machine {
    fn default() -> Self {
        Self::new()
    }
}
