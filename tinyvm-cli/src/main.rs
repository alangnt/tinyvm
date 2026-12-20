const DEFAULT_LIMIT: usize = 1_000_000;

enum CliError {
    Usage(String),
}

enum InputSource {
    File,
    Hex,
}

struct Config {
    input: InputSource,
    limit: usize,
    stats: bool,
}

fn main() {
    println!("Hello, world!");
}
