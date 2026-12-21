const DEFAULT_LIMIT: usize = 1_000_000;

#[derive(Debug, PartialEq)]
enum CliError {
    Usage(String),
}

#[derive(Debug, PartialEq)]
enum InputSource {
    File(String),
    Hex(String),
}

struct Config {
    input: InputSource,
    limit: usize,
    stats: bool,
}

fn main() {
    println!("Hello, world!");
}
