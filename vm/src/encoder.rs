use crate::Instruction;

#[derive(Debug)]
pub enum EncodeError {
    JumpOutOfRange,
}

pub fn encode(instructions: &[Instruction]) {}
