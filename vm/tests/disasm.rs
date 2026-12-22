use tinyvm::{Machine, PROGRAM_START, disassemble_at};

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
    assert_eq!(disassembly.text, "JNZ #$0602");
    assert_eq!(disassembly.length, 3);
}

#[test]
fn disassemble_load() {
    let mut machine = Machine::new();

    let result = machine.load(&[0x07, 0x00, 0x02]);
    assert_eq!(result, Ok(()));

    let disassembly = disassemble_at(&machine, PROGRAM_START);
    assert_eq!(disassembly.text, "LOAD #$0200");
    assert_eq!(disassembly.length, 3);
}
