use tinyvm::Machine;

#[test]
fn build_machine() {
    let machine = Machine::new();

    assert!(machine.get_old_stack().is_empty());
    assert!(machine.get_stack().is_empty());
    assert_eq!(*machine.get_position(), 0);
}
