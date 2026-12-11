fn main() {
    let status: status::Status = status::Status::new();

    let is_set = status.is_set(2);
    println!("{}", is_set);
}
