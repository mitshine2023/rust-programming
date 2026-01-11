use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};

fn main() {
    let mut current_dir = std::env::current_dir().unwrap();

    loop {
        println!("\n==============================");
        println!(" FILE EXPLORER");
        println!(" Current Directory: {}", current_dir.display());
        println!("==============================");
        println!("1. List files");
        println!("2. Change directory");
        println!("3. Copy file");
        println!("4. Move file");
        println!("5. Delete file");
        println!("6. Search files");
        println!("7. Exit");

        print!("Choose an option: ");
        io::stdout().flush().unwrap();

        match read_input().as_str() {
            "1" => list_files(&current_dir),
            "2" => change_directory(&mut current_dir),
            "3" => copy_file(),
            "4" => move_file(),
            "5" => delete_file(),
            "6" => search_files(&current_dir),
            "7" => {
                println!("Goodbye!");
                break;
            }
            _ => println!("❌ Invalid option."),
        }
    }
}

/* ---------------- DIRECTORY OPERATIONS ---------------- */

fn list_files(dir: &Path) {
    match fs::read_dir(dir) {
        Ok(entries) => {
            for entry in entries.flatten() {
                let path = entry.path();
                if path.is_dir() {
                    println!("[DIR ] {}", path.file_name().unwrap().to_string_lossy());
                } else {
                    println!("[FILE] {}", path.file_name().unwrap().to_string_lossy());
                }
            }
        }
        Err(e) => println!("Error reading directory: {}", e),
    }
}

fn change_directory(current_dir: &mut PathBuf) {
    print!("Enter directory path: ");
    io::stdout().flush().unwrap();

    let input = read_input();
    let new_path = PathBuf::from(input);

    if new_path.is_dir() {
        *current_dir = new_path;
    } else {
        println!("❌ Directory does not exist.");
    }
}

/* ---------------- FILE OPERATIONS ---------------- */

fn copy_file() {
    let src = read_path("Enter source file: ");
    let dest = read_path("Enter destination path: ");

    match fs::copy(&src, &dest) {
        Ok(_) => println!("✅ File copied successfully."),
        Err(e) => println!("❌ Copy failed: {}", e),
    }
}

fn move_file() {
    let src = read_path("Enter source file: ");
    let dest = read_path("Enter destination path: ");

    match fs::rename(&src, &dest) {
        Ok(_) => println!("✅ File moved successfully."),
        Err(e) => println!("❌ Move failed: {}", e),
    }
}

fn delete_file() {
    let path = read_path("Enter file to delete: ");

    match fs::remove_file(&path) {
        Ok(_) => println!("✅ File deleted."),
        Err(e) => println!("❌ Delete failed: {}", e),
    }
}

/* ---------------- SEARCH ---------------- */

fn search_files(dir: &Path) {
    print!("Enter keyword to search: ");
    io::stdout().flush().unwrap();

    let keyword = read_input().to_lowercase();
    println!("\nSearch results:");

    search_recursive(dir, &keyword);
}

fn search_recursive(dir: &Path, keyword: &str) {
    if let Ok(entries) = fs::read_dir(dir) {
        for entry in entries.flatten() {
            let path = entry.path();
            let name = path.file_name().unwrap().to_string_lossy().to_lowercase();

            if name.contains(keyword) {
                println!("{}", path.display());
            }

            if path.is_dir() {
                search_recursive(&path, keyword);
            }
        }
    }
}

/* ---------------- INPUT HELPERS ---------------- */

fn read_input() -> String {
    let mut input = String::new();
    io::stdin().read_line(&mut input).unwrap();
    input.trim().to_string()
}

fn read_path(prompt: &str) -> PathBuf {
    print!("{}", prompt);
    io::stdout().flush().unwrap();
    PathBuf::from(read_input())
}
