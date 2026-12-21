use std::{env, error::Error, fmt, process::ExitCode};
use tinyvm::{LoadError, Machine, MachineError};

const DEFAULT_LIMIT: usize = 1_000_000;

#[derive(Debug, PartialEq)]
enum CliError {
    FileUnreadable(String),  // file can't be read
    Load(LoadError),         // program too large
    Usage(String),           // bad argument or bad hex
    Execution(MachineError), // VM stopped with an error
}

impl fmt::Display for CliError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match &self {
            CliError::FileUnreadable(file) => {
                write!(f, "file can't be read: {}", file)
            }
            CliError::Load(load_error) => {
                write!(f, "{}", load_error)
            }
            CliError::Usage(arg) => {
                write!(f, "invalid argument or hex at: {}", arg)
            }
            CliError::Execution(machine_error) => {
                write!(f, "program stopped: {}", machine_error)
            }
        }
    }
}

impl Error for CliError {}

#[derive(Debug, PartialEq)]
enum InputSource {
    File(String),
    Hex(String),
}

#[derive(Debug, PartialEq)]
struct RunOutput {
    output: Vec<u8>,
    step_count: usize,
    cycle_count: u64,
}

impl RunOutput {
    pub fn new(output: Vec<u8>, step_count: usize, cycle_count: u64) -> Self {
        Self {
            output,
            step_count,
            cycle_count,
        }
    }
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

fn exit_code(cli_error: CliError) -> u8 {
    match cli_error {
        CliError::FileUnreadable(_) => 1,
        CliError::Load(_) => 1,
        CliError::Usage(_) => 2,
        CliError::Execution(_) => 3,
    }
}

fn parse_hex(hex: &str) -> Result<Vec<u8>, CliError> {
    let mut bytes: Vec<u8> = vec![];

    let pieces: Vec<&str> = hex.split_whitespace().collect();
    for byte in pieces {
        if byte.len() != 2 || !byte.chars().all(|c| c.is_ascii_hexdigit()) {
            let err_message = format!("invalid hex byte: {}", byte);
            return Err(CliError::Usage(err_message));
        }

        match u8::from_str_radix(byte, 16) {
            Err(_) => {
                let err_message = format!("invalid hex byte: {}", byte);
                return Err(CliError::Usage(err_message));
            }
            Ok(byte_value) => bytes.push(byte_value),
        }
    }

    Ok(bytes)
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
                match args.get(index + 1) {
                    None => {
                        return Err(CliError::Usage(String::from("missing value for --hex")));
                    }
                    Some(source) => {
                        if input.is_none() {
                            input = Some(InputSource::Hex(String::from(source)));
                        } else {
                            return Err(CliError::Usage(String::from(
                                "there can only be one input",
                            )));
                        }
                    }
                };
                index += 2;
            }
            "--limit" => {
                match args.get(index + 1) {
                    None => {
                        return Err(CliError::Usage(String::from("missing value for --limit")));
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
                    if input.is_none() {
                        input = Some(InputSource::File(String::from(value)));
                    } else {
                        return Err(CliError::Usage(String::from("there can only be one input")));
                    }
                }
                index += 1;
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

fn run_program(config: Config) -> Result<RunOutput, CliError> {
    let bytes = match config.input {
        InputSource::File(source) => {
            std::fs::read(&source).map_err(|_| CliError::FileUnreadable(source))?
        }
        InputSource::Hex(source) => parse_hex(&source)?,
    };

    let mut machine = Machine::new();

    machine.load(&bytes).map_err(CliError::Load)?;
    machine.run(config.limit).map_err(CliError::Execution)?;

    let output = machine.get_output().clone();
    let step_count = machine.get_step_count();
    let cycle_count = machine.get_cycle_count();

    Ok(RunOutput::new(output, step_count, cycle_count))
}

fn run(arguments: &[String]) -> Result<(), CliError> {
    let config: Config = parse_args(arguments)?;
    let stats: bool = config.stats;

    let run_result: RunOutput = run_program(config)?;

    let output: Vec<String> = run_result
        .output
        .iter()
        .map(|byte| byte.to_string())
        .collect();

    println!("Output: {}", output.join(" "));

    if stats {
        println!(
            "steps: {}, cycles: {}",
            run_result.step_count, run_result.cycle_count
        );
    }

    Ok(())
}

fn main() -> ExitCode {
    let arguments: Vec<String> = env::args().skip(1).collect();
    match run(&arguments) {
        Err(cli_error) => {
            eprintln!("error: {}", cli_error);
            return ExitCode::from(exit_code(cli_error));
        }
        Ok(()) => return ExitCode::SUCCESS,
    };
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn build_config_hex() {
        let config = parse_args(&[String::from("--hex"), String::from("01 00")]);

        assert_eq!(
            config,
            Ok(Config::new(
                InputSource::Hex(String::from("01 00")),
                DEFAULT_LIMIT,
                false
            ))
        );
    }

    #[test]
    fn build_config_limit() {
        let config = parse_args(&[
            String::from("--limit"),
            String::from("5"),
            String::from("file.bin"),
        ]);

        assert_eq!(
            config,
            Ok(Config::new(
                InputSource::File(String::from("file.bin")),
                5,
                false
            ))
        );
    }

    #[test]
    fn build_config_negative_limit_of_zero() {
        let config = parse_args(&[
            String::from("file.bin"),
            String::from("--limit"),
            String::from("0"),
        ]);

        assert_eq!(
            config,
            Ok(Config::new(
                InputSource::File(String::from("file.bin")),
                0,
                false
            ))
        );
    }

    #[test]
    fn build_config_stats() {
        let config = parse_args(&[String::from("--stats"), String::from("file.bin")]);

        assert_eq!(
            config,
            Ok(Config::new(
                InputSource::File(String::from("file.bin")),
                DEFAULT_LIMIT,
                true
            ))
        );
    }

    #[test]
    fn build_config_no_arguments() {
        let config = parse_args(&[]);

        assert_eq!(config, Err(CliError::Usage(String::from("missing source"))));
    }

    #[test]
    fn build_config_no_hex_value() {
        let config = parse_args(&[String::from("--hex")]);

        assert_eq!(
            config,
            Err(CliError::Usage(String::from("missing value for --hex")))
        );
    }

    #[test]
    fn build_config_no_limit_value() {
        let config = parse_args(&[String::from("file.bin"), String::from("--limit")]);

        assert_eq!(
            config,
            Err(CliError::Usage(String::from("missing value for --limit")))
        );
    }

    #[test]
    fn build_config_two_files_of_same_type() {
        let config = parse_args(&[String::from("a.bin"), String::from("b.bin")]);

        assert_eq!(
            config,
            Err(CliError::Usage(String::from("there can only be one input")))
        );
    }

    #[test]
    fn build_config_two_types_of_files() {
        let config = parse_args(&[
            String::from("file.bin"),
            String::from("--hex"),
            String::from("01 00"),
        ]);

        assert_eq!(
            config,
            Err(CliError::Usage(String::from("there can only be one input")))
        );
    }

    #[test]
    fn build_config_unknown_option() {
        let config = parse_args(&[String::from("--foo"), String::from("file.bin")]);

        assert_eq!(
            config,
            Err(CliError::Usage(String::from("unknown option: --foo")))
        );
    }

    #[test]
    fn build_config_limit_must_be_number() {
        let config = parse_args(&[
            String::from("file.bin"),
            String::from("--limit"),
            String::from("abc"),
        ]);

        assert_eq!(
            config,
            Err(CliError::Usage(String::from(
                "limit must be a positive number"
            )))
        );
    }

    #[test]
    fn build_config_negative_limit() {
        let config = parse_args(&[
            String::from("file.bin"),
            String::from("--limit"),
            String::from("-5"),
        ]);

        assert_eq!(
            config,
            Err(CliError::Usage(String::from(
                "limit must be a positive number"
            )))
        );
    }

    #[test]
    fn parse_hex_into_bytes() {
        let bytes = parse_hex("01 2A 0C 00");

        assert_eq!(bytes, Ok(vec![0x01, 0x2A, 0x0C, 0x00]));
    }

    #[test]
    fn parse_hex_empty_string() {
        let bytes = parse_hex("");

        assert_eq!(bytes, Ok(vec![]));
    }

    #[test]
    fn parse_hex_not_byte() {
        let bytes = parse_hex("zz");

        assert_eq!(
            bytes,
            Err(CliError::Usage(String::from("invalid hex byte: zz")))
        );
    }

    #[test]
    fn parse_hex_one_digit() {
        let bytes = parse_hex("1");

        assert_eq!(
            bytes,
            Err(CliError::Usage(String::from("invalid hex byte: 1")))
        );
    }

    #[test]
    fn parse_hex_too_many_digits() {
        let bytes = parse_hex("012A");

        assert_eq!(
            bytes,
            Err(CliError::Usage(String::from("invalid hex byte: 012A")))
        );
    }

    #[test]
    fn parse_hex_too_invalid_digit() {
        let bytes = parse_hex("+1");

        assert_eq!(
            bytes,
            Err(CliError::Usage(String::from("invalid hex byte: +1")))
        );
    }

    #[test]
    fn display_file_unreadable() {
        let error = CliError::FileUnreadable(String::from("file.bin"));
        assert_eq!(error.to_string(), "file can't be read: file.bin");
    }

    #[test]
    fn display_load() {
        let error = CliError::Load(LoadError::ProgramTooLarge(125_000));
        assert_eq!(
            error.to_string(),
            "program too large: 125000 bytes (maximum 64000)"
        );
    }

    #[test]
    fn display_usage() {
        let error = CliError::Usage(String::from("zz"));
        assert_eq!(error.to_string(), "invalid argument or hex at: zz");
    }

    #[test]
    fn display_file_execution() {
        let error = CliError::Execution(MachineError::StepLimit(1000));
        assert_eq!(
            error.to_string(),
            "program stopped: step limit of 1000 reached"
        );
    }

    #[test]
    fn exit_code_file_unreadable() {
        let exit_code_value = exit_code(CliError::FileUnreadable(String::from("file.bin")));
        assert_eq!(exit_code_value, 1);
    }

    #[test]
    fn exit_code_load() {
        let exit_code_value = exit_code(CliError::Load(LoadError::ProgramTooLarge(125_000)));
        assert_eq!(exit_code_value, 1);
    }

    #[test]
    fn exit_code_usage() {
        let exit_code_value = exit_code(CliError::Usage(String::from("zz")));
        assert_eq!(exit_code_value, 2);
    }

    #[test]
    fn exit_code_execution() {
        let exit_code_value = exit_code(CliError::Execution(MachineError::StepLimit(1000)));
        assert_eq!(exit_code_value, 3);
    }

    #[test]
    fn run_program_hex() -> Result<(), CliError> {
        let config = parse_args(&[String::from("--hex"), String::from("01 2A 0C 00")])?;

        let run_output = run_program(config)?;

        assert_eq!(run_output.output, [42]);

        Ok(())
    }

    #[test]
    fn run_program_hex_stack_underflow() -> Result<(), CliError> {
        let config = parse_args(&[String::from("--hex"), String::from("02")])?;

        let run_output = run_program(config);

        assert_eq!(
            run_output,
            Err(CliError::Execution(MachineError::StackUnderflow(0x0600)))
        );

        Ok(())
    }

    #[test]
    fn run_program_hex_step_limit() -> Result<(), CliError> {
        let mut config = parse_args(&[String::from("--hex"), String::from("09 00 06")])?;
        config.limit = 50;

        let run_output = run_program(config);

        assert_eq!(
            run_output,
            Err(CliError::Execution(MachineError::StepLimit(50)))
        );

        Ok(())
    }

    #[test]
    fn run_program_hex_invalid() -> Result<(), CliError> {
        let config = parse_args(&[String::from("--hex"), String::from("zz")])?;

        let run_output = run_program(config);

        assert_eq!(
            run_output,
            Err(CliError::Usage(String::from("invalid hex byte: zz")))
        );

        Ok(())
    }

    #[test]
    fn run_program_file_path_not_existing() -> Result<(), CliError> {
        let config = parse_args(&[String::from("does-not-exist.bin")])?;

        let run_output = run_program(config);

        assert_eq!(
            run_output,
            Err(CliError::FileUnreadable(String::from("does-not-exist.bin")))
        );

        Ok(())
    }
}
