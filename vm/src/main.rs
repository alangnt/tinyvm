fn main() {
    let bit = status::get(0b0100_0001, 2);
    println!("{}", bit);
}
