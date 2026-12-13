use std::{error::Error, fmt};

#[derive(Debug, PartialEq)]
pub enum MachineError {
    IndexOutOfBounds(usize),
    StackUnderflow(usize),
}

impl fmt::Display for MachineError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match &self {
            MachineError::IndexOutOfBounds(position) => {
                write!(f, "out of bounds at instruction {}", position)
            }
            MachineError::StackUnderflow(position) => {
                write!(f, "stack underflow at instruction {}", position)
            }
        }
    }
}

impl Error for MachineError {}

#[derive(Copy, Clone, PartialEq)]
pub enum Instruction {
    PUSH(u8),
    ADD,
    SUB,
    PRINT,
    HALT,
}

#[derive(Debug, Default)]
pub struct Machine {
    stack: Vec<u8>,
    output: Vec<u8>,
    position: usize,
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

    fn push(&mut self, byte: u8) {
        self.stack.push(byte);
    }

    fn add(&mut self) -> Result<(), MachineError> {
        if self.stack.len() < 2 {
            Err(MachineError::StackUnderflow(self.position))
        } else {
            let bytes: Vec<u8> = self.stack.split_off(self.stack.len() - 2);
            let sum = bytes[0].wrapping_add(bytes[1]);

            self.stack.push(sum);

            Ok(())
        }
    }

    fn sub(&mut self) -> Result<(), MachineError> {
        if self.stack.len() < 2 {
            Err(MachineError::StackUnderflow(self.position))
        } else {
            let bytes: Vec<u8> = self.stack.split_off(self.stack.len() - 2);
            let sum = bytes[0].wrapping_sub(bytes[1]);

            self.stack.push(sum);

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
        loop {
            let instruction = instructions
                .get(self.position)
                .copied()
                .ok_or(MachineError::IndexOutOfBounds(self.position))?;

            match instruction {
                Instruction::PUSH(byte) => self.push(byte),
                Instruction::ADD => self.add()?,
                Instruction::SUB => self.sub()?,
                Instruction::PRINT => self.print()?,
                Instruction::HALT => break,
            }

            self.position += 1;
        }

        Ok(())
    }
}
