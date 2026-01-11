use std::io::{self, Write};

fn main() {
    loop {
        println!("\n============================");
        println!("      SIMPLE CALCULATOR     ");
        println!("============================");
        println!("1. Addition (+)");
        println!("2. Subtraction (-)");
        println!("3. Multiplication (*)");
        println!("4. Division (/)");
        println!("5. Exit");

        print!("Choose an operation: ");
        io::stdout().flush().unwrap();

        let choice = read_input();

        match choice.as_str() {
            "1" | "+" => calculate('+'),
            "2" | "-" => calculate('-'),
            "3" | "*" => calculate('*'),
            "4" | "/" => calculate('/'),
            "5" => {
                println!("Goodbye!");
                break;
            }
            _ => println!("❌ Invalid choice. Please try again."),
        }
    }
}

/* ---------------- CALCULATION LOGIC ---------------- */

fn calculate(operator: char) {
    let num1 = match read_number("Enter first number: ") {
        Ok(n) => n,
        Err(e) => {
            println!("❌ {}", e);
            return;
        }
    };

    let num2 = match read_number("Enter second number: ") {
        Ok(n) => n,
        Err(e) => {
            println!("❌ {}", e);
            return;
        }
    };

    let result = match operator {
        '+' => num1 + num2,
        '-' => num1 - num2,
        '*' => num1 * num2,
        '/' => {
            if num2 == 0.0 {
                println!("❌ Error: Division by zero is not allowed.");
                return;
            }
            num1 / num2
        }
        _ => unreachable!(),
    };

    println!(
        "\n✅ Result: {} {} {} = {}",
        num1, operator, num2, result
    );
}

/* ---------------- INPUT HANDLING ---------------- */

fn read_number(prompt: &str) -> Result<f64, String> {
    print!("{}", prompt);
    io::stdout().flush().unwrap();

    let input = read_input();
    input
        .parse::<f64>()
        .map_err(|_| "Invalid number entered.".to_string())
}

fn read_input() -> String {
    let mut input = String::new();
    io::stdin().read_line(&mut input).unwrap();
    input.trim().to_string()
}
