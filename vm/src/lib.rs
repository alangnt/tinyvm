enum Instruction {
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
}
