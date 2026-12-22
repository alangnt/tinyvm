use crate::{Machine, Opcode};

#[derive(Debug, PartialEq)]
pub struct Disassembly {
    pub text: String,
    pub length: u8,
}

impl Disassembly {
    pub fn new(text: String, length: u8) -> Self {
        Self { text, length }
    }
}

pub fn disassemble_at(machine: &Machine, address: u16) -> Disassembly {
    let byte = machine.read_byte(address);

    match Opcode::from_byte(byte) {
        None => {
            let text = format!(".byte ${:02X}", byte);
            Disassembly::new(text, 1)
        }
        Some(opcode) => {
            let opcode_info = opcode.info();
            Disassembly::new(String::from(opcode_info.mnemonic), opcode_info.length)
        }
    }
}
