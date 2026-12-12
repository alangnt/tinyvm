use tinyvm::{Instruction, Machine};

#[test]
fn build_machine() {
    let machine = Machine::new();

    assert!(machine.get_old_stack().is_empty());
    assert!(machine.get_stack().is_empty());
    assert_eq!(*machine.get_position(), 0);
}

#[test]
fn read_instructions() {
    let mut machine = Machine::new();
    let instructions: Vec<Instruction> = vec![
        Instruction::PUSH(2),
        Instruction::PUSH(10),
        Instruction::HALT,
    ];

    machine.read_instructions(&instructions);

    assert_eq!(*machine.get_stack(), vec![2, 10]);
}
