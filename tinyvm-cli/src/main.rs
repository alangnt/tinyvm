use crate::InputSource::Hex;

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

#[derive(Debug, PartialEq)]
struct Config {
    input: InputSource,
    limit: usize,
    stats: bool,
}

impl Config {
    pub fn new(input: InputSource, limit: usize, stats: bool) -> Self {
        Self {
            input,
            limit,
            stats,
        }
    }
}

fn parse_args(args: &[String]) -> Result<Config, CliError> {
    let mut input: Option<InputSource> = None;
    let mut limit: usize = DEFAULT_LIMIT;
    let mut stats: bool = false;

    let mut index: usize = 0;
    while index < args.len() {
        let arg = args[index].clone();

        match arg.as_str() {
            "--hex" => {
                input = match args.get(index + 1).clone() {
                    None => None,
                    Some(source) => Some(InputSource::Hex(String::from(source))),
                };
                index += 2;
            }
            "--limit" => {
                match args.get(index + 1).clone() {
                    None => {
                        return Err(CliError::Usage(String::from(
                            "limit must be followed by a value",
                        )));
                    }
                    Some(source) => match source.parse::<usize>() {
                        Ok(value) => limit = value,
                        Err(_) => {
                            return Err(CliError::Usage(String::from(
                                "limit must be a positive number",
                            )));
                        }
                    },
                }
                index += 2;
            }
            "--stats" => {
                stats = true;
                index += 1;
            }
            value => {
                if value.starts_with("--") {
                    let error_message = format!("unknown option: {}", value);
                    return Err(CliError::Usage(error_message));
                } else {
                    if input == None {
                        input = Some(InputSource::File(String::from(value)));
                    } else {
                        return Err(CliError::Usage(String::from("there can only be one input")));
                    }
                }
            }
        }
    }

    match input {
        None => Err(CliError::Usage(String::from("missing source"))),
        Some(input_value) => {
            let config = Config::new(input_value, limit, stats);
            Ok(config)
        }
    }
}

fn main() {
    println!("Hello, world!");
}
