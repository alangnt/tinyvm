fn main() {
    let is_set = status::get(0b0100_0001, 2);
    println!("{}", is_set);

    let byte: u8 = 0xFF;

    // Set bit at index 1 to 1
    let binary_byte = status::count(byte);
    println!("{}", binary_byte);
}
