fn main() {
    let status: status::Status = status::Status::from_byte(0xFF);

    println!("{}", status.is_set(2));

    println!("Display: {}", status);
}
