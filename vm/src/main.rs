fn main() {
    let mut status: status::Status = status::Status::new();

    let is_set = status.is_set(2);
    println!("{}", is_set);

    status.clear(0);
    println!("{}", status.get());
    status.clear(6);
    println!("{}", status.get());
}
