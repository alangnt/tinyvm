use status::{Flag, Status};

use crate::{Instruction, MachineError};

#[derive(Debug, Default)]
pub struct Machine {
    stack: Vec<u8>,
    output: Vec<u8>,
    position: usize,
    status: Status,
}

impl Machine {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn get_stack(&self) -> &Vec<u8> {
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

    fn print(&mut self) -> Result<(), MachineError> {
        match self.stack.pop() {
            None => Err(MachineError::StackUnderflow(self.position)),
            Some(byte) => {
                self.output.push(byte);
                Ok(())
            }
        }
    }

    pub fn run(&mut self, instructions: &[Instruction]) -> Result<(), MachineError> {
        // Switch as we grow the project
        self.position = 0;

        loop {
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
                Instruction::PRINT => self.print()?,
                Instruction::HALT => break,
            }

            self.position += 1;
        }

        Ok(())
    }
}
