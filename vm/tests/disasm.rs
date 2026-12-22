use tinyvm::{Machine, PROGRAM_START, disassemble_at, format_listing_line};

#[test]
fn disassemble_dup() {
    let mut machine = Machine::new();

    let result = machine.load(&[0x03]);
    assert_eq!(result, Ok(()));

    let disassembly = disassemble_at(&machine, PROGRAM_START);
    assert_eq!(disassembly.text, "DUP");
    assert_eq!(disassembly.length, 1);
}

#[test]
fn disassemble_unknown_opcode() {
    let mut machine = Machine::new();

    let result = machine.load(&[0xFF]);
    assert_eq!(result, Ok(()));

    let disassembly = disassemble_at(&machine, PROGRAM_START);
    assert_eq!(disassembly.text, ".byte $FF");
    assert_eq!(disassembly.length, 1);
}

#[test]
fn disassemble_push() {
    let mut machine = Machine::new();

    let result = machine.load(&[0x01, 0x05]);
    assert_eq!(result, Ok(()));

    let disassembly = disassemble_at(&machine, PROGRAM_START);
    assert_eq!(disassembly.text, "PUSH #$05");
    assert_eq!(disassembly.length, 2);
}

#[test]
fn disassemble_jnz() {
    let mut machine = Machine::new();

    let result = machine.load(&[0x0B, 0x02, 0x06]);
    assert_eq!(result, Ok(()));

    let disassembly = disassemble_at(&machine, PROGRAM_START);
    assert_eq!(disassembly.text, "JNZ $0602");
    assert_eq!(disassembly.length, 3);
}

#[test]
fn disassemble_load() {
    let mut machine = Machine::new();

    let result = machine.load(&[0x07, 0x00, 0x02]);
    assert_eq!(result, Ok(()));

    let disassembly = disassemble_at(&machine, PROGRAM_START);
    assert_eq!(disassembly.text, "LOAD $0200");
    assert_eq!(disassembly.length, 3);
}

#[test]
fn disassemble_end_of_memory() {
    let mut machine = Machine::new();

    machine.write_byte(0x09, 0xFFFF);
    machine.write_byte(0x00, 0x0000);
    machine.write_byte(0x06, 0x0001);

    let disassembly = disassemble_at(&machine, 0xFFFF);
    assert_eq!(disassembly.text, "JMP $0600");
    assert_eq!(disassembly.length, 3);
}

#[test]
fn disassemble_every_possible_byte() {
    let mut machine = Machine::new();

    for byte in 0..=255u8 {
        machine.write_byte(byte, PROGRAM_START);

        let disassembly = disassemble_at(&machine, PROGRAM_START);
        assert!((1..=3).contains(&disassembly.length));
    }
}

#[test]
fn format_listing_line_push() {
    let text = format_listing_line(0x0600, &[0x01, 0x05], "PUSH #$05");
    assert_eq!(text, "0600  01 05     PUSH #$05");
}

#[test]
fn format_listing_line_dup() {
    let text = format_listing_line(0x0602, &[0x03], "DUP");
    assert_eq!(text, "0602  03        DUP");
}

#[test]
fn format_listing_line_jnz() {
    let text = format_listing_line(0x0607, &[0x0B, 0x02, 0x06], "JNZ $0602");
    assert_eq!(text, "0607  0B 02 06  JNZ $0602");
}
