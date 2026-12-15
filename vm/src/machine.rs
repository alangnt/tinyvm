use status::{Flag, Status};

use crate::{Instruction, MachineError};

pub const MEMORY_SIZE: usize = 65_536;
pub const PROGRAM_START: u16 = 0x0600;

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
            status: Status::new(),
            has_halted: false,
            step_count: 0,
            memory: vec![0u8; MEMORY_SIZE],
        }
    }

    pub fn get_stack(&self) -> &[u8] {
        &self.stack
    }

    pub fn get_output(&self) -> &Vec<u8> {
        &self.output
    }

    pub fn get_pc(&self) -> &u16 {
        &self.pc
    }

    pub fn get_status(&self) -> &Status {
        &self.status
    }

    pub fn get_has_halted(&self) -> bool {
        self.has_halted
    }

    pub fn get_step_count(&self) -> &usize {
        &self.step_count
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

    fn jmp(&mut self, pc: u16) {
        self.pc = pc;
    }

    fn jz(&mut self, pc: u16) {
        if self.status.is_set(Flag::Zero) {
            self.pc = pc;
        } else {
            self.pc += 1;
        }
    }

    fn jnz(&mut self, pc: u16) {
        if !self.status.is_set(Flag::Zero) {
            self.pc = pc;
        } else {
            self.pc += 1;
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

    pub fn step(&mut self, instructions: &[Instruction]) -> Result<ProgramStatus, MachineError> {
        if self.has_halted {
            return Ok(ProgramStatus::Halted);
        }

        // TODO
        let instruction = instructions
            .get(usize::from(self.pc))
            .copied()
            .ok_or(MachineError::StackUnderflow(self.pc))?;

        match instruction {
            Instruction::PUSH(byte) => self.push(byte),
            Instruction::ADD => self.add()?,
            Instruction::SUB => self.sub()?,
            Instruction::POP => self.pop()?,
            Instruction::DUP => self.dup()?,
            Instruction::SWAP => self.swap()?,
            Instruction::JMP(pc) => self.jmp(pc),
            Instruction::JZ(pc) => self.jz(pc),
            Instruction::JNZ(pc) => self.jnz(pc),
            Instruction::PRINT => self.print()?,
            Instruction::HALT => {
                self.has_halted = true;
                self.step_count += 1;
                return Ok(ProgramStatus::Halted);
            }
        }

        if !matches!(
            instruction,
            Instruction::JMP(_) | Instruction::JZ(_) | Instruction::JNZ(_)
        ) {
            self.pc += 1;
        }
        self.step_count += 1;

        Ok(ProgramStatus::Running)
    }

    pub fn run(
        &mut self,
        instructions: &[Instruction],
        limit: usize,
    ) -> Result<ProgramStatus, MachineError> {
        // Switch as we grow the project
        self.pc = 0;
        self.step_count = 0;
        self.has_halted = false;

        loop {
            if self.step_count >= limit {
                return Err(MachineError::StepLimit(limit));
            }

            let instruction_result = self.step(instructions);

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
