use std::collections::HashMap;
use std::fs;

/* ---------------- MAIN ---------------- */

fn main() {
    let words = load_words("words.txt");
    let mut candidates = words.clone();

    println!("🟩 Wordle Solver (Rust)");
    println!("Feedback format: g = green, y = yellow, b = black");
    println!("Example: gybby\n");

    let mut turn = 1;

    loop {
        let guess = best_guess(&candidates, &words);
        println!("Turn {} → Suggested guess: {}", turn, guess);

        println!("Enter feedback: ");
        let mut feedback = String::new();
        std::io::stdin().read_line(&mut feedback).unwrap();
        let feedback = feedback.trim();

        if feedback == "ggggg" {
            println!("🎉 Word solved!");
            break;
        }

        candidates = filter_words(&candidates, &guess, feedback);

        if candidates.is_empty() {
            println!("❌ No possible words left.");
            break;
        }

        turn += 1;
    }
}

/* ---------------- WORD LOADING ---------------- */

fn load_words(file: &str) -> Vec<String> {
    fs::read_to_string(file)
        .unwrap()
        .lines()
        .filter(|w| w.len() == 5)
        .map(|w| w.to_string())
        .collect()
}

/* ---------------- FEEDBACK SIMULATION ---------------- */

fn feedback(guess: &str, answer: &str) -> String {
    let mut result = vec!['b'; 5];
    let mut used = vec![false; 5];

    for i in 0..5 {
        if guess.chars().nth(i) == answer.chars().nth(i) {
            result[i] = 'g';
            used[i] = true;
        }
    }

    for i in 0..5 {
        if result[i] == 'g' {
            continue;
        }
        for j in 0..5 {
            if !used[j] && guess.chars().nth(i) == answer.chars().nth(j) {
                result[i] = 'y';
                used[j] = true;
                break;
            }
        }
    }

    result.iter().collect()
}

/* ---------------- FILTER WORDS ---------------- */

fn filter_words(words: &[String], guess: &str, fb: &str) -> Vec<String> {
    words
        .iter()
        .filter(|w| feedback(guess, w) == fb)
        .cloned()
        .collect()
}

/* ---------------- ENTROPY ---------------- */

fn entropy(guess: &str, words: &[String]) -> f64 {
    let mut counts = HashMap::new();

    for w in words {
        let fb = feedback(guess, w);
        *counts.entry(fb).or_insert(0usize) += 1;
    }

    let total = words.len() as f64;

    counts
        .values()
        .map(|&c| {
            let p = c as f64 / total;
            -p * p.log2()
        })
        .sum()
}

/* ---------------- BEST GUESS ---------------- */

fn best_guess(candidates: &[String], all_words: &[String]) -> String {
    all_words
        .iter()
        .max_by(|a, b| {
            entropy(a, candidates)
                .partial_cmp(&entropy(b, candidates))
                .unwrap()
        })
        .unwrap()
        .clone()
}
