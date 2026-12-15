use crate::{Instruction, Opcode, PROGRAM_START};

#[derive(Debug, PartialEq)]
pub enum EncodeError {
    JumpOutOfRange(usize),
}

fn opcode_of(instruction: &Instruction) -> Opcode {
    match instruction {
        Instruction::HALT => Opcode::HALT,
        Instruction::PUSH(_) => Opcode::PUSH,
        Instruction::POP => Opcode::POP,
        Instruction::DUP => Opcode::DUP,
        Instruction::SWAP => Opcode::SWAP,
        Instruction::ADD => Opcode::ADD,
        Instruction::SUB => Opcode::SUB,
        Instruction::LOAD(_) => Opcode::LOAD,
        Instruction::STORE(_) => Opcode::STORE,
        Instruction::JMP(_) => Opcode::JMP,
        Instruction::JZ(_) => Opcode::JZ,
        Instruction::JNZ(_) => Opcode::JNZ,
        Instruction::PRINT => Opcode::PRINT,
    }
}

pub fn encode(instructions: &[Instruction]) -> Result<Vec<u8>, EncodeError> {
    let mut addresses: Vec<u16> = vec![];
    let mut address: u16 = PROGRAM_START;

    for instruction in instructions {
        addresses.push(address);

        let length: u8 = opcode_of(instruction).info().length;
        address = address.wrapping_add(u16::from(length));
    }

    let mut bytes: Vec<u8> = vec![];

    for instruction in instructions.iter() {
        let byte: u8 = opcode_of(instruction).info().byte;
        bytes.push(byte);

        match instruction {
            Instruction::PUSH(value) => bytes.push(*value),
            Instruction::JMP(index) | Instruction::JZ(index) | Instruction::JNZ(index) => {
                let address = addresses
                    .get(*index)
                    .ok_or(EncodeError::JumpOutOfRange(*index))?;
                bytes.extend_from_slice(&u16::to_le_bytes(*address));
            }
            _ => {}
        }
    }

    Ok(bytes)
}
