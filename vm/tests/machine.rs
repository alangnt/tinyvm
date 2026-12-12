use tinyvm::{Instruction, Machine};

#[test]
fn build_machine() {
    let machine = Machine::new();

    assert!(machine.get_stack().is_empty());
    assert!(machine.get_output().is_empty());
    assert_eq!(*machine.get_position(), 0);
}

#[test]
fn add_bytes() {
    let mut machine = Machine::new();

    // First, we assert that using ADD now won't produce anything
    machine.add();
    assert!(machine.get_stack().is_empty());
    assert!(machine.get_output().is_empty());
    assert_eq!(*machine.get_position(), 0);

    // Now we add a few instructions
    let instructions: Vec<Instruction> = vec![
        Instruction::PUSH(2),
        Instruction::PUSH(10),
        Instruction::PUSH(5),
        Instruction::HALT,
    ];
    machine.read_instructions(&instructions);

    // Then we assert again against the new values
    machine.add();
    assert_eq!(*machine.get_stack(), vec![2, 15]);
    assert!(machine.get_output().is_empty());
    assert_eq!(*machine.get_position(), 3);
}

#[test]
fn sub_bytes() {
    let mut machine = Machine::new();

    // First, we assert that using SUB now won't produce anything
    machine.sub();
    assert!(machine.get_stack().is_empty());
    assert!(machine.get_output().is_empty());
    assert_eq!(*machine.get_position(), 0);

    // Now we add a few instructions
    let instructions: Vec<Instruction> = vec![
        Instruction::PUSH(2),
        Instruction::PUSH(10),
        Instruction::PUSH(5),
        Instruction::HALT,
    ];
    machine.read_instructions(&instructions);

    // Then we assert again against the new values
    machine.sub();
    assert_eq!(*machine.get_stack(), vec![2, 5]);
    assert!(machine.get_output().is_empty());
    assert_eq!(*machine.get_position(), 3);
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
    assert!(machine.get_output().is_empty());
    assert_eq!(*machine.get_position(), 2);
}
