fn main() {
    let mut status: status::Status = status::Status::new();
    status.byte = 0xFF;

    let is_set = status.is_set(2);
    println!("{}", is_set);

    let bits_set_count = status.count();
    println!("{}", bits_set_count);
}
