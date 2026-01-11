use regex::Regex;

pub fn tokenize(text: &str) -> Vec<String> {
    let re = Regex::new(r"[a-zA-Z]+").unwrap();
    re.find_iter(&text.to_lowercase())
        .map(|m| stem(m.as_str()))
        .collect()
}

/* --- Simple Porter-like Stemmer --- */
fn stem(word: &str) -> String {
    for suffix in ["ing", "edly", "edly", "ed", "ly", "s"] {
        if word.ends_with(suffix) && word.len() > suffix.len() + 2 {
            return word.trim_end_matches(suffix).to_string();
        }
    }
    word.to_string()
}
