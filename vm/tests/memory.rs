use tinyvm::Machine;

#[test]
fn build_machine() {
    let machine = Machine::new();

    assert_eq!(machine.read_byte(0x0000), 0);
    assert_eq!(machine.read_byte(0x0600), 0);
    assert_eq!(machine.read_byte(0xFFFF), 0);
}
