use tinyvm::{EncodeError, Instruction, MEMORY_SIZE, Machine, MachineError, ProgramStatus, encode};

fn run_helper(
    instructions: &[Instruction],
    limit: usize,
) -> Result<(Machine, Result<ProgramStatus, MachineError>), EncodeError> {
    let mut machine = Machine::new();

    let encode_result = encode(instructions)?;
    let load_result = machine.load(&encode_result);
    assert_eq!(load_result, Ok(()));

    let result = machine.run(limit);

    Ok((machine, result))
}

fn run_on(
    machine: &mut Machine,
    instructions: &[Instruction],
    limit: usize,
) -> Result<Result<ProgramStatus, MachineError>, EncodeError> {
    let encode_result = encode(instructions)?;
    let load_result = machine.load(&encode_result);
    assert_eq!(load_result, Ok(()));

    Ok(machine.run(limit))
}

#[test]
fn build_machine() {
    let machine = Machine::new();

    assert!(machine.get_stack().is_empty());
    assert!(machine.get_output().is_empty());
    assert_eq!(machine.get_pc(), 0);
    assert_eq!(machine.get_sp(), 0xFF);
    assert_eq!(machine.get_status().get(), 0);
    assert!(!machine.get_has_halted());
    assert_eq!(machine.get_step_count(), 0);
    assert_eq!(*machine.get_memory(), [0; MEMORY_SIZE]);
}

#[test]
fn read_byte() {
    let machine = Machine::new();

    let byte = machine.read_byte(0x0600);
    assert_eq!(byte, 0);
}

#[test]
fn add_bytes() -> Result<(), EncodeError> {
    // Now we run a few instructions
    let instructions: Vec<Instruction> = vec![
        Instruction::PUSH(2),
        Instruction::PUSH(10),
        Instruction::PUSH(15),
        Instruction::ADD,
        Instruction::HALT,
    ];

    let (machine, result) = run_helper(&instructions, 1000)?;

    assert_eq!(result, Ok(ProgramStatus::Halted));

    // Then we assert again against the new values
    assert_eq!(machine.get_stack(), vec![2, 25]);
    assert!(machine.get_output().is_empty());
    assert_eq!(machine.get_pc(), 0x0607);

    Ok(())
}

#[test]
fn add_bytes_over_u8() -> Result<(), EncodeError> {
    // Run a few instructions
    let instructions: Vec<Instruction> = vec![
        Instruction::PUSH(255),
        Instruction::PUSH(1),
        Instruction::ADD,
        Instruction::HALT,
    ];

    let (machine, result) = run_helper(&instructions, 1000)?;

    assert_eq!(result, Ok(ProgramStatus::Halted));

    // Then we assert that it went back to 0
    assert_eq!(machine.get_stack(), vec![0]);
    assert!(machine.get_output().is_empty());
    assert_eq!(machine.get_pc(), 0x0605);

    Ok(())
}

#[test]
fn stack_underflow_on_add_empty_stack() -> Result<(), EncodeError> {
    let instructions: Vec<Instruction> = vec![Instruction::ADD, Instruction::HALT];

    let (_, result) = run_helper(&instructions, 1000)?;
    assert_eq!(result, Err(MachineError::StackUnderflow(0x0600)));

    Ok(())
}

#[test]
fn stack_underflow_on_add_one_item_stack() -> Result<(), EncodeError> {
    let instructions: Vec<Instruction> =
        vec![Instruction::PUSH(1), Instruction::ADD, Instruction::HALT];

    let (_, result) = run_helper(&instructions, 1000)?;
    assert_eq!(result, Err(MachineError::StackUnderflow(0x0602)));

    Ok(())
}

#[test]
fn sub_bytes() -> Result<(), EncodeError> {
    // Now we run a few instructions
    let instructions: Vec<Instruction> = vec![
        Instruction::PUSH(2),
        Instruction::PUSH(10),
        Instruction::PUSH(5),
        Instruction::SUB,
        Instruction::HALT,
    ];

    let (machine, result) = run_helper(&instructions, 1000)?;

    assert_eq!(result, Ok(ProgramStatus::Halted));

    // Then we assert again against the new values
    assert_eq!(machine.get_stack(), vec![2, 5]);
    assert!(machine.get_output().is_empty());
    assert_eq!(machine.get_pc(), 0x0607);

    Ok(())
}

#[test]
fn sub_bytes_over_u8() -> Result<(), EncodeError> {
    // Run a few instructions
    let instructions: Vec<Instruction> = vec![
        Instruction::PUSH(0),
        Instruction::PUSH(1),
        Instruction::SUB,
        Instruction::HALT,
    ];

    let (machine, result) = run_helper(&instructions, 1000)?;

    assert_eq!(result, Ok(ProgramStatus::Halted));

    // Then we assert that it went back to 255
    assert_eq!(machine.get_stack(), vec![255]);
    assert!(machine.get_output().is_empty());
    assert_eq!(machine.get_pc(), 0x0605);

    Ok(())
}

#[test]
fn stack_underflow_on_sub_empty_stack() -> Result<(), EncodeError> {
    let instructions: Vec<Instruction> = vec![Instruction::SUB, Instruction::HALT];

    let (_, result) = run_helper(&instructions, 1000)?;
    assert_eq!(result, Err(MachineError::StackUnderflow(0x0600)));

    Ok(())
}

#[test]
fn stack_underflow_on_sub_one_item_stack() -> Result<(), EncodeError> {
    let instructions: Vec<Instruction> =
        vec![Instruction::PUSH(1), Instruction::SUB, Instruction::HALT];

    let (_, result) = run_helper(&instructions, 1000)?;
    assert_eq!(result, Err(MachineError::StackUnderflow(0x0602)));

    Ok(())
}

#[test]
fn pop_bytes() -> Result<(), EncodeError> {
    // Run a few instructions
    let instructions: Vec<Instruction> = vec![
        Instruction::PUSH(1),
        Instruction::PUSH(2),
        Instruction::POP,
        Instruction::HALT,
    ];

    let (machine, result) = run_helper(&instructions, 1000)?;

    assert_eq!(result, Ok(ProgramStatus::Halted));

    assert_eq!(machine.get_stack(), vec![1]);
    assert!(machine.get_output().is_empty());
    assert_eq!(machine.get_pc(), 0x0605);

    Ok(())
}

#[test]
fn stack_underflow_on_pop_empty_stack() -> Result<(), EncodeError> {
    let instructions: Vec<Instruction> = vec![Instruction::POP, Instruction::HALT];

    let (_, result) = run_helper(&instructions, 1000)?;
    assert_eq!(result, Err(MachineError::StackUnderflow(0x0600)));

    Ok(())
}

#[test]
fn dup_bytes() -> Result<(), EncodeError> {
    // Run a few instructions
    let instructions: Vec<Instruction> =
        vec![Instruction::PUSH(7), Instruction::DUP, Instruction::HALT];

    let (machine, result) = run_helper(&instructions, 1000)?;

    assert_eq!(result, Ok(ProgramStatus::Halted));

    assert_eq!(machine.get_stack(), vec![7, 7]);
    assert!(machine.get_output().is_empty());
    assert_eq!(machine.get_pc(), 0x0603);

    Ok(())
}

#[test]
fn stack_underflow_on_dup_empty_stack() -> Result<(), EncodeError> {
    let instructions: Vec<Instruction> = vec![Instruction::DUP, Instruction::HALT];

    let (_, result) = run_helper(&instructions, 1000)?;
    assert_eq!(result, Err(MachineError::StackUnderflow(0x0600)));

    Ok(())
}

#[test]
fn swap_bytes() -> Result<(), EncodeError> {
    // Run a few instructions
    let instructions: Vec<Instruction> = vec![
        Instruction::PUSH(1),
        Instruction::PUSH(2),
        Instruction::SWAP,
        Instruction::HALT,
    ];

    let (machine, result) = run_helper(&instructions, 1000)?;

    assert_eq!(result, Ok(ProgramStatus::Halted));

    assert_eq!(machine.get_stack(), vec![2, 1]);
    assert!(machine.get_output().is_empty());
    assert_eq!(machine.get_pc(), 0x0605);

    Ok(())
}

#[test]
fn swap_bytes_with_two_prints() -> Result<(), EncodeError> {
    // Run a few instructions
    let instructions: Vec<Instruction> = vec![
        Instruction::PUSH(1),
        Instruction::PUSH(2),
        Instruction::SWAP,
        Instruction::PRINT,
        Instruction::PRINT,
        Instruction::HALT,
    ];

    let (machine, result) = run_helper(&instructions, 1000)?;

    assert_eq!(result, Ok(ProgramStatus::Halted));

    assert!(machine.get_stack().is_empty());
    assert_eq!(*machine.get_output(), vec![1, 2]);
    assert_eq!(machine.get_pc(), 0x0607);

    Ok(())
}

#[test]
fn stack_underflow_on_swap_empty_stack() -> Result<(), EncodeError> {
    let instructions: Vec<Instruction> = vec![Instruction::SWAP, Instruction::HALT];

    let (_, result) = run_helper(&instructions, 1000)?;

    assert_eq!(result, Err(MachineError::StackUnderflow(0x0600)));

    Ok(())
}

#[test]
fn stack_underflow_on_swap_one_item_stack() -> Result<(), EncodeError> {
    let instructions: Vec<Instruction> =
        vec![Instruction::PUSH(1), Instruction::SWAP, Instruction::HALT];

    let (_, result) = run_helper(&instructions, 1000)?;

    assert_eq!(result, Err(MachineError::StackUnderflow(0x0602)));

    Ok(())
}

#[test]
fn jmp_pc() -> Result<(), EncodeError> {
    let instructions: Vec<Instruction> = vec![
        Instruction::PUSH(1),
        Instruction::JMP(3),
        Instruction::PUSH(2),
        Instruction::PUSH(3),
        Instruction::HALT,
    ];

    let (machine, result) = run_helper(&instructions, 1000)?;

    assert_eq!(result, Ok(ProgramStatus::Halted));

    assert_eq!(machine.get_stack(), vec![1, 3]);
    assert!(machine.get_output().is_empty());
    assert_eq!(machine.get_pc(), 0x0609);
    assert_eq!(machine.get_step_count(), 4);

    Ok(())
}

#[test]
fn jz_pc() -> Result<(), EncodeError> {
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

    let (machine, result) = run_helper(&instructions, 1000)?;
    assert_eq!(result, Ok(ProgramStatus::Halted));

    assert_eq!(machine.get_stack(), vec![0, 1, 3]);
    assert!(machine.get_output().is_empty());
    assert_eq!(machine.get_pc(), 0x060E);
    assert_eq!(machine.get_step_count(), 7);

    Ok(())
}

#[test]
fn jnz_pc() -> Result<(), EncodeError> {
    let instructions: Vec<Instruction> = vec![
        Instruction::PUSH(1),
        Instruction::JNZ(3),
        Instruction::PUSH(2),
        Instruction::PUSH(3),
        Instruction::HALT,
    ];

    let (machine, result) = run_helper(&instructions, 1000)?;
    assert_eq!(result, Ok(ProgramStatus::Halted));

    assert_eq!(machine.get_stack(), vec![1, 3]);
    assert!(machine.get_output().is_empty());
    assert_eq!(machine.get_pc(), 0x0609);
    assert_eq!(machine.get_step_count(), 4);

    Ok(())
}

#[test]
fn print_byte() -> Result<(), EncodeError> {
    // Now we add a few instructions
    let instructions: Vec<Instruction> = vec![
        Instruction::PUSH(2),
        Instruction::PUSH(10),
        Instruction::PUSH(5),
        Instruction::PRINT,
        Instruction::HALT,
    ];

    let (machine, result) = run_helper(&instructions, 1000)?;
    assert_eq!(result, Ok(ProgramStatus::Halted));

    // Then we assert again against the new values
    assert_eq!(machine.get_stack(), vec![2, 10]);
    assert_eq!(*machine.get_output(), vec![5]);
    assert_eq!(machine.get_pc(), 0x0607);

    Ok(())
}

#[test]
fn stack_underflow_on_print_empty_stack() -> Result<(), EncodeError> {
    let instructions: Vec<Instruction> = vec![Instruction::PRINT, Instruction::HALT];

    let (_, result) = run_helper(&instructions, 1000)?;
    assert_eq!(result, Err(MachineError::StackUnderflow(0x0600)));

    Ok(())
}

#[test]
fn read_instructions() -> Result<(), EncodeError> {
    let instructions: Vec<Instruction> = vec![
        Instruction::PUSH(2),
        Instruction::PUSH(10),
        Instruction::HALT,
    ];

    let (machine, result) = run_helper(&instructions, 1000)?;
    assert_eq!(result, Ok(ProgramStatus::Halted));

    assert_eq!(machine.get_stack(), vec![2, 10]);
    assert!(machine.get_output().is_empty());
    assert_eq!(machine.get_pc(), 0x0604);

    Ok(())
}

#[test]
fn read_basic_instructions() -> Result<(), EncodeError> {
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

    let (machine, result) = run_helper(&instructions, 1000)?;
    assert_eq!(result, Ok(ProgramStatus::Halted));

    assert_eq!(machine.get_stack(), vec![12]);
    assert_eq!(*machine.get_output(), vec![252]);
    assert_eq!(machine.get_pc(), 0x060B);

    Ok(())
}

#[test]
fn read_complex_instructions() -> Result<(), EncodeError> {
    let instructions: Vec<Instruction> = vec![
        Instruction::PUSH(1),
        Instruction::PRINT,
        Instruction::PUSH(2),
        Instruction::PRINT,
        Instruction::HALT,
    ];

    let (machine, result) = run_helper(&instructions, 1000)?;
    assert_eq!(result, Ok(ProgramStatus::Halted));

    assert!(machine.get_stack().is_empty());
    assert_eq!(*machine.get_output(), vec![1, 2]);
    assert_eq!(machine.get_pc(), 0x0606);

    Ok(())
}

#[test]
fn instructions_after_halt_ignored() -> Result<(), EncodeError> {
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

    let (machine, result) = run_helper(&instructions, 1000)?;
    assert_eq!(result, Ok(ProgramStatus::Halted));

    assert!(machine.get_stack().is_empty());
    assert_eq!(*machine.get_output(), vec![1, 2]);
    assert_eq!(machine.get_pc(), 0x0606);

    Ok(())
}

#[test]
fn check_flags_after_add_stack_overflow() -> Result<(), EncodeError> {
    let mut machine = Machine::new();

    let instructions: Vec<Instruction> = vec![
        Instruction::PUSH(255),
        Instruction::PUSH(1),
        Instruction::HALT,
    ];

    let result = run_on(&mut machine, &instructions, 1000)?;
    assert_eq!(result, Ok(ProgramStatus::Halted));

    // Before ADD, Z and C shouldn't be set
    assert_eq!(format!("{}", machine.get_status()), "nv-bdizc");

    let instructions: Vec<Instruction> = vec![Instruction::ADD, Instruction::HALT];

    let result = run_on(&mut machine, &instructions, 1000)?;
    assert_eq!(result, Ok(ProgramStatus::Halted));

    // After ADD, Z and C should be set
    assert_eq!(format!("{}", machine.get_status()), "nv-bdiZC");
    assert_eq!(machine.get_stack(), vec![0]);

    Ok(())
}

#[test]
fn check_flags_after_small_add() -> Result<(), EncodeError> {
    let instructions: Vec<Instruction> = vec![
        Instruction::PUSH(2),
        Instruction::PUSH(3),
        Instruction::ADD,
        Instruction::PRINT,
        Instruction::HALT,
    ];

    let (machine, result) = run_helper(&instructions, 1000)?;
    assert_eq!(result, Ok(ProgramStatus::Halted));

    // After ADD, status remains unchanged
    assert_eq!(format!("{}", machine.get_status()), "nv-bdizc");
    assert_eq!(*machine.get_output(), [5]);

    Ok(())
}

#[test]
fn check_flags_after_big_add() -> Result<(), EncodeError> {
    let instructions: Vec<Instruction> = vec![
        Instruction::PUSH(100),
        Instruction::PUSH(100),
        Instruction::ADD,
        Instruction::HALT,
    ];

    let (machine, result) = run_helper(&instructions, 1000)?;
    assert_eq!(result, Ok(ProgramStatus::Halted));

    // After ADD, only N should be set
    assert_eq!(format!("{}", machine.get_status()), "Nv-bdizc");

    Ok(())
}

#[test]
fn check_flags_after_sub() -> Result<(), EncodeError> {
    let mut machine = Machine::new();

    let instructions: Vec<Instruction> = vec![
        Instruction::PUSH(5),
        Instruction::PUSH(5),
        Instruction::HALT,
    ];

    let result = run_on(&mut machine, &instructions, 1000)?;
    assert_eq!(result, Ok(ProgramStatus::Halted));

    // Before SUB, Z and C shouldn't be set
    assert_eq!(format!("{}", machine.get_status()), "nv-bdizc");

    let instructions: Vec<Instruction> = vec![Instruction::SUB, Instruction::HALT];

    let result = run_on(&mut machine, &instructions, 1000)?;
    assert_eq!(result, Ok(ProgramStatus::Halted));

    // After SUB, Z and C should be set
    assert_eq!(format!("{}", machine.get_status()), "nv-bdiZC");

    Ok(())
}

#[test]
fn check_flags_after_sub_below_zero() -> Result<(), EncodeError> {
    let instructions: Vec<Instruction> = vec![
        Instruction::PUSH(0),
        Instruction::PUSH(1),
        Instruction::SUB,
        Instruction::HALT,
    ];

    let (machine, result) = run_helper(&instructions, 1000)?;

    assert_eq!(result, Ok(ProgramStatus::Halted));

    // After SUB, only N should be set
    assert_eq!(format!("{}", machine.get_status()), "Nv-bdizc");
    assert_eq!(machine.get_stack(), vec![0xFF]);

    Ok(())
}

#[test]
fn check_flags_after_bigger_sub_below_zero() -> Result<(), EncodeError> {
    let instructions: Vec<Instruction> = vec![
        Instruction::PUSH(3),
        Instruction::PUSH(5),
        Instruction::SUB,
        Instruction::HALT,
    ];

    let (machine, result) = run_helper(&instructions, 1000)?;

    assert_eq!(result, Ok(ProgramStatus::Halted));

    // After SUB, only N should be set
    assert_eq!(format!("{}", machine.get_status()), "Nv-bdizc");

    Ok(())
}

#[test]
fn check_flags_complex_workflow() -> Result<(), EncodeError> {
    let mut machine = Machine::new();

    let instructions: Vec<Instruction> = vec![
        Instruction::PUSH(0),
        Instruction::PUSH(0),
        Instruction::ADD,
        Instruction::HALT,
    ];

    let result = run_on(&mut machine, &instructions, 1000)?;
    assert_eq!(result, Ok(ProgramStatus::Halted));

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

    let result = run_on(&mut machine, &instructions, 1000)?;
    assert_eq!(result, Ok(ProgramStatus::Halted));

    // After the instructions, should have the same status
    assert_eq!(format!("{}", machine.get_status()), "nv-bdiZc");

    Ok(())
}

#[test]
fn countdown_instructions() -> Result<(), EncodeError> {
    let instructions: Vec<Instruction> = vec![
        Instruction::PUSH(5),
        Instruction::DUP,
        Instruction::PRINT,
        Instruction::PUSH(1),
        Instruction::SUB,
        Instruction::JNZ(1),
        Instruction::HALT,
    ];

    let (machine, result) = run_helper(&instructions, 1000)?;

    assert_eq!(result, Ok(ProgramStatus::Halted));

    assert_eq!(machine.get_stack(), vec![0]);
    assert_eq!(*machine.get_output(), vec![5, 4, 3, 2, 1]);
    assert_eq!(machine.get_step_count(), 27);
    assert_eq!(machine.get_cycle_count(), 52);
    assert_eq!(machine.get_pc(), 0x060A);
    assert_eq!(machine.get_sp(), 0xFE);
    assert_eq!(machine.read_byte(0x01FF), 0x00);
    assert_eq!(format!("{}", machine.get_status()), "nv-bdiZC");

    Ok(())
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
fn first_multiplication_instructions() -> Result<(), EncodeError> {
    let instructions: Vec<Instruction> = build_multiplication_program(6, 7);

    let (machine, result) = run_helper(&instructions, 1000)?;

    assert_eq!(result, Ok(ProgramStatus::Halted));

    assert_eq!(machine.get_stack(), vec![0]);
    assert_eq!(*machine.get_output(), vec![42]);

    Ok(())
}

#[test]
fn second_multiplication_instructions() -> Result<(), EncodeError> {
    let instructions: Vec<Instruction> = build_multiplication_program(6, 0);

    let (machine, result) = run_helper(&instructions, 1000)?;

    assert_eq!(result, Ok(ProgramStatus::Halted));

    assert_eq!(machine.get_stack(), vec![0]);
    assert_eq!(*machine.get_output(), vec![0]);

    Ok(())
}

#[test]
fn third_multiplication_instructions() -> Result<(), EncodeError> {
    let instructions: Vec<Instruction> = build_multiplication_program(10, 25);

    let (machine, result) = run_helper(&instructions, 1000)?;

    assert_eq!(result, Ok(ProgramStatus::Halted));

    assert_eq!(machine.get_stack(), vec![0]);
    assert_eq!(*machine.get_output(), vec![250]);

    Ok(())
}

#[test]
fn fourth_multiplication_instructions() -> Result<(), EncodeError> {
    let instructions: Vec<Instruction> = build_multiplication_program(0, 6);

    let (machine, result) = run_helper(&instructions, 1000)?;

    assert_eq!(result, Ok(ProgramStatus::Halted));

    assert_eq!(machine.get_stack(), vec![0]);
    assert_eq!(*machine.get_output(), vec![0]);

    Ok(())
}

#[test]
fn first_unknown_opcode() {
    let mut machine = Machine::new();

    // Load byte 0xFF
    let load_result = machine.load(&[0xFF]);
    assert_eq!(load_result, Ok(()));

    let result = machine.run(1000);
    assert_eq!(result, Err(MachineError::InvalidOpcode(0xFF, 0x0600)));
}

#[test]
fn second_unknown_opcode() {
    let mut machine = Machine::new();

    // Load byte 0x0D
    let load_result = machine.load(&[0x0D]);
    assert_eq!(load_result, Ok(()));

    let result = machine.run(1000);
    assert_eq!(result, Err(MachineError::InvalidOpcode(0x0D, 0x0600)));
}

#[test]
fn jump_into_untouched_memory() {
    let mut machine = Machine::new();

    let load_result = machine.load(&[0x09, 0x00, 0x07]);
    assert_eq!(load_result, Ok(()));

    let result = machine.run(1000);

    assert_eq!(result, Ok(ProgramStatus::Halted));
    assert_eq!(machine.get_pc(), 0x0700);
    assert_eq!(machine.get_step_count(), 2);
}

#[test]
fn wrap_around_at_the_end_of_memory() {
    let mut machine = Machine::new();

    machine.write_byte(0x01, 0xFFFF);
    machine.write_byte(0x2A, 0x0000);
    machine.write_byte(0x0C, 0x0001);
    machine.write_byte(0x00, 0x0002);

    machine.set_pc(0xFFFF);

    let result = machine.run(1000);

    assert_eq!(result, Ok(ProgramStatus::Halted));
    assert_eq!(machine.get_output(), &vec![42]);
}

#[test]
fn small_push_workflow() -> Result<(), EncodeError> {
    let instructions: Vec<Instruction> = vec![
        Instruction::PUSH(1),
        Instruction::PUSH(2),
        Instruction::PUSH(3),
        Instruction::HALT,
    ];

    let (machine, result) = run_helper(&instructions, 1000)?;
    assert_eq!(result, Ok(ProgramStatus::Halted));

    assert_eq!(machine.read_byte(0x01FF), 1);
    assert_eq!(machine.read_byte(0x01FE), 2);
    assert_eq!(machine.read_byte(0x01FD), 3);

    assert_eq!(machine.get_stack(), [1, 2, 3]);
    assert_eq!(machine.get_sp(), 0xFC);

    Ok(())
}

#[test]
fn small_push_print_workflow() -> Result<(), EncodeError> {
    let instructions: Vec<Instruction> = vec![
        Instruction::PUSH(1),
        Instruction::PUSH(2),
        Instruction::PUSH(3),
        Instruction::PRINT,
        Instruction::PUSH(4),
        Instruction::HALT,
    ];

    let (machine, result) = run_helper(&instructions, 1000)?;
    assert_eq!(result, Ok(ProgramStatus::Halted));

    assert_eq!(machine.read_byte(0x01FF), 1);
    assert_eq!(machine.read_byte(0x01FE), 2);
    assert_eq!(machine.read_byte(0x01FD), 4);

    assert_eq!(machine.get_stack(), [1, 2, 4]);
    assert_eq!(*machine.get_output(), [3]);
    assert_eq!(machine.get_sp(), 0xFC);

    Ok(())
}

#[test]
fn first_store_workflow() -> Result<(), EncodeError> {
    let mut machine = Machine::new();

    let load_result = machine.load(&[0x01, 0x2A, 0x08, 0x00, 0x02, 0x07, 0x00, 0x02, 0x0C, 0x00]);
    assert_eq!(load_result, Ok(()));

    let result = machine.run(1000);
    assert_eq!(result, Ok(ProgramStatus::Halted));

    assert_eq!(machine.read_byte(0x0200), 0x2A);
    assert_eq!(*machine.get_output(), [42]);

    Ok(())
}

#[test]
fn second_store_workflow() -> Result<(), EncodeError> {
    let mut machine = Machine::new();

    let load_result = machine.load(&[0x01, 0x63, 0x08, 0x06, 0x06, 0x01, 0x00, 0x0C, 0x00]);
    assert_eq!(load_result, Ok(()));

    let result = machine.run(1000);
    assert_eq!(result, Ok(ProgramStatus::Halted));

    assert_eq!(machine.read_byte(0x0606), 0x63);
    assert_eq!(*machine.get_output(), [99]);

    Ok(())
}

#[test]
fn third_store_workflow() -> Result<(), EncodeError> {
    let mut machine = Machine::new();

    let load_result = machine.load(&[0x01, 0x05, 0x01, 0x07, 0x08, 0xFF, 0x01, 0x0C, 0x00]);
    assert_eq!(load_result, Ok(()));

    let result = machine.run(1000);
    assert_eq!(result, Ok(ProgramStatus::Halted));

    assert_eq!(machine.read_byte(0x01FF), 0x07);
    assert_eq!(*machine.get_output(), [7]);

    Ok(())
}

#[test]
fn limit_push_workflow() -> Result<(), EncodeError> {
    let instructions: Vec<Instruction> = vec![Instruction::PUSH(1); 255];

    let (machine, result) = run_helper(&instructions, 1000)?;
    assert_eq!(result, Ok(ProgramStatus::Halted));
    assert_eq!(machine.get_sp(), 0x00);

    Ok(())
}

#[test]
fn limit_push_workflow_stack_overflow() -> Result<(), EncodeError> {
    let push_instructions: Vec<Instruction> = vec![Instruction::PUSH(1); 255];
    let last_instructions: Vec<Instruction> = vec![Instruction::PUSH(1), Instruction::HALT];

    let instructions: Vec<Instruction> = [push_instructions, last_instructions].concat();

    let (_, result) = run_helper(&instructions, 1000)?;
    assert_eq!(result, Err(MachineError::StackOverflow(0x07FE)));

    Ok(())
}

#[test]
fn dup_limit_push_workflow_stac_overflow() {
    let mut machine = Machine::new();

    let mut instructions: Vec<u8> = vec![0x01; 510]; // 255 PUSH 01
    instructions.push(0x03);

    let load_result = machine.load(&instructions);
    assert_eq!(load_result, Ok(()));

    for _ in 0..255 {
        let result = machine.step();
        assert_eq!(result.map(|r| r.status), Ok(ProgramStatus::Running));
    }

    let current_memory = machine.get_memory().clone();
    let current_sp = machine.get_sp();
    let current_pc = machine.get_pc();
    let current_stack = machine.get_stack();

    let result = machine.step();
    assert_eq!(result, Err(MachineError::StackOverflow(0x07FE)));

    assert_eq!(current_memory, machine.get_memory().clone());
    assert_eq!(current_sp, machine.get_sp());
    assert_eq!(current_pc, machine.get_pc());
    assert_eq!(current_stack, machine.get_stack());
}

#[test]
fn push_step() {
    let mut machine = Machine::new();

    let instructions: Vec<u8> = vec![0x01, 0x05];

    let load_result = machine.load(&instructions);
    assert_eq!(load_result, Ok(()));

    let result = machine.step();
    assert_eq!(result.map(|r| r.cycles), Ok(2));

    assert_eq!(machine.get_cycle_count(), 2);
}

#[test]
fn taken_jnz() {
    let mut machine = Machine::new();

    let instructions: Vec<u8> = vec![0x01, 0x05, 0x0B, 0x00, 0x06, 0x00];

    let load_result = machine.load(&instructions);
    assert_eq!(load_result, Ok(()));

    let first_result = machine.step();
    assert_eq!(first_result.map(|r| r.status), Ok(ProgramStatus::Running));

    let second_result = machine.step();
    assert_eq!(second_result.map(|r| r.cycles), Ok(4));

    assert_eq!(machine.get_cycle_count(), 6);
}

#[test]
fn untaken_jnz() {
    let mut machine = Machine::new();

    let instructions: Vec<u8> = vec![0x01, 0x00, 0x01, 0x00, 0x05, 0x0B, 0x00, 0x06, 0x00];

    let load_result = machine.load(&instructions);
    assert_eq!(load_result, Ok(()));

    for _ in 0..3 {
        let _ = machine.step();
    }

    let result = machine.step();
    assert_eq!(result.map(|r| r.cycles), Ok(3));
    assert_eq!(machine.get_pc(), 0x0608)
}

#[test]
fn get_cycle_count() {
    let mut machine = Machine::new();

    let instructions: Vec<u8> = vec![0x0A, 0x06, 0x06, 0x01, 0x09, 0x0C, 0x00];

    let load_result = machine.load(&instructions);
    assert_eq!(load_result, Ok(()));

    let result = machine.run(1000);

    assert_eq!(result, Ok(ProgramStatus::Halted));
    assert_eq!(*machine.get_output(), [9]);
    assert_eq!(machine.get_cycle_count(), 7);
}

#[test]
fn get_second_cycle_count() {
    let mut machine = Machine::new();

    let instructions: Vec<u8> = vec![0x09, 0x05, 0x06, 0x01, 0x01, 0x01, 0x07, 0x0C, 0x00];

    let load_result = machine.load(&instructions);
    assert_eq!(load_result, Ok(()));

    let result = machine.run(1000);

    assert_eq!(result, Ok(ProgramStatus::Halted));
    assert_eq!(*machine.get_output(), [7]);
    assert_eq!(machine.get_cycle_count(), 7);
}

#[test]
fn double_halt_properly_updates_program() {
    let mut machine = Machine::new();

    let load_result = machine.load(&[0x00]);
    assert_eq!(load_result, Ok(()));

    let first_step_result = machine.step();
    assert_eq!(
        first_step_result.map(|r| r.status),
        Ok(ProgramStatus::Halted)
    );

    let second_step_result = machine.step();
    assert_eq!(
        second_step_result.map(|r| r.status),
        Ok(ProgramStatus::Halted)
    );
    assert_eq!(machine.get_pc(), 0x0600);

    assert_eq!(machine.get_cycle_count(), 2);
    assert_eq!(machine.get_step_count(), 2);
    assert_eq!(machine.get_pc(), 0x0600);
}

#[test]
fn step_limit_report() {
    let mut machine = Machine::new();

    let instructions: Vec<u8> = vec![0x09, 0x00, 0x06];

    let load_result = machine.load(&instructions);
    assert_eq!(load_result, Ok(()));

    let result = machine.run(100);

    assert_eq!(result, Err(MachineError::StepLimit(100)));
}
