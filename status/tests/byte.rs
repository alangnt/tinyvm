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
    let bit_index_0 = status.is_set(0);
    assert!(bit_index_0);

    // Is bit at index 2 set
    let bit_index_2 = status.is_set(2);
    assert!(!bit_index_2);
}

#[test]
#[should_panic(expected = "index out of bounds")]
fn is_bit_set_index_out_of_bounds() {
    let status: Status = Status::new();

    // Is bit with an out of bounds index set
    status.is_set(8);
}

#[test]
fn set_bit() {
    let mut status: Status = Status::from_byte(0x41);

    // Set bit at index 1 to 1
    status.set(1);
    assert_eq!(status.get(), 0x43);

    // Set bit at index 2 to 1
    // while reusing the same byte
    status.set(2);
    assert_eq!(status.get(), 0x47);

    // Set same bit as step before
    // should be left unchanged
    status.set(2);
    assert_eq!(status.get(), 0x47);
}

#[test]
#[should_panic(expected = "index out of bounds")]
fn set_bit_index_out_of_bounds() {
    let mut status: Status = Status::new();

    // Set bit with an out of bounds index
    status.set(8);
}

#[test]
fn clear_bit() {
    let mut status: Status = Status::from_byte(0x41);

    // Clear bit at index 0
    status.clear(0);
    assert_eq!(status.get(), 0x40);

    // Clear bit at index 6
    // while reusing the same byte
    status.clear(6);
    assert_eq!(status.get(), 0x00);

    // Clear same bit as step before
    // should be left unchanged
    status.clear(6);
    assert_eq!(status.get(), 0x00);
}

#[test]
#[should_panic(expected = "index out of bounds")]
fn clear_bit_index_out_of_bounds() {
    let mut status: Status = Status::new();

    // Set bit with an out of bounds index
    status.clear(8);
}

#[test]
fn assign_bit() {
    let mut status: Status = Status::from_byte(0x41);

    // Assign no value at index 0
    status.assign(0, false);
    assert_eq!(status.get(), 0x40);

    // Assign value at index 1
    // while reusing the same byte
    status.assign(1, true);
    assert_eq!(status.get(), 0x42);

    // Assign no value at index 1
    // should get back to the byte from
    // two steps before
    status.assign(1, false);
    assert_eq!(status.get(), 0x40);
}

#[test]
#[should_panic(expected = "index out of bounds")]
fn assign_bit_index_out_of_bounds() {
    let mut status: Status = Status::new();

    // Toggle bit with an out of bounds index
    status.assign(8, true);
}
