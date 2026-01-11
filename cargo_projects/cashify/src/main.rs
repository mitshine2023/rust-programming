use reqwest::blocking::get;
use serde::Deserialize;
use std::collections::HashMap;
use std::io::{self, Write};

#[derive(Debug, Deserialize)]
struct ExchangeRates {
    base_code: String,
    rates: HashMap<String, f64>,
}

fn main() {
    println!("=== Currency Converter ===");

    let base_currency = read_input("Enter base currency (e.g. USD): ");
    let target_currency = read_input("Enter target currency (e.g. INR): ");
    let amount: f64 = read_input("Enter amount: ")
        .parse()
        .expect("Invalid number");

    match fetch_rates(&base_currency) {
        Ok(data) => {
            if let Some(rate) = data.rates.get(&target_currency) {
                let converted = amount * rate;
                println!(
                    "\n{} {} = {:.2} {}",
                    amount,
                    base_currency,
                    converted,
                    target_currency
                );
            } else {
                println!("Target currency not supported.");
            }
        }
        Err(e) => println!("Error fetching exchange rates: {}", e),
    }
}

/* ---------------- API HANDLING ---------------- */

fn fetch_rates(base: &str) -> Result<ExchangeRates, reqwest::Error> {
    let url = format!("https://open.er-api.com/v6/latest/{}", base);
    let response = get(&url)?.json::<ExchangeRates>()?;
    Ok(response)
}

/* ---------------- USER INPUT ---------------- */

fn read_input(prompt: &str) -> String {
    print!("{}", prompt);
    io::stdout().flush().unwrap();

    let mut input = String::new();
    io::stdin().read_line(&mut input).unwrap();
    input.trim().to_uppercase()
}
