use tinyvm::{Instruction, Machine, MachineError};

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

    // Now we run a few instructions
    let instructions: Vec<Instruction> = vec![
        Instruction::PUSH(2),
        Instruction::PUSH(10),
        Instruction::PUSH(15),
        Instruction::ADD,
        Instruction::HALT,
    ];

    let instructions_result = machine.run(&instructions);
    assert_eq!(instructions_result, Ok(()));

    // Then we assert again against the new values
    assert_eq!(*machine.get_stack(), vec![2, 25]);
    assert!(machine.get_output().is_empty());
    assert_eq!(*machine.get_position(), 4);
}

#[test]
fn add_bytes_over_u8() {
    let mut machine = Machine::new();

    // Run a few instructions
    let instructions: Vec<Instruction> = vec![
        Instruction::PUSH(255),
        Instruction::PUSH(1),
        Instruction::ADD,
        Instruction::HALT,
    ];

    let instructions_result = machine.run(&instructions);
    assert_eq!(instructions_result, Ok(()));

    // Then we assert that it went back to 0
    assert_eq!(*machine.get_stack(), vec![0]);
    assert!(machine.get_output().is_empty());
    assert_eq!(*machine.get_position(), 3);
}

#[test]
fn stack_underflow_on_add_empty_stack() {
    let mut machine = Machine::new();

    let instructions: Vec<Instruction> = vec![Instruction::ADD, Instruction::HALT];

    let instructions_result = machine.run(&instructions);
    assert_eq!(instructions_result, Err(MachineError::StackUnderflow(0)));
}

#[test]
fn stack_underflow_on_add_one_item_stack() {
    let mut machine = Machine::new();

    let instructions: Vec<Instruction> =
        vec![Instruction::PUSH(1), Instruction::ADD, Instruction::HALT];

    let instructions_result = machine.run(&instructions);
    assert_eq!(instructions_result, Err(MachineError::StackUnderflow(1)));
}

#[test]
fn sub_bytes() {
    let mut machine = Machine::new();

    // Now we run a few instructions
    let instructions: Vec<Instruction> = vec![
        Instruction::PUSH(2),
        Instruction::PUSH(10),
        Instruction::PUSH(5),
        Instruction::SUB,
        Instruction::HALT,
    ];

    let instructions_result = machine.run(&instructions);
    assert_eq!(instructions_result, Ok(()));

    // Then we assert again against the new values
    assert_eq!(*machine.get_stack(), vec![2, 5]);
    assert!(machine.get_output().is_empty());
    assert_eq!(*machine.get_position(), 4);
}

#[test]
fn sub_bytes_over_u8() {
    let mut machine = Machine::new();

    // Run a few instructions
    let instructions: Vec<Instruction> = vec![
        Instruction::PUSH(0),
        Instruction::PUSH(1),
        Instruction::SUB,
        Instruction::HALT,
    ];

    let instructions_result = machine.run(&instructions);
    assert_eq!(instructions_result, Ok(()));

    // Then we assert that it went back to 255
    assert_eq!(*machine.get_stack(), vec![255]);
    assert!(machine.get_output().is_empty());
    assert_eq!(*machine.get_position(), 3);
}

#[test]
fn stack_underflow_on_sub_empty_stack() {
    let mut machine = Machine::new();

    let instructions: Vec<Instruction> = vec![Instruction::SUB, Instruction::HALT];

    let instructions_result = machine.run(&instructions);
    assert_eq!(instructions_result, Err(MachineError::StackUnderflow(0)));
}

#[test]
fn stack_underflow_on_sub_one_item_stack() {
    let mut machine = Machine::new();

    let instructions: Vec<Instruction> =
        vec![Instruction::PUSH(1), Instruction::SUB, Instruction::HALT];

    let instructions_result = machine.run(&instructions);
    assert_eq!(instructions_result, Err(MachineError::StackUnderflow(1)));
}

#[test]
fn print_byte() {
    let mut machine = Machine::new();

    // Now we add a few instructions
    let instructions: Vec<Instruction> = vec![
        Instruction::PUSH(2),
        Instruction::PUSH(10),
        Instruction::PUSH(5),
        Instruction::PRINT,
        Instruction::HALT,
    ];

    let instructions_result = machine.run(&instructions);
    assert_eq!(instructions_result, Ok(()));

    // Then we assert again against the new values
    assert_eq!(*machine.get_stack(), vec![2, 10]);
    assert_eq!(*machine.get_output(), vec![5]);
    assert_eq!(*machine.get_position(), 4);
}

#[test]
fn stack_underflow_on_print_empty_stack() {
    let mut machine = Machine::new();

    let instructions: Vec<Instruction> = vec![Instruction::PRINT, Instruction::HALT];

    let instructions_result = machine.run(&instructions);
    assert_eq!(instructions_result, Err(MachineError::StackUnderflow(0)));
}

#[test]
fn read_instructions() {
    let mut machine = Machine::new();
    let instructions: Vec<Instruction> = vec![
        Instruction::PUSH(2),
        Instruction::PUSH(10),
        Instruction::HALT,
    ];

    let instructions_result = machine.run(&instructions);
    assert_eq!(instructions_result, Ok(()));

    assert_eq!(*machine.get_stack(), vec![2, 10]);
    assert!(machine.get_output().is_empty());
    assert_eq!(*machine.get_position(), 2);
}

#[test]
fn read_basic_instructions() {
    let mut machine = Machine::new();
    let instructions: Vec<Instruction> = vec![
        Instruction::PUSH(2),
        Instruction::PUSH(10),
        Instruction::ADD,
        Instruction::PUSH(5),
        Instruction::PUSH(9),
        Instruction::SUB,
        Instruction::PRINT,
        Instruction::HALT,
    ];

    let instructions_result = machine.run(&instructions);
    assert_eq!(instructions_result, Ok(()));

    assert_eq!(*machine.get_stack(), vec![12]);
    assert_eq!(*machine.get_output(), vec![252]);
    assert_eq!(*machine.get_position(), 7);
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

    let instructions_result = machine.run(&instructions);
    assert_eq!(instructions_result, Ok(()));

    assert!(machine.get_stack().is_empty());
    assert_eq!(*machine.get_output(), vec![1, 2]);
    assert_eq!(*machine.get_position(), 4);
}

#[test]
fn instructions_after_halt_ignored() {
    let mut machine = Machine::new();
    let instructions: Vec<Instruction> = vec![
        Instruction::PUSH(1),
        Instruction::PRINT,
        Instruction::PUSH(2),
        Instruction::PRINT,
        Instruction::HALT,
        Instruction::ADD,
        Instruction::HALT,
        Instruction::PRINT,
    ];

    let instructions_result = machine.run(&instructions);
    assert_eq!(instructions_result, Ok(()));

    assert!(machine.get_stack().is_empty());
    assert_eq!(*machine.get_output(), vec![1, 2]);
    assert_eq!(*machine.get_position(), 4);
}

#[test]
fn index_out_of_bounds_on_empty_instructions() {
    let mut machine = Machine::new();

    let instructions: Vec<Instruction> = vec![];

    let instructions_result = machine.run(&instructions);
    assert_eq!(instructions_result, Err(MachineError::IndexOutOfBounds(0)));
}

#[test]
fn index_out_of_bounds_on_instructions_with_no_halt() {
    let mut machine = Machine::new();

    let instructions: Vec<Instruction> = vec![Instruction::PUSH(1), Instruction::PUSH(1)];

    let instructions_result = machine.run(&instructions);
    assert_eq!(instructions_result, Err(MachineError::IndexOutOfBounds(2)));
}

#[test]
fn display_out_of_bounds() {
    let error = MachineError::IndexOutOfBounds(2);
    assert_eq!(error.to_string(), "out of bounds at instruction 2");
}

#[test]
fn display_stack_underflow() {
    let error = MachineError::StackUnderflow(0);
    assert_eq!(error.to_string(), "stack underflow at instruction 0");
}
