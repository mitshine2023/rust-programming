use std::fs::File;
use std::io::{self, BufRead};
use std::path::Path;

fn main() {
    let path = "input.txt";

    if let Err(e) = read_lines_and_print(path) {
        eprintln!("Error reading file: {}", e);
    }
}

/* ---------------- FILE READING ---------------- */

fn read_lines_and_print<P: AsRef<Path>>(filename: P) -> io::Result<()> {
    let file = File::open(filename)?;
    let reader = io::BufReader::new(file);

    for (line_no, line) in reader.lines().enumerate() {
        let line = line?;
        println!("{}: {}", line_no + 1, line);
    }

    Ok(())
}
