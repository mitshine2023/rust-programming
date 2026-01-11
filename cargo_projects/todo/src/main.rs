use serde::{Deserialize, Serialize};
use std::fs;
use std::io::{self, Write};

const FILE_NAME: &str = "todos.json";

#[derive(Serialize, Deserialize, Debug)]
struct Todo {
    id: u32,
    title: String,
    done: bool,
}

fn main() {
    let mut todos = load_todos();

    loop {
        println!("\n--- TO-DO LIST ---");
        println!("1. View Todos");
        println!("2. Add Todo");
        println!("3. Edit Todo");
        println!("4. Delete Todo");
        println!("5. Mark Todo as Done");
        println!("6. Save & Exit");

        print!("Choose an option: ");
        io::stdout().flush().unwrap();

        let mut choice = String::new();
        io::stdin().read_line(&mut choice).unwrap();

        match choice.trim() {
            "1" => view_todos(&todos),
            "2" => add_todo(&mut todos),
            "3" => edit_todo(&mut todos),
            "4" => delete_todo(&mut todos),
            "5" => mark_done(&mut todos),
            "6" => {
                save_todos(&todos);
                println!("Todos saved. Goodbye!");
                break;
            }
            _ => println!("Invalid option!"),
        }
    }
}

/* ------------------ CRUD FUNCTIONS ------------------ */

fn view_todos(todos: &Vec<Todo>) {
    if todos.is_empty() {
        println!("No todos found.");
        return;
    }

    for todo in todos {
        let status = if todo.done { "✔" } else { "✗" };
        println!("{} | [{}] {}", todo.id, status, todo.title);
    }
}

fn add_todo(todos: &mut Vec<Todo>) {
    print!("Enter todo title: ");
    io::stdout().flush().unwrap();

    let mut title = String::new();
    io::stdin().read_line(&mut title).unwrap();

    let id = todos.last().map_or(1, |t| t.id + 1);

    todos.push(Todo {
        id,
        title: title.trim().to_string(),
        done: false,
    });

    println!("Todo added!");
}

fn edit_todo(todos: &mut Vec<Todo>) {
    let id = read_id();
    if let Some(todo) = todos.iter_mut().find(|t| t.id == id) {
        print!("Enter new title: ");
        io::stdout().flush().unwrap();

        let mut new_title = String::new();
        io::stdin().read_line(&mut new_title).unwrap();
        todo.title = new_title.trim().to_string();
        println!("Todo updated!");
    } else {
        println!("Todo not found.");
    }
}

fn delete_todo(todos: &mut Vec<Todo>) {
    let id = read_id();
    let len_before = todos.len();
    todos.retain(|t| t.id != id);

    if todos.len() < len_before {
        println!("Todo deleted!");
    } else {
        println!("Todo not found.");
    }
}

fn mark_done(todos: &mut Vec<Todo>) {
    let id = read_id();
    if let Some(todo) = todos.iter_mut().find(|t| t.id == id) {
        todo.done = true;
        println!("Todo marked as done!");
    } else {
        println!("Todo not found.");
    }
}

/* ------------------ FILE HANDLING ------------------ */

fn save_todos(todos: &Vec<Todo>) {
    let data = serde_json::to_string_pretty(todos).unwrap();
    fs::write(FILE_NAME, data).unwrap();
}

fn load_todos() -> Vec<Todo> {
    if let Ok(data) = fs::read_to_string(FILE_NAME) {
        serde_json::from_str(&data).unwrap_or_default()
    } else {
        Vec::new()
    }
}

/* ------------------ HELPER ------------------ */

fn read_id() -> u32 {
    print!("Enter todo ID: ");
    io::stdout().flush().unwrap();

    let mut input = String::new();
    io::stdin().read_line(&mut input).unwrap();
    input.trim().parse().unwrap_or(0)
}
