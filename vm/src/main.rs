fn main() {
    let status: status::Status = status::Status::new(0x41);

    let is_set = status.get(2);
    println!("{}", is_set);

    // Set bit at index 1 to 1
    let bits_set_count = status.count();
    println!("{}", bits_set_count);
}
