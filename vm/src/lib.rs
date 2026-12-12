#[derive(Debug, PartialEq)]
pub enum Error {
    StackUnderflow,
    IndexOutOfBounds,
}

#[derive(Copy, Clone, PartialEq)]
pub enum Instruction {
    PUSH(u8),
    ADD,
    SUB,
    PRINT,
    HALT,
}

#[derive(Default)]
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

    fn add(&mut self) -> Result<(), Error> {
        if self.stack.len() < 2 {
            Err(Error::StackUnderflow)
        } else {
            let bytes: Vec<u8> = self.stack.split_off(self.stack.len() - 2);
            let sum = bytes[0].wrapping_add(bytes[1]);

            self.stack.push(sum);

            Ok(())
        }
    }

    fn sub(&mut self) -> Result<(), Error> {
        if self.stack.len() < 2 {
            Err(Error::StackUnderflow)
        } else {
            let bytes: Vec<u8> = self.stack.split_off(self.stack.len() - 2);
            let sum = bytes[0].wrapping_sub(bytes[1]);

            self.stack.push(sum);

            Ok(())
        }
    }

    fn print(&mut self) -> Result<(), Error> {
        match self.stack.pop() {
            None => Err(Error::StackUnderflow),
            Some(byte) => {
                self.output.push(byte);
                Ok(())
            }
        }
    }

    pub fn run(&mut self, instructions: &[Instruction]) -> Result<(), Error> {
        loop {
            let instruction = instructions
                .get(self.position)
                .copied()
                .ok_or(Error::IndexOutOfBounds)?;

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
