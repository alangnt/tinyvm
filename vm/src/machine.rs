use status::{Flag, Status};

use crate::{LoadError, MachineError, Opcode};

pub const MEMORY_SIZE: usize = 65_536;
pub const PROGRAM_START: u16 = 0x0600;
pub const MAX_PROGRAM_SIZE: usize = 64_000;
const STACK_BASE: u16 = 0x0100;
const BRANCH_TAKEN_PENALTY: u8 = 0x01;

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

#[derive(Debug, Eq, PartialEq)]
pub struct StepResult {
    pub status: ProgramStatus,
    pub cycles: u8,
}

impl StepResult {
    pub fn new(status: ProgramStatus, cycles: u8) -> Self {
        Self { status, cycles }
    }
}

#[derive(Debug)]
pub struct Machine {
    output: Vec<u8>,
    pc: u16,
    sp: u8,
    status: Status,
    has_halted: bool,
    step_count: usize,
    memory: Vec<u8>,
    cycle_count: u64,
}

impl Machine {
    pub fn new() -> Self {
        Self {
            output: vec![],
            pc: 0,
            sp: 0xFF,
            status: Status::new(),
            has_halted: false,
            step_count: 0,
            memory: vec![0u8; MEMORY_SIZE],
            cycle_count: 0,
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

    pub fn get_cycle_count(&self) -> u64 {
        self.cycle_count
    }

    pub fn read_byte(&self, address: u16) -> u8 {
        self.memory[usize::from(address)]
    }

    pub(crate) fn read_address(&self, address: u16) -> u16 {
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

    pub fn load(&mut self, program: &[u8]) -> Result<(), LoadError> {
        if program.len() > MAX_PROGRAM_SIZE {
            return Err(LoadError::ProgramTooLarge(program.len()));
        }

        for (index, byte) in program.iter().enumerate() {
            self.write_byte(*byte, PROGRAM_START.wrapping_add(index as u16));
        }

        self.set_pc(PROGRAM_START);

        Ok(())
    }

    pub fn step(&mut self) -> Result<StepResult, MachineError> {
        if self.has_halted {
            let cycles = Opcode::HALT.info().cycles;

            self.step_count += 1;
            self.cycle_count += u64::from(cycles);
            return Ok(StepResult::new(ProgramStatus::Halted, cycles));
        }

        let byte = self.read_byte(self.pc);

        let opcode = Opcode::from_byte(byte).ok_or(MachineError::InvalidOpcode(byte, self.pc))?;

        self.check_stack(opcode)?;

        let mut next_pc = self.pc.wrapping_add(u16::from(opcode.info().length));
        let mut cycles = opcode.info().cycles;

        match opcode {
            Opcode::HALT => {
                self.has_halted = true;
                self.step_count += 1;
                self.cycle_count += u64::from(cycles);
                return Ok(StepResult::new(ProgramStatus::Halted, cycles));
            }
            Opcode::PUSH => {
                let byte_to_push = self.read_byte(self.pc.wrapping_add(1));
                self.push_byte(byte_to_push)
            }
            Opcode::POP => {
                self.pop_byte();
            }
            Opcode::DUP => {
                let byte_to_push =
                    self.read_byte(STACK_BASE.wrapping_add(u16::from(self.sp.wrapping_add(1))));
                self.push_byte(byte_to_push)
            }
            Opcode::SWAP => {
                let first_byte_to_swap = self.pop_byte();
                let second_byte_to_swap = self.pop_byte();

                self.push_byte(first_byte_to_swap);
                self.push_byte(second_byte_to_swap);
            }
            Opcode::ADD => {
                let first_byte_to_swap = self.pop_byte();
                let second_byte_to_swap = self.pop_byte();

                let (sum, is_overflowing) = second_byte_to_swap.overflowing_add(first_byte_to_swap);

                self.push_byte(sum);

                // After a successful ADD
                self.status.update_zn(sum);
                self.status.assign(Flag::Carry, is_overflowing);
            }
            Opcode::SUB => {
                let first_byte_to_swap = self.pop_byte();
                let second_byte_to_swap = self.pop_byte();

                let (diff, is_underflowing) =
                    second_byte_to_swap.overflowing_sub(first_byte_to_swap);

                self.push_byte(diff);

                // After a successful SUB
                self.status.update_zn(diff);
                self.status.assign(Flag::Carry, !is_underflowing);
            }
            Opcode::LOAD => {
                let address_operand = self.read_address(self.pc.wrapping_add(1));
                let byte = self.read_byte(address_operand);

                self.push_byte(byte);
            }
            Opcode::STORE => {
                let address_operand = self.read_address(self.pc.wrapping_add(1));
                let byte = self.pop_byte();

                self.write_byte(byte, address_operand);
            }
            Opcode::JMP => next_pc = self.read_address(self.pc.wrapping_add(1)),
            Opcode::JZ => {
                if self.status.is_set(Flag::Zero) {
                    cycles = cycles.wrapping_add(BRANCH_TAKEN_PENALTY);
                    next_pc = self.read_address(self.pc.wrapping_add(1))
                }
            }
            Opcode::JNZ => {
                if !self.status.is_set(Flag::Zero) {
                    cycles = cycles.wrapping_add(BRANCH_TAKEN_PENALTY);
                    next_pc = self.read_address(self.pc.wrapping_add(1))
                }
            }
            Opcode::PRINT => {
                let byte_to_print = self.pop_byte();
                self.output.push(byte_to_print);
            }
        }

        self.pc = next_pc;
        self.step_count += 1;
        self.cycle_count += u64::from(cycles);

        Ok(StepResult::new(ProgramStatus::Running, cycles))
    }

    pub fn run(&mut self, limit: usize) -> Result<ProgramStatus, MachineError> {
        self.step_count = 0;
        self.cycle_count = 0;
        self.has_halted = false;

        loop {
            if self.step_count >= limit {
                return Err(MachineError::StepLimit(limit));
            }

            let instruction_result = self.step()?;

            if !matches!(instruction_result.status, ProgramStatus::Running) {
                return Ok(instruction_result.status);
            }
        }
    }
}

impl Default for Machine {
    fn default() -> Self {
        Self::new()
    }
}
