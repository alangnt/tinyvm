use tinyvm::{LoadError, Machine};

#[test]
fn build_machine() {
    let machine = Machine::new();

    assert_eq!(machine.read_byte(0x0000), 0);
    assert_eq!(machine.read_byte(0x0600), 0);
    assert_eq!(machine.read_byte(0xFFFF), 0);
}

#[test]
fn build_machine_default() {
    let machine = Machine::default();

    assert_eq!(machine.read_byte(0x0000), 0);
    assert_eq!(machine.read_byte(0x0600), 0);
    assert_eq!(machine.read_byte(0xFFFF), 0);
}

#[test]
fn write_byte() {
    let mut machine = Machine::new();

    machine.write_byte(0x02, 0x2000);
    machine.write_byte(0x12, 0xFFFF);

    assert_eq!(machine.read_byte(0x2000), 0x02);
    assert_eq!(machine.read_byte(0xFFFF), 0x12);
}

#[test]
fn set_pc() {
    let mut machine = Machine::new();

    machine.set_pc(0x2000);
    assert_eq!(machine.get_pc(), 0x2000);

    machine.set_pc(0xFFFF);
    assert_eq!(machine.get_pc(), 0xFFFF);
}

#[test]
fn load() {
    let mut machine = Machine::new();

    let load_result = machine.load(&[0xAA, 0xBB]);
    assert_eq!(load_result, Ok(()));

    assert_eq!(machine.read_byte(0x0600), 0xAA);
    assert_eq!(machine.read_byte(0x0601), 0xBB);
    assert_eq!(machine.get_pc(), 0x0600);
}

#[test]
fn load_program_limit() {
    let mut machine = Machine::new();

    let load_result = machine.load(&[0x01; 64_000]);
    assert_eq!(load_result, Ok(()));
}

#[test]
fn load_program_over_limit() {
    let mut machine = Machine::new();

    let instructions = vec![0x01; 64_001];

    let memory_before_load = machine.get_memory().clone();

    let load_result = machine.load(&instructions);
    assert_eq!(
        load_result,
        Err(LoadError::ProgramTooLarge(instructions.len()))
    );

    // Check that memory hasn't been touched
    assert_eq!(machine.get_memory().clone(), memory_before_load);
    assert_eq!(machine.get_pc(), 0);
}
