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

pub fn format_listing_line(address: u16, bytes: &[u8], text: &str) -> String {
    let bytes_list: Vec<String> = bytes.iter().map(|byte| format!("{:02X}", byte)).collect();

    format!("{:04X}  {:<8}  {}", address, bytes_list.join(" "), text)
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
            match opcode_info.length {
                2 => {
                    let operand = machine.read_byte(address.wrapping_add(1));
                    let text = format!("{} #${:02X}", opcode_info.mnemonic, operand);
                    Disassembly::new(text, opcode_info.length)
                }
                3 => {
                    let next_address = machine.read_address(address.wrapping_add(1));
                    let text = format!("{} ${:04X}", opcode_info.mnemonic, next_address);
                    Disassembly::new(text, opcode_info.length)
                }
                _ => Disassembly::new(String::from(opcode_info.mnemonic), opcode_info.length),
            }
        }
    }
}
