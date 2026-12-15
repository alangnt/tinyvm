use tinyvm::Machine;

#[test]
fn build_machine() {
    let machine = Machine::new();

    assert_eq!(machine.read_byte(0x0000), 0);
    assert_eq!(machine.read_byte(0x0600), 0);
    assert_eq!(machine.read_byte(0xFFFF), 0);
}

#[test]
fn build_machine_default() {
    let machine = Machine::default();

    assert_eq!(machine.read_byte(0x0000), 0);
    assert_eq!(machine.read_byte(0x0600), 0);
    assert_eq!(machine.read_byte(0xFFFF), 0);
}
