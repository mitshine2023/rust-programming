use std::fs::File;
use std::io::{self, BufRead};
use std::process::Command;
use std::path::Path;

fn main() {
    let filename = "commands.txt";

    if let Err(e) = execute_commands(filename) {
        eprintln!("Error: {}", e);
    }
}

/* ---------------- EXECUTE SYSTEM TASKS ---------------- */

fn execute_commands<P: AsRef<Path>>(filename: P) -> io::Result<()> {
    let file = File::open(filename)?;
    let reader = io::BufReader::new(file);

    for (line_no, line) in reader.lines().enumerate() {
        let command = line?;
        let excommand = String::from("echo ");
	//let excommand = String::from("echo1 ");

        // The &world is automatically coerced to an &str
        let command = excommand + &command;

        if command.trim().is_empty() {
            continue;
        }

        println!("Executing line {}: {}", line_no + 1, command);

        let status = run_command(&command);

        match status {
            Ok(true) => println!("✔ Success\n"),
            Ok(false) => println!("✖ Command failed\n"),
            Err(e) => println!("⚠ Error: {}\n", e),
        }
    }

    Ok(())
}

/* ---------------- OS-SPECIFIC EXECUTION ---------------- */

fn run_command(command: &str) -> io::Result<bool> {
    #[cfg(target_os = "windows")]
    let status = Command::new("cmd")
        .args(["/C", command])
        .status()?;

    #[cfg(not(target_os = "windows"))]
    let status = Command::new("sh")
        .args(["-c", command])
        .status()?;

    Ok(status.success())
}
