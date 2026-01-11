pub fn autocomplete(prefix: &str, vocab: &std::collections::HashSet<String>) -> Vec<String> {
    let mut results: Vec<_> = vocab.iter()
        .filter(|w| w.starts_with(prefix))
        .cloned()
        .collect();

    results.sort();
    results.truncate(5);
    results
}
