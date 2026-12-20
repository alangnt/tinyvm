use std::{error::Error, fmt};

use crate::MAX_PROGRAM_SIZE;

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

#[derive(Debug, PartialEq)]
pub enum LoadError {
    ProgramTooLarge(usize),
}

impl fmt::Display for LoadError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match &self {
            LoadError::ProgramTooLarge(byte_count) => {
                write!(
                    f,
                    "program too large: {:?} bytes (maximum {:?})",
                    byte_count, MAX_PROGRAM_SIZE
                )
            }
        }
    }
}

impl Error for LoadError {}
