#[derive(Copy, Clone, Debug, PartialEq)]
pub enum Instruction {
    HALT,
    PUSH(u8),
    POP,
    DUP,
    SWAP,
    ADD,
    SUB,
    LOAD(u16),
    STORE(u16),
    JMP(usize),
    JZ(usize),
    JNZ(usize),
    PRINT,
}
