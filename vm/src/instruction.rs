#[derive(Copy, Clone, Debug, PartialEq)]
pub enum Instruction {
    PUSH(u8),
    ADD,
    SUB,
    POP,
    DUP,
    SWAP,
    JMP(usize),
    JZ(usize),
    JNZ(usize),
    PRINT,
    HALT,
}
