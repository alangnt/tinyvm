use tinyvm::{Instruction, MEMORY_SIZE, Machine, MachineError, ProgramStatus};

#[test]
fn build_machine() {
    let machine = Machine::new();

    assert!(machine.get_stack().is_empty());
    assert!(machine.get_output().is_empty());
    assert_eq!(*machine.get_pc(), 0);
    assert_eq!(machine.get_status().get(), 0);
    assert_eq!(machine.get_has_halted(), false);
    assert_eq!(*machine.get_step_count(), 0);
    assert_eq!(*machine.get_memory(), [0; MEMORY_SIZE]);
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

    let instructions_result = machine.run(&instructions, 1000);
    assert_eq!(instructions_result, Ok(ProgramStatus::Halted));

    // Then we assert again against the new values
    assert_eq!(*machine.get_stack(), vec![2, 25]);
    assert!(machine.get_output().is_empty());
    assert_eq!(*machine.get_pc(), 4);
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

    let instructions_result = machine.run(&instructions, 1000);
    assert_eq!(instructions_result, Ok(ProgramStatus::Halted));

    // Then we assert that it went back to 0
    assert_eq!(*machine.get_stack(), vec![0]);
    assert!(machine.get_output().is_empty());
    assert_eq!(*machine.get_pc(), 3);
}

#[test]
fn stack_underflow_on_add_empty_stack() {
    let mut machine = Machine::new();

    let instructions: Vec<Instruction> = vec![Instruction::ADD, Instruction::HALT];

    let instructions_result = machine.run(&instructions, 1000);
    assert_eq!(instructions_result, Err(MachineError::StackUnderflow(0)));
}

#[test]
fn read_byte() {
    let machine = Machine::new();

    let byte = machine.read_byte(0x6000);
    assert_eq!(byte, 0);
}

#[test]
fn stack_underflow_on_add_one_item_stack() {
    let mut machine = Machine::new();

    let instructions: Vec<Instruction> =
        vec![Instruction::PUSH(1), Instruction::ADD, Instruction::HALT];

    let instructions_result = machine.run(&instructions, 1000);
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

    let instructions_result = machine.run(&instructions, 1000);
    assert_eq!(instructions_result, Ok(ProgramStatus::Halted));

    // Then we assert again against the new values
    assert_eq!(*machine.get_stack(), vec![2, 5]);
    assert!(machine.get_output().is_empty());
    assert_eq!(*machine.get_pc(), 4);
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

    let instructions_result = machine.run(&instructions, 1000);
    assert_eq!(instructions_result, Ok(ProgramStatus::Halted));

    // Then we assert that it went back to 255
    assert_eq!(*machine.get_stack(), vec![255]);
    assert!(machine.get_output().is_empty());
    assert_eq!(*machine.get_pc(), 3);
}

#[test]
fn stack_underflow_on_sub_empty_stack() {
    let mut machine = Machine::new();

    let instructions: Vec<Instruction> = vec![Instruction::SUB, Instruction::HALT];

    let instructions_result = machine.run(&instructions, 1000);
    assert_eq!(instructions_result, Err(MachineError::StackUnderflow(0)));
}

#[test]
fn stack_underflow_on_sub_one_item_stack() {
    let mut machine = Machine::new();

    let instructions: Vec<Instruction> =
        vec![Instruction::PUSH(1), Instruction::SUB, Instruction::HALT];

    let instructions_result = machine.run(&instructions, 1000);
    assert_eq!(instructions_result, Err(MachineError::StackUnderflow(1)));
}

#[test]
fn pop_bytes() {
    let mut machine = Machine::new();

    // Run a few instructions
    let instructions: Vec<Instruction> = vec![
        Instruction::PUSH(1),
        Instruction::PUSH(2),
        Instruction::POP,
        Instruction::HALT,
    ];

    let instructions_result = machine.run(&instructions, 1000);
    assert_eq!(instructions_result, Ok(ProgramStatus::Halted));

    assert_eq!(*machine.get_stack(), vec![1]);
    assert!(machine.get_output().is_empty());
    assert_eq!(*machine.get_pc(), 3);
}

#[test]
fn stack_underflow_on_pop_empty_stack() {
    let mut machine = Machine::new();

    let instructions: Vec<Instruction> = vec![Instruction::POP, Instruction::HALT];

    let instructions_result = machine.run(&instructions, 1000);
    assert_eq!(instructions_result, Err(MachineError::StackUnderflow(0)));
}

#[test]
fn dup_bytes() {
    let mut machine = Machine::new();

    // Run a few instructions
    let instructions: Vec<Instruction> =
        vec![Instruction::PUSH(7), Instruction::DUP, Instruction::HALT];

    let instructions_result = machine.run(&instructions, 1000);
    assert_eq!(instructions_result, Ok(ProgramStatus::Halted));

    assert_eq!(*machine.get_stack(), vec![7, 7]);
    assert!(machine.get_output().is_empty());
    assert_eq!(*machine.get_pc(), 2);
}

#[test]
fn stack_underflow_on_dup_empty_stack() {
    let mut machine = Machine::new();

    let instructions: Vec<Instruction> = vec![Instruction::DUP, Instruction::HALT];

    let instructions_result = machine.run(&instructions, 1000);
    assert_eq!(instructions_result, Err(MachineError::StackUnderflow(0)));
}

#[test]
fn swap_bytes() {
    let mut machine = Machine::new();

    // Run a few instructions
    let instructions: Vec<Instruction> = vec![
        Instruction::PUSH(1),
        Instruction::PUSH(2),
        Instruction::SWAP,
        Instruction::HALT,
    ];

    let instructions_result = machine.run(&instructions, 1000);
    assert_eq!(instructions_result, Ok(ProgramStatus::Halted));

    assert_eq!(*machine.get_stack(), vec![2, 1]);
    assert!(machine.get_output().is_empty());
    assert_eq!(*machine.get_pc(), 3);
}

#[test]
fn stack_underflow_on_swap_empty_stack() {
    let mut machine = Machine::new();

    let instructions: Vec<Instruction> = vec![Instruction::SWAP, Instruction::HALT];

    let instructions_result = machine.run(&instructions, 1000);
    assert_eq!(instructions_result, Err(MachineError::StackUnderflow(0)));
}

#[test]
fn stack_underflow_on_swap_one_item_stack() {
    let mut machine = Machine::new();

    let instructions: Vec<Instruction> =
        vec![Instruction::PUSH(1), Instruction::SWAP, Instruction::HALT];

    let instructions_result = machine.run(&instructions, 1000);
    assert_eq!(instructions_result, Err(MachineError::StackUnderflow(1)));
}

#[test]
fn jmp_pc() {
    let mut machine = Machine::new();

    let instructions: Vec<Instruction> = vec![
        Instruction::PUSH(1),
        Instruction::JMP(3),
        Instruction::PUSH(2),
        Instruction::PUSH(3),
        Instruction::HALT,
    ];

    let instructions_result = machine.run(&instructions, 1000);
    assert_eq!(instructions_result, Ok(ProgramStatus::Halted));

    assert_eq!(*machine.get_stack(), vec![1, 3]);
    assert!(machine.get_output().is_empty());
    assert_eq!(*machine.get_pc(), 4);
    assert_eq!(*machine.get_step_count(), 4);
}

#[test]
fn jmp_pc_out_of_bounds() {
    let mut machine = Machine::new();

    let instructions: Vec<Instruction> = vec![
        Instruction::PUSH(1),
        Instruction::JMP(6),
        Instruction::PUSH(2),
        Instruction::PUSH(3),
        Instruction::HALT,
    ];

    let instructions_result = machine.run(&instructions, 1000);
    assert_eq!(instructions_result, Err(MachineError::IndexOutOfBounds(6)));
}

#[test]
fn jz_pc() {
    let mut machine = Machine::new();

    let instructions: Vec<Instruction> = vec![
        Instruction::PUSH(0),
        Instruction::PUSH(0),
        Instruction::ADD,
        Instruction::PUSH(1),
        Instruction::JZ(6),
        Instruction::PUSH(2),
        Instruction::PUSH(3),
        Instruction::HALT,
    ];

    let instructions_result = machine.run(&instructions, 1000);
    assert_eq!(instructions_result, Ok(ProgramStatus::Halted));

    assert_eq!(*machine.get_stack(), vec![0, 1, 3]);
    assert!(machine.get_output().is_empty());
    assert_eq!(*machine.get_pc(), 7);
    assert_eq!(*machine.get_step_count(), 7);
}

#[test]
fn jz_pc_out_of_bounds() {
    let mut machine = Machine::new();

    let instructions: Vec<Instruction> = vec![
        Instruction::PUSH(0),
        Instruction::PUSH(0),
        Instruction::ADD,
        Instruction::PUSH(1),
        Instruction::JZ(10),
        Instruction::PUSH(2),
        Instruction::PUSH(3),
        Instruction::HALT,
    ];

    let instructions_result = machine.run(&instructions, 1000);
    assert_eq!(instructions_result, Err(MachineError::IndexOutOfBounds(10)));
}

#[test]
fn jnz_pc() {
    let mut machine = Machine::new();

    let instructions: Vec<Instruction> = vec![
        Instruction::PUSH(1),
        Instruction::JNZ(3),
        Instruction::PUSH(2),
        Instruction::PUSH(3),
        Instruction::HALT,
    ];

    let instructions_result = machine.run(&instructions, 1000);
    assert_eq!(instructions_result, Ok(ProgramStatus::Halted));

    assert_eq!(*machine.get_stack(), vec![1, 3]);
    assert!(machine.get_output().is_empty());
    assert_eq!(*machine.get_pc(), 4);
    assert_eq!(*machine.get_step_count(), 4);
}

#[test]
fn jnz_pc_out_of_bounds() {
    let mut machine = Machine::new();

    let instructions: Vec<Instruction> = vec![
        Instruction::PUSH(1),
        Instruction::JNZ(5),
        Instruction::PUSH(2),
        Instruction::PUSH(3),
        Instruction::HALT,
    ];

    let instructions_result = machine.run(&instructions, 1000);
    assert_eq!(instructions_result, Err(MachineError::IndexOutOfBounds(5)));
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

    let instructions_result = machine.run(&instructions, 1000);
    assert_eq!(instructions_result, Ok(ProgramStatus::Halted));

    // Then we assert again against the new values
    assert_eq!(*machine.get_stack(), vec![2, 10]);
    assert_eq!(*machine.get_output(), vec![5]);
    assert_eq!(*machine.get_pc(), 4);
}

#[test]
fn stack_underflow_on_print_empty_stack() {
    let mut machine = Machine::new();

    let instructions: Vec<Instruction> = vec![Instruction::PRINT, Instruction::HALT];

    let instructions_result = machine.run(&instructions, 1000);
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

    let instructions_result = machine.run(&instructions, 1000);
    assert_eq!(instructions_result, Ok(ProgramStatus::Halted));

    assert_eq!(*machine.get_stack(), vec![2, 10]);
    assert!(machine.get_output().is_empty());
    assert_eq!(*machine.get_pc(), 2);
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

    let instructions_result = machine.run(&instructions, 1000);
    assert_eq!(instructions_result, Ok(ProgramStatus::Halted));

    assert_eq!(*machine.get_stack(), vec![12]);
    assert_eq!(*machine.get_output(), vec![252]);
    assert_eq!(*machine.get_pc(), 7);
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

    let instructions_result = machine.run(&instructions, 1000);
    assert_eq!(instructions_result, Ok(ProgramStatus::Halted));

    assert!(machine.get_stack().is_empty());
    assert_eq!(*machine.get_output(), vec![1, 2]);
    assert_eq!(*machine.get_pc(), 4);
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

    let instructions_result = machine.run(&instructions, 1000);
    assert_eq!(instructions_result, Ok(ProgramStatus::Halted));

    assert!(machine.get_stack().is_empty());
    assert_eq!(*machine.get_output(), vec![1, 2]);
    assert_eq!(*machine.get_pc(), 4);
}

#[test]
fn index_out_of_bounds_on_empty_instructions() {
    let mut machine = Machine::new();

    let instructions: Vec<Instruction> = vec![];

    let instructions_result = machine.run(&instructions, 1000);
    assert_eq!(instructions_result, Err(MachineError::IndexOutOfBounds(0)));
}

#[test]
fn index_out_of_bounds_on_instructions_with_no_halt() {
    let mut machine = Machine::new();

    let instructions: Vec<Instruction> = vec![Instruction::PUSH(1), Instruction::PUSH(1)];

    let instructions_result = machine.run(&instructions, 1000);
    assert_eq!(instructions_result, Err(MachineError::IndexOutOfBounds(2)));
}

#[test]
fn check_flags_after_add_stack_overflow() {
    let mut machine = Machine::new();

    let instructions: Vec<Instruction> = vec![
        Instruction::PUSH(255),
        Instruction::PUSH(1),
        Instruction::HALT,
    ];

    let instructions_result = machine.run(&instructions, 1000);
    assert_eq!(instructions_result, Ok(ProgramStatus::Halted));

    // Before ADD, Z and C shouldn't be set
    assert_eq!(format!("{}", machine.get_status()), "nv-bdizc");

    let instructions: Vec<Instruction> = vec![Instruction::ADD, Instruction::HALT];

    let instructions_result = machine.run(&instructions, 1000);
    assert_eq!(instructions_result, Ok(ProgramStatus::Halted));

    // After ADD, Z and C should be set
    assert_eq!(format!("{}", machine.get_status()), "nv-bdiZC");
}

#[test]
fn check_flags_after_small_add() {
    let mut machine = Machine::new();

    let instructions: Vec<Instruction> = vec![
        Instruction::PUSH(2),
        Instruction::PUSH(3),
        Instruction::ADD,
        Instruction::HALT,
    ];

    let instructions_result = machine.run(&instructions, 1000);
    assert_eq!(instructions_result, Ok(ProgramStatus::Halted));

    // After ADD, status remains unchanged
    assert_eq!(format!("{}", machine.get_status()), "nv-bdizc");
}

#[test]
fn check_flags_after_big_add() {
    let mut machine = Machine::new();

    let instructions: Vec<Instruction> = vec![
        Instruction::PUSH(100),
        Instruction::PUSH(100),
        Instruction::ADD,
        Instruction::HALT,
    ];

    let instructions_result = machine.run(&instructions, 1000);
    assert_eq!(instructions_result, Ok(ProgramStatus::Halted));

    // After ADD, only N should be set
    assert_eq!(format!("{}", machine.get_status()), "Nv-bdizc");
}

#[test]
fn check_flags_after_sub() {
    let mut machine = Machine::new();

    let instructions: Vec<Instruction> = vec![
        Instruction::PUSH(5),
        Instruction::PUSH(5),
        Instruction::HALT,
    ];

    let instructions_result = machine.run(&instructions, 1000);
    assert_eq!(instructions_result, Ok(ProgramStatus::Halted));

    // Before SUB, Z and C shouldn't be set
    assert_eq!(format!("{}", machine.get_status()), "nv-bdizc");

    let instructions: Vec<Instruction> = vec![Instruction::SUB, Instruction::HALT];

    let instructions_result = machine.run(&instructions, 1000);
    assert_eq!(instructions_result, Ok(ProgramStatus::Halted));

    // After SUB, Z and C should be set
    assert_eq!(format!("{}", machine.get_status()), "nv-bdiZC");
}

#[test]
fn check_flags_after_sub_below_zero() {
    let mut machine = Machine::new();

    let instructions: Vec<Instruction> = vec![
        Instruction::PUSH(0),
        Instruction::PUSH(1),
        Instruction::SUB,
        Instruction::HALT,
    ];

    let instructions_result = machine.run(&instructions, 1000);
    assert_eq!(instructions_result, Ok(ProgramStatus::Halted));

    // After SUB, only N should be set
    assert_eq!(format!("{}", machine.get_status()), "Nv-bdizc");
}

#[test]
fn check_flags_after_bigger_sub_below_zero() {
    let mut machine = Machine::new();

    let instructions: Vec<Instruction> = vec![
        Instruction::PUSH(3),
        Instruction::PUSH(5),
        Instruction::SUB,
        Instruction::HALT,
    ];

    let instructions_result = machine.run(&instructions, 1000);
    assert_eq!(instructions_result, Ok(ProgramStatus::Halted));

    // After SUB, only N should be set
    assert_eq!(format!("{}", machine.get_status()), "Nv-bdizc");
}

#[test]
fn check_flags_complex_workflow() {
    let mut machine = Machine::new();

    let instructions: Vec<Instruction> = vec![
        Instruction::PUSH(0),
        Instruction::PUSH(0),
        Instruction::ADD,
        Instruction::HALT,
    ];

    let instructions_result = machine.run(&instructions, 1000);
    assert_eq!(instructions_result, Ok(ProgramStatus::Halted));

    // After ADD, only Z should be set
    assert_eq!(format!("{}", machine.get_status()), "nv-bdiZc");

    let instructions: Vec<Instruction> = vec![
        Instruction::PUSH(9),
        Instruction::DUP,
        Instruction::SWAP,
        Instruction::POP,
        Instruction::PRINT,
        Instruction::HALT,
    ];

    let instructions_result = machine.run(&instructions, 1000);
    assert_eq!(instructions_result, Ok(ProgramStatus::Halted));

    // After the instructions, should have the same status
    assert_eq!(format!("{}", machine.get_status()), "nv-bdiZc");
}

#[test]
fn countdown_instructions() {
    let mut machine = Machine::new();

    let instructions: Vec<Instruction> = vec![
        Instruction::PUSH(5),
        Instruction::DUP,
        Instruction::PRINT,
        Instruction::PUSH(1),
        Instruction::SUB,
        Instruction::JNZ(1),
        Instruction::HALT,
    ];

    let instructions_result = machine.run(&instructions, 1000);
    assert_eq!(instructions_result, Ok(ProgramStatus::Halted));

    assert_eq!(*machine.get_stack(), vec![0]);
    assert_eq!(*machine.get_output(), vec![5, 4, 3, 2, 1]);
    assert_eq!(*machine.get_step_count(), 27);
}

fn build_multiplication_program(counter: u8, accumulator: u8) -> Vec<Instruction> {
    let instructions: Vec<Instruction> = vec![
        Instruction::PUSH(counter),
        Instruction::PUSH(0),
        Instruction::ADD,
        Instruction::PUSH(0),
        Instruction::JZ(12),
        Instruction::PUSH(accumulator),
        Instruction::ADD,
        Instruction::SWAP,
        Instruction::PUSH(1),
        Instruction::SUB,
        Instruction::SWAP,
        Instruction::JNZ(5),
        Instruction::PRINT,
        Instruction::HALT,
    ];

    instructions
}

#[test]
fn first_multiplication_instructions() {
    let mut machine = Machine::new();

    let instructions: Vec<Instruction> = build_multiplication_program(6, 7);

    let instructions_result = machine.run(&instructions, 1000);
    assert_eq!(instructions_result, Ok(ProgramStatus::Halted));

    assert_eq!(*machine.get_stack(), vec![0]);
    assert_eq!(*machine.get_output(), vec![42]);
}

#[test]
fn second_multiplication_instructions() {
    let mut machine = Machine::new();

    let instructions: Vec<Instruction> = build_multiplication_program(6, 0);

    let instructions_result = machine.run(&instructions, 1000);
    assert_eq!(instructions_result, Ok(ProgramStatus::Halted));

    assert_eq!(*machine.get_stack(), vec![0]);
    assert_eq!(*machine.get_output(), vec![0]);
}

#[test]
fn third_multiplication_instructions() {
    let mut machine = Machine::new();

    let instructions: Vec<Instruction> = build_multiplication_program(10, 25);

    let instructions_result = machine.run(&instructions, 1000);
    assert_eq!(instructions_result, Ok(ProgramStatus::Halted));

    assert_eq!(*machine.get_stack(), vec![0]);
    assert_eq!(*machine.get_output(), vec![250]);
}

#[test]
fn fourth_multiplication_instructions() {
    let mut machine = Machine::new();

    let instructions: Vec<Instruction> = build_multiplication_program(0, 6);

    let instructions_result = machine.run(&instructions, 1000);
    assert_eq!(instructions_result, Ok(ProgramStatus::Halted));

    assert_eq!(*machine.get_stack(), vec![0]);
    assert_eq!(*machine.get_output(), vec![0]);
}
