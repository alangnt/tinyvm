pub enum Instruction {
    PUSH(u8),
    ADD,
    SUB,
    PRINT,
    HALT,
}

#[derive(Eq, PartialEq)]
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

    pub fn push(&mut self, byte: &u8) {
        self.stack.push(*byte);
    }

    pub fn add(&mut self) {}

    pub fn read_instructions(&mut self, instructions: &Vec<Instruction>) {
        if instructions.is_empty() {
            return;
        }

        loop {
            for instruction in instructions {
                match instruction {
                    Instruction::PUSH(byte) => self.push(byte),
                    Instruction::ADD => break,
                    Instruction::SUB => break,
                    Instruction::PRINT => break,
                    Instruction::HALT => break,
                }
            }

            break;
        }
    }
}
