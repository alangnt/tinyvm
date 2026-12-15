use std::{error::Error, fmt};

#[derive(Debug, PartialEq)]
pub enum MachineError {
    InvalidOpcode(u8, u16), // byte and address
    StackOverflow(u16),     // pc
    StackUnderflow(u16),    // pc
    StepLimit(usize),       // limit
}

impl fmt::Display for MachineError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match &self {
            MachineError::InvalidOpcode(byte, address) => {
                write!(
                    f,
                    "invalid opcode. byte: {:#04X}, address: {:#06X}",
                    byte, address
                )
            }
            MachineError::StackOverflow(pc) => {
                write!(f, "stack overflow at {:#06X}", pc)
            }
            MachineError::StackUnderflow(pc) => {
                write!(f, "stack underflow at {:#06X}", pc)
            }
            MachineError::StepLimit(limit) => {
                write!(f, "step limit of {} reached", limit)
            }
        }
    }
}

impl Error for MachineError {}
