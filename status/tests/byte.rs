use status::Flag;
use status::Status;

#[test]
fn build_empty_constructor_with_byte_0() {
    let status: Status = Status::new();

    assert_eq!(status.get(), 0x00);
}

#[test]
fn build_from_byte() {
    let status: Status = Status::from_byte(0xFF);

    assert_eq!(status.get(), 0xFF);
}

#[test]
fn is_bit_set() {
    let status: Status = Status::from_byte(0x41);

    // Is bit at index 0 set
    let bit_index_0 = status.is_set(Flag::Carry);
    assert!(bit_index_0);

    // Is bit at index 2 set
    let bit_index_2 = status.is_set(Flag::InterruptDisable);
    assert!(!bit_index_2);
}

#[test]
fn set_bit() {
    let mut status: Status = Status::from_byte(0x41);

    // Set bit at index 1 to 1
    status.set(Flag::Zero);
    assert_eq!(status.get(), 0x43);

    // Set bit at index 2 to 1
    // while reusing the same byte
    status.set(Flag::InterruptDisable);
    assert_eq!(status.get(), 0x47);

    // Set same bit as step before
    // should be left unchanged
    status.set(Flag::InterruptDisable);
    assert_eq!(status.get(), 0x47);
}

#[test]
fn clear_bit() {
    let mut status: Status = Status::from_byte(0x41);

    // Clear bit at index 0
    status.clear(Flag::Carry);
    assert_eq!(status.get(), 0x40);

    // Clear bit at index 6
    // while reusing the same byte
    status.clear(Flag::Overflow);
    assert_eq!(status.get(), 0x00);

    // Clear same bit as step before
    // should be left unchanged
    status.clear(Flag::Overflow);
    assert_eq!(status.get(), 0x00);
}

#[test]
fn assign_bit() {
    let mut status: Status = Status::from_byte(0x41);

    // Assign no value at index 0
    status.assign(Flag::Carry, false);
    assert_eq!(status.get(), 0x40);

    // Assign value at index 1
    // while reusing the same byte
    status.assign(Flag::Zero, true);
    assert_eq!(status.get(), 0x42);

    // Assign no value at index 1
    // should get back to the byte from
    // two steps before
    status.assign(Flag::Zero, false);
    assert_eq!(status.get(), 0x40);
}

#[test]
fn update_zn_byte() {
    let mut status: Status = Status::from_byte(0x41);
    // Update zn with a result byte of 0x00
    status.update_zn(0x00);
    assert_eq!(status.get(), 0x43);

    // Update zn with a result byte of 0x80
    status.update_zn(0x80);
    assert_eq!(status.get(), 0xC1);

    // Update zn with a result byte of 0x01
    // All bytes between 0x01 and 0x7F should clear both Z and N
    status.update_zn(0x01);
    assert_eq!(status.get(), 0x41);
}

#[test]
fn display_byte_with_flags() {
    let first_status: Status = Status::from_byte(0x41);
    let second_status: Status = Status::from_byte(0x83);
    let third_status: Status = Status::from_byte(0x00);
    let fourth_status: Status = Status::from_byte(0xFF);

    assert_eq!(format!("{}", first_status), "nV-bdizC");
    assert_eq!(format!("{}", second_status), "Nv-bdiZC");
    assert_eq!(format!("{}", third_status), "nv-bdizc");
    assert_eq!(format!("{}", fourth_status), "NV-BDIZC");
}

#[test]
fn set_each_flag() {
    let expected_values: [(Flag, u8); 8] = [
        (Flag::Negative, 0x80),
        (Flag::Overflow, 0x40),
        (Flag::Unused, 0x20),
        (Flag::Break, 0x10),
        (Flag::Decimal, 0x08),
        (Flag::InterruptDisable, 0x04),
        (Flag::Zero, 0x02),
        (Flag::Carry, 0x01),
    ];

    for (flag, expected_value) in expected_values {
        let mut status: Status = Status::from_byte(0x00);

        status.set(flag);
        assert_eq!(status.get(), expected_value);
    }
}
