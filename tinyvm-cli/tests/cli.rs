use std::process::Command;

fn run_cli(args: &[&str]) -> Result<(Option<i32>, String, String), std::io::Error> {
    let bin_path = env!("CARGO_BIN_EXE_tinyvm-cli");

    let output = Command::new(bin_path).args(args).output()?;

    Ok((
        output.status.code(),
        String::from_utf8_lossy(&output.stdout).to_string(),
        String::from_utf8_lossy(&output.stderr).to_string(),
    ))
}

#[test]
fn test_cli_countdown_file() -> Result<(), std::io::Error> {
    let (output_code, stdout, stderr) = run_cli(&["../programs/countdown.bin", "--stats"])?;

    assert_eq!(output_code, Some(0));
    assert_eq!(stdout, "5 4 3 2 1\n");
    assert_eq!(stderr, "steps: 27, cycles: 52\n");

    Ok(())
}

#[test]
fn test_cli_multiply_file() -> Result<(), std::io::Error> {
    let (output_code, stdout, stderr) = run_cli(&["../programs/multiply.bin", "--stats"])?;

    assert_eq!(output_code, Some(0));
    assert_eq!(stdout, "10\n");
    assert_eq!(stderr, "steps: 42, cycles: 82\n");

    Ok(())
}

#[test]
fn test_cli_hex() -> Result<(), std::io::Error> {
    let (output_code, stdout, stderr) = run_cli(&["--hex", "01 2A 0C 00"])?;

    assert_eq!(output_code, Some(0));
    assert_eq!(stdout, "42\n");
    assert!(stderr.is_empty());

    Ok(())
}

#[test]
fn test_cli_invalid_hex() -> Result<(), std::io::Error> {
    let (output_code, stdout, stderr) = run_cli(&["--hex", "zz"])?;

    assert_eq!(output_code, Some(2));
    assert!(stdout.is_empty());
    assert_eq!(stderr, "error: invalid hex byte: zz\n");

    Ok(())
}

#[test]
fn test_cli_no_arguments() -> Result<(), std::io::Error> {
    let (output_code, stdout, stderr) = run_cli(&[])?;

    assert_eq!(output_code, Some(2));
    assert!(stdout.is_empty());
    assert_eq!(stderr, "error: missing source\n");

    Ok(())
}

#[test]
fn test_cli_missing_file() -> Result<(), std::io::Error> {
    let (output_code, stdout, stderr) = run_cli(&["file-not-existing.bin"])?;

    assert_eq!(output_code, Some(1));
    assert!(stdout.is_empty());
    assert_eq!(stderr, "error: file can't be read: file-not-existing.bin\n");

    Ok(())
}

#[test]
fn test_cli_pop_empty_stack() -> Result<(), std::io::Error> {
    let (output_code, stdout, stderr) = run_cli(&["--hex", "02"])?;

    assert_eq!(output_code, Some(3));
    assert!(stdout.is_empty());
    assert_eq!(
        stderr,
        "error: program stopped: stack underflow at 0x0600\n"
    );

    Ok(())
}

#[test]
fn test_cli_step_limit() -> Result<(), std::io::Error> {
    let (output_code, stdout, stderr) = run_cli(&["--hex", "09 00 06", "--limit", "50"])?;

    assert_eq!(output_code, Some(3));
    assert!(stdout.is_empty());
    assert_eq!(stderr, "error: program stopped: step limit of 50 reached\n");

    Ok(())
}
