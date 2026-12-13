use tinyvm::MachineError;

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
