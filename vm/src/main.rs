fn main() {
    let is_set = status::get(0b0100_0001, 2);
    println!("{}", is_set);

    let bit: u8 = 0x41;

    // Set bit at index 1 to 1
    let binary_byte = status::format(bit);
    println!("{}", binary_byte);
}
