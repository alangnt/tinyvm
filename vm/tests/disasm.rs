use tinyvm::{Machine, PROGRAM_START, disassemble_at};

#[test]
fn disassemble_dup() {
    let mut machine = Machine::new();
    let _ = machine.load(&[0x03]);

    let disassembly = disassemble_at(&machine, PROGRAM_START);
    assert_eq!(disassembly.text, "DUP");
    assert_eq!(disassembly.length, 1);
}

#[test]
fn disassemble_unknown_opcode() {
    let mut machine = Machine::new();
    let _ = machine.load(&[0xFF]);

    let disassembly = disassemble_at(&machine, PROGRAM_START);
    assert_eq!(disassembly.text, ".byte $FF");
    assert_eq!(disassembly.length, 1);
}
