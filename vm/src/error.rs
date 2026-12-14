use std::{error::Error, fmt};

#[derive(Debug, PartialEq)]
pub enum MachineError {
    IndexOutOfBounds(u16),  // pc
    InvalidOpcode(u8, u16), // byte and address
    StackUnderflow(u16),    // pc
    StepLimit(usize),       // limit
}

impl fmt::Display for MachineError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match &self {
            MachineError::IndexOutOfBounds(pc) => {
                write!(f, "out of bounds at instruction {}", pc)
            }
            MachineError::InvalidOpcode(byte, address) => {
                write!(f, "invalid opcode. byte: {}, address: {:#X}", byte, address)
            }
            MachineError::StackUnderflow(pc) => {
                write!(f, "stack underflow at instruction {}", pc)
            }
            MachineError::StepLimit(limit) => {
                write!(f, "step limit of {} reached", limit)
            }
        }
    }
}

impl Error for MachineError {}
