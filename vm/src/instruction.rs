#[derive(Copy, Clone, Debug, PartialEq)]
pub enum Instruction {
    PUSH(u8),
    ADD,
    SUB,
    POP,
    DUP,
    SWAP,
    JMP(u16),
    JZ(u16),
    JNZ(u16),
    PRINT,
    HALT,
}
