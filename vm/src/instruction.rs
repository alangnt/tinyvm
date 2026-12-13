#[derive(Copy, Clone, Debug, PartialEq)]
pub enum Instruction {
    PUSH(u8),
    ADD,
    SUB,
    POP,
    DUP,
    SWAP,
    PRINT,
    HALT,
}
