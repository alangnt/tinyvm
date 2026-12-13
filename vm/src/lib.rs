mod encoder;
mod error;
mod instruction;
mod machine;
mod opcode;

pub use encoder::{EncodeError, encode};
pub use error::MachineError;
pub use instruction::Instruction;
pub use machine::{Machine, ProgramStatus};
pub use opcode::{OPCODE_TABLE, Opcode, OpcodeInfo};
