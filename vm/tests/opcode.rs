use tinyvm::{OPCODE_TABLE, Opcode};

#[test]
fn build_opcode_from_byte() {
    let opcode_0 = Opcode::from_byte(0x00);
    let opcode_1 = Opcode::from_byte(0x01);
    let opcode_2 = Opcode::from_byte(0x02);
    let opcode_3 = Opcode::from_byte(0x03);
    let opcode_4 = Opcode::from_byte(0x04);
    let opcode_5 = Opcode::from_byte(0x05);
    let opcode_6 = Opcode::from_byte(0x06);
    let opcode_7 = Opcode::from_byte(0x07);
    let opcode_8 = Opcode::from_byte(0x08);
    let opcode_9 = Opcode::from_byte(0x09);
    let opcode_10 = Opcode::from_byte(0x0A);
    let opcode_11 = Opcode::from_byte(0x0B);
    let opcode_12 = Opcode::from_byte(0x0C);

    assert_eq!(opcode_0, Some(Opcode::HALT));
    assert_eq!(opcode_1, Some(Opcode::PUSH));
    assert_eq!(opcode_2, Some(Opcode::POP));
    assert_eq!(opcode_3, Some(Opcode::DUP));
    assert_eq!(opcode_4, Some(Opcode::SWAP));
    assert_eq!(opcode_5, Some(Opcode::ADD));
    assert_eq!(opcode_6, Some(Opcode::SUB));
    assert_eq!(opcode_7, Some(Opcode::LOAD));
    assert_eq!(opcode_8, Some(Opcode::STORE));
    assert_eq!(opcode_9, Some(Opcode::JMP));
    assert_eq!(opcode_10, Some(Opcode::JZ));
    assert_eq!(opcode_11, Some(Opcode::JNZ));
    assert_eq!(opcode_12, Some(Opcode::PRINT));
}

#[test]
fn get_info_from_byte() {
    for row in OPCODE_TABLE {
        assert_eq!(&row, row.opcode.info());
    }
}

#[test]
fn build_opcode_from_out_of_range_byte() {
    let opcode = Opcode::from_byte(0xFF);

    assert_eq!(opcode, None);
}

#[test]
fn check_cycle_count() {
    let cycles_table: Vec<(Opcode, u8)> = vec![
        (Opcode::HALT, 1),
        (Opcode::PUSH, 2),
        (Opcode::POP, 1),
        (Opcode::DUP, 1),
        (Opcode::SWAP, 1),
        (Opcode::ADD, 2),
        (Opcode::SUB, 2),
        (Opcode::LOAD, 3),
        (Opcode::STORE, 3),
        (Opcode::JMP, 3),
        (Opcode::JZ, 3),
        (Opcode::JNZ, 3),
        (Opcode::PRINT, 1),
    ];

    for (opcode, cycles) in cycles_table {
        let opcode_info = Opcode::info(&opcode);
        assert_eq!(opcode_info.cycles, cycles);
    }
}
