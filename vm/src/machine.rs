use status::{Flag, Status};

use crate::{Instruction, MachineError};

#[derive(Debug, Eq, PartialEq)]
pub enum ProgramStatus {
    Running,
    Halted,
}

#[derive(Debug, Default)]
pub struct Machine {
    stack: Vec<u8>,
    output: Vec<u8>,
    position: usize,
    status: Status,
    has_halted: bool,
    step_count: usize,
}

impl Machine {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn get_stack(&self) -> &[u8] {
        &self.stack
    }

    pub fn get_output(&self) -> &Vec<u8> {
        &self.output
    }

    pub fn get_position(&self) -> &usize {
        &self.position
    }

    pub fn get_status(&self) -> &Status {
        &self.status
    }

    pub fn get_step_count(&self) -> &usize {
        &self.step_count
    }

    fn push(&mut self, byte: u8) {
        self.stack.push(byte);
    }

    fn add(&mut self) -> Result<(), MachineError> {
        if self.stack.len() < 2 {
            Err(MachineError::StackUnderflow(self.position))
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
            Err(MachineError::StackUnderflow(self.position))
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
            Err(MachineError::StackUnderflow(self.position))
        } else {
            self.stack.pop();
            Ok(())
        }
    }

    fn dup(&mut self) -> Result<(), MachineError> {
        match self.stack.last().cloned() {
            None => Err(MachineError::StackUnderflow(self.position)),
            Some(byte) => {
                self.stack.push(byte);
                Ok(())
            }
        }
    }

    fn swap(&mut self) -> Result<(), MachineError> {
        if self.stack.len() < 2 {
            Err(MachineError::StackUnderflow(self.position))
        } else {
            let bytes: Vec<u8> = self.stack.split_off(self.stack.len() - 2);

            self.stack.push(bytes[1]);
            self.stack.push(bytes[0]);
            Ok(())
        }
    }

    fn jmp(&mut self, position: usize) {
        self.position = position;
    }

    fn jz(&mut self, position: usize) {
        if self.status.is_set(Flag::Zero) {
            self.position = position;
        } else {
            self.position += 1;
        }
    }

    fn jnz(&mut self, position: usize) {
        if !self.status.is_set(Flag::Zero) {
            self.position = position;
        } else {
            self.position += 1;
        }
    }

    fn print(&mut self) -> Result<(), MachineError> {
        match self.stack.pop() {
            None => Err(MachineError::StackUnderflow(self.position)),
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

        let instruction = instructions
            .get(self.position)
            .copied()
            .ok_or(MachineError::IndexOutOfBounds(self.position))?;

        match instruction {
            Instruction::PUSH(byte) => self.push(byte),
            Instruction::ADD => self.add()?,
            Instruction::SUB => self.sub()?,
            Instruction::POP => self.pop()?,
            Instruction::DUP => self.dup()?,
            Instruction::SWAP => self.swap()?,
            Instruction::JMP(position) => self.jmp(position),
            Instruction::JZ(position) => self.jz(position),
            Instruction::JNZ(position) => self.jnz(position),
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
            self.position += 1;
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
        self.position = 0;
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
