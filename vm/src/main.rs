fn main() {
    let is_set = status::get(0b0100_0001, 2);
    println!("{}", is_set);

    let mut bit: u8 = 0b0100_0001;

    // Set bit at index 1 to 1
    status::toggle(&mut bit, 1);
    println!("{:b}", bit);
}
