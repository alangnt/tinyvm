use tinyvm::Opcode;

#[test]
fn build_opcode_from_byte() {
    let opcode = Opcode::from_byte(0x00);

    assert_eq!(opcode, Some(Opcode::HALT));
}

#[test]
fn build_opcode_from_out_of_range_byte() {
    let opcode = Opcode::from_byte(0xFF);

    assert_eq!(opcode, None);
}
