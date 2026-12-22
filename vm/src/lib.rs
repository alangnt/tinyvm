mod disasm;
mod encoder;
mod error;
mod instruction;
mod machine;
mod opcode;

pub use disasm::{Disassembly, disassemble_at, format_listing_line};
pub use encoder::{EncodeError, encode};
pub use error::{LoadError, MachineError};
pub use instruction::Instruction;
pub use machine::{
    MAX_PROGRAM_SIZE, MEMORY_SIZE, Machine, PROGRAM_START, ProgramStatus, StepResult,
};
pub use opcode::{OPCODE_TABLE, Opcode, OpcodeInfo};
