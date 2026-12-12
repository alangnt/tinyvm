pub enum Instruction {
    PUSH(u8),
    ADD,
    SUB,
    PRINT,
    HALT,
}

#[derive(Eq, PartialEq)]
pub struct Machine {
    old_bytes: Vec<u8>,
    bytes: Vec<u8>,
    position: usize,
}

impl Machine {
    pub fn new() -> Self {
        Self {
            old_bytes: Vec::new(),
            bytes: Vec::new(),
            position: 0,
        }
    }

    pub fn get_old_stack(&self) -> &Vec<u8> {
        &self.old_bytes
    }

    pub fn get_stack(&self) -> &Vec<u8> {
        &self.bytes
    }

    pub fn get_position(&self) -> &usize {
        &self.position
    }

    pub fn push(&mut self, byte: &u8) {
        self.bytes.push(*byte);
    }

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
