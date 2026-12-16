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

    pub fn info(&self) -> &OpcodeInfo {
        match self {
            Opcode::HALT => &OPCODE_TABLE[0],
            Opcode::PUSH => &OPCODE_TABLE[1],
            Opcode::POP => &OPCODE_TABLE[2],
            Opcode::DUP => &OPCODE_TABLE[3],
            Opcode::SWAP => &OPCODE_TABLE[4],
            Opcode::ADD => &OPCODE_TABLE[5],
            Opcode::SUB => &OPCODE_TABLE[6],
            Opcode::LOAD => &OPCODE_TABLE[7],
            Opcode::STORE => &OPCODE_TABLE[8],
            Opcode::JMP => &OPCODE_TABLE[9],
            Opcode::JZ => &OPCODE_TABLE[10],
            Opcode::JNZ => &OPCODE_TABLE[11],
            Opcode::PRINT => &OPCODE_TABLE[12],
        }
    }
}

#[derive(Debug, PartialEq)]
pub struct OpcodeInfo {
    pub opcode: Opcode,
    pub byte: u8,
    pub mnemonic: &'static str,
    pub length: u8,
    pub cycles: u8,
}

impl OpcodeInfo {
    pub const fn new(
        opcode: Opcode,
        byte: u8,
        mnemonic: &'static str,
        length: u8,
        cycles: u8,
    ) -> Self {
        Self {
            opcode,
            byte,
            mnemonic,
            length,
            cycles,
        }
    }
}

pub const OPCODE_TABLE: [OpcodeInfo; 13] = [
    OpcodeInfo::new(Opcode::HALT, 0x00, "HALT", 1, 1),
    OpcodeInfo::new(Opcode::PUSH, 0x01, "PUSH", 2, 2),
    OpcodeInfo::new(Opcode::POP, 0x02, "POP", 1, 1),
    OpcodeInfo::new(Opcode::DUP, 0x03, "DUP", 1, 1),
    OpcodeInfo::new(Opcode::SWAP, 0x04, "SWAP", 1, 1),
    OpcodeInfo::new(Opcode::ADD, 0x05, "ADD", 1, 2),
    OpcodeInfo::new(Opcode::SUB, 0x06, "SUB", 1, 2),
    OpcodeInfo::new(Opcode::LOAD, 0x07, "LOAD", 3, 3),
    OpcodeInfo::new(Opcode::STORE, 0x08, "STORE", 3, 3),
    OpcodeInfo::new(Opcode::JMP, 0x09, "JMP", 3, 3),
    OpcodeInfo::new(Opcode::JZ, 0x0A, "JZ", 3, 3),
    OpcodeInfo::new(Opcode::JNZ, 0x0B, "JNZ", 3, 3),
    OpcodeInfo::new(Opcode::PRINT, 0x0C, "PRINT", 1, 1),
];
