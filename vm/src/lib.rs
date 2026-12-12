#[derive(PartialEq)]
pub enum Instruction {
    PUSH(u8),
    ADD,
    SUB,
    PRINT,
    HALT,
}

pub struct Machine {
    stack: Vec<u8>,
    output: Vec<u8>,
    position: usize,
}

impl Machine {
    pub fn new() -> Self {
        Self {
            stack: Vec::new(),
            output: Vec::new(),
            position: 0,
        }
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

    fn push(&mut self, byte: &u8) {
        self.stack.push(*byte);
    }

    fn add(&mut self) {
        if self.stack.len() < 2 {
            panic!("cannot ADD on a stack of less than 2 bytes")
        } else {
            let bytes: Vec<u8> = self.stack.split_off(self.stack.len() - 2);
            let sum = bytes[0].wrapping_add(bytes[1]);

            self.stack.push(sum);
        }
    }

    fn sub(&mut self) {
        if self.stack.len() < 2 {
            panic!("cannot SUB on a stack of less than 2 bytes")
        } else {
            let bytes: Vec<u8> = self.stack.split_off(self.stack.len() - 2);
            let sum = bytes[0].wrapping_sub(bytes[1]);

            self.stack.push(sum);
        }
    }

    fn print(&mut self) {
        match self.stack.pop() {
            None => panic!("cannot PRINT on an empty stack"),
            Some(byte) => self.output.push(byte),
        }
    }

    pub fn read_instructions(&mut self, instructions: &Vec<Instruction>) {
        if instructions.is_empty() {
            return;
        }

        loop {
            for instruction in instructions {
                match instruction {
                    Instruction::PUSH(byte) => self.push(byte),
                    Instruction::ADD => self.add(),
                    Instruction::SUB => self.sub(),
                    Instruction::PRINT => self.print(),
                    Instruction::HALT => break,
                }

                if instruction != &Instruction::HALT {
                    self.position += 1;
                }
            }

            break;
        }
    }
}
