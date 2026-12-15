#[derive(Copy, Clone, Debug, PartialEq)]
pub enum Instruction {
    HALT,
    PUSH(u8),
    POP,
    DUP,
    SWAP,
    ADD,
    SUB,
    JMP(usize),
    JZ(usize),
    JNZ(usize),
    PRINT,
}
