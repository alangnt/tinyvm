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

    // Now we run a few instructions
    let instructions: Vec<Instruction> = vec![
        Instruction::PUSH(2),
        Instruction::PUSH(10),
        Instruction::PUSH(15),
        Instruction::HALT,
    ];
    machine.read_instructions(&instructions);

    // Then we assert again against the new values
    machine.add();
    assert_eq!(*machine.get_stack(), vec![2, 25]);
    assert!(machine.get_output().is_empty());
    assert_eq!(*machine.get_position(), 3);
}

#[test]
fn add_bytes_over_u8() {
    let mut machine = Machine::new();

    // Run a few instructions
    let instructions: Vec<Instruction> = vec![
        Instruction::PUSH(1),
        Instruction::PUSH(255),
        Instruction::HALT,
    ];
    machine.read_instructions(&instructions);

    // Then we assert that it went back to 0
    machine.add();
    assert_eq!(*machine.get_stack(), vec![0]);
    assert!(machine.get_output().is_empty());
    assert_eq!(*machine.get_position(), 2);
}

#[test]
fn sub_bytes() {
    let mut machine = Machine::new();

    // First, we assert that using SUB now won't produce anything
    machine.sub();
    assert!(machine.get_stack().is_empty());
    assert!(machine.get_output().is_empty());
    assert_eq!(*machine.get_position(), 0);

    // Now we run a few instructions
    let instructions: Vec<Instruction> = vec![
        Instruction::PUSH(2),
        Instruction::PUSH(10),
        Instruction::PUSH(15),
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
fn sub_bytes_over_u8() {
    let mut machine = Machine::new();

    // Run a few instructions
    let instructions: Vec<Instruction> = vec![
        Instruction::PUSH(1),
        Instruction::PUSH(0),
        Instruction::HALT,
    ];
    machine.read_instructions(&instructions);

    // Then we assert that it went back to 255
    machine.sub();
    assert_eq!(*machine.get_stack(), vec![255]);
    assert!(machine.get_output().is_empty());
    assert_eq!(*machine.get_position(), 2);
}

#[test]
fn print_byte() {
    let mut machine = Machine::new();

    // First, we assert that using SUB now won't produce anything
    machine.print();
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
    machine.print();
    assert_eq!(*machine.get_stack(), vec![2, 10]);
    assert_eq!(*machine.get_output(), vec![5]);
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

#[test]
fn read_complex_instructions() {
    let mut machine = Machine::new();
    let instructions: Vec<Instruction> = vec![
        Instruction::PUSH(1),
        Instruction::PRINT,
        Instruction::PUSH(2),
        Instruction::PRINT,
        Instruction::HALT,
    ];
    machine.read_instructions(&instructions);

    assert!(machine.get_stack().is_empty());
    assert_eq!(*machine.get_output(), vec![1, 2]);
    assert_eq!(*machine.get_position(), 4);
}
