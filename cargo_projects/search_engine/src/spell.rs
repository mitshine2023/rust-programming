pub fn levenshtein(a: &str, b: &str) -> usize {
    let mut dp = vec![vec![0; b.len() + 1]; a.len() + 1];

    for i in 0..=a.len() { dp[i][0] = i; }
    for j in 0..=b.len() { dp[0][j] = j; }

    for (i, ca) in a.chars().enumerate() {
        for (j, cb) in b.chars().enumerate() {
            dp[i+1][j+1] = if ca == cb {
                dp[i][j]
            } else {
                1 + dp[i][j].min(dp[i][j+1]).min(dp[i+1][j])
            };
        }
    }
    dp[a.len()][b.len()]
}

pub fn suggest(word: &str, vocab: &std::collections::HashSet<String>) -> Option<String> {
    vocab.iter()
        .min_by_key(|v| levenshtein(word, v))
        .filter(|v| levenshtein(word, v) <= 2)
        .cloned()
}
