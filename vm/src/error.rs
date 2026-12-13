use std::{error::Error, fmt};

#[derive(Debug, PartialEq)]
pub enum MachineError {
    IndexOutOfBounds(usize),
    StackUnderflow(usize),
    StepLimit(usize),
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
            MachineError::StepLimit(limit) => {
                write!(f, "step limit of {} reached", limit)
            }
        }
    }
}

impl Error for MachineError {}
