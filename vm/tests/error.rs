use tinyvm::{LoadError, MachineError};

#[test]
fn display_invalid_opcode() {
    let error = MachineError::InvalidOpcode(5, 0x6000);
    assert_eq!(
        error.to_string(),
        "invalid opcode. byte: 0x05, address: 0x6000"
    );
}

#[test]
fn display_stack_overflow() {
    let error = MachineError::StackOverflow(0);
    assert_eq!(error.to_string(), "stack overflow at 0x0000");
}

#[test]
fn display_stack_underflow() {
    let error = MachineError::StackUnderflow(0);
    assert_eq!(error.to_string(), "stack underflow at 0x0000");
}

#[test]
fn display_step_limit() {
    let error = MachineError::StepLimit(1000);
    assert_eq!(error.to_string(), "step limit of 1000 reached");
}

#[test]
fn display_program_too_large() {
    let error = LoadError::ProgramTooLarge(64_001);
    assert_eq!(
        error.to_string(),
        "program too large: 64001 bytes (maximum 64000)"
    );
}
