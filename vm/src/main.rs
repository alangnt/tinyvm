fn main() {
    let is_set = status::get(0b0100_0001, 2);
    println!("{}", is_set);
}
