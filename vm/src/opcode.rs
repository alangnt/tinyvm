#[derive(Copy, Clone, Debug, PartialEq)]
pub enum Opcode {
    HALT,
    PUSH,
    POP,
    DUP,
    SWAP,
    ADD,
    SUB,
    LOAD,
    STORE,
    JMP,
    JZ,
    JNZ,
    PRINT,
}

impl Opcode {
    pub fn from_byte(byte: u8) -> Option<Self> {
        OPCODE_TABLE
            .iter()
            .find(|info| info.byte == byte)
            .map(|info| info.opcode)
    }

    pub fn info(&self) -> &Self {
        self
    }
}

#[derive(Debug)]
pub struct OpcodeInfo {
    pub opcode: Opcode,
    pub byte: u8,
    pub mnemonic: &'static str,
    pub length: u8,
}

impl OpcodeInfo {
    pub const fn new(opcode: Opcode, byte: u8, mnemonic: &'static str, length: u8) -> Self {
        Self {
            opcode,
            byte,
            mnemonic,
            length,
        }
    }
}

pub const OPCODE_TABLE: [OpcodeInfo; 13] = [
    OpcodeInfo::new(Opcode::HALT, 0x00, "HALT", 1),
    OpcodeInfo::new(Opcode::PUSH, 0x01, "PUSH", 2),
    OpcodeInfo::new(Opcode::POP, 0x02, "POP", 1),
    OpcodeInfo::new(Opcode::DUP, 0x03, "DUP", 1),
    OpcodeInfo::new(Opcode::SWAP, 0x04, "SWAP", 1),
    OpcodeInfo::new(Opcode::ADD, 0x05, "ADD", 1),
    OpcodeInfo::new(Opcode::SUB, 0x06, "SUB", 1),
    OpcodeInfo::new(Opcode::LOAD, 0x07, "LOAD", 3),
    OpcodeInfo::new(Opcode::STORE, 0x08, "STORE", 3),
    OpcodeInfo::new(Opcode::JMP, 0x09, "JMP", 3),
    OpcodeInfo::new(Opcode::JZ, 0x0A, "JZ", 3),
    OpcodeInfo::new(Opcode::JNZ, 0x0B, "JNZ", 3),
    OpcodeInfo::new(Opcode::PRINT, 0x0C, "PRINT", 1),
];
