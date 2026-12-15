use tinyvm::{EncodeError, Instruction, encode};

#[test]
fn encode_countdown() {
    let instructions = [
        Instruction::PUSH(5),
        Instruction::DUP,
        Instruction::PRINT,
        Instruction::PUSH(1),
        Instruction::SUB,
        Instruction::JNZ(1),
        Instruction::HALT,
    ];

    let encode = encode(&instructions);

    assert_eq!(
        encode,
        Ok(vec![
            0x01, 0x05, 0x03, 0x0C, 0x01, 0x01, 0x06, 0x0B, 0x02, 0x06, 0x00
        ])
    );
}

#[test]
fn encode_empty_list() {
    let instructions = [];

    let encode = encode(&instructions);

    assert_eq!(encode, Ok(vec![]));
}

#[test]
fn encode_jmp_slightly_out_of_bounds() {
    let instructions = [Instruction::PUSH(1), Instruction::JMP(2)];

    let encode = encode(&instructions);

    assert_eq!(encode, Err(EncodeError::JumpOutOfRange(2)));
}

#[test]
fn encode_jz_slightly_out_of_bounds() {
    let instructions = [Instruction::PUSH(1), Instruction::JZ(2)];

    let encode = encode(&instructions);

    assert_eq!(encode, Err(EncodeError::JumpOutOfRange(2)));
}

#[test]
fn encode_jnz_slightly_out_of_bounds() {
    let instructions = [Instruction::PUSH(1), Instruction::JNZ(2)];

    let encode = encode(&instructions);

    assert_eq!(encode, Err(EncodeError::JumpOutOfRange(2)));
}

#[test]
fn encode_out_of_bounds() {
    let instructions = [Instruction::PUSH(1), Instruction::JMP(5)];

    let encode = encode(&instructions);

    assert_eq!(encode, Err(EncodeError::JumpOutOfRange(5)));
}
