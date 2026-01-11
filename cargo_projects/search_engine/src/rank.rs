use crate::index::InvertedIndex;
use std::collections::HashMap;

const K1: f64 = 1.5;
const B: f64 = 0.75;

pub fn bm25(idx: &InvertedIndex, query: &[String]) -> HashMap<usize, f64> {
    let mut scores = HashMap::new();
    let n_docs = idx.documents.len() as f64;
    let avg_len = idx.doc_len.values().sum::<usize>() as f64 / n_docs;

    for term in query {
        if let Some(postings) = idx.index.get(term) {
            let df = postings.len() as f64;
            let idf = ((n_docs - df + 0.5) / (df + 0.5) + 1.0).ln();

            for (&doc, &tf) in postings {
                let dl = idx.doc_len[&doc] as f64;
                let score = idf
                    * (tf as f64 * (K1 + 1.0))
                    / (tf as f64 + K1 * (1.0 - B + B * dl / avg_len));

                *scores.entry(doc).or_insert(0.0) += score;
            }
        }
    }
    scores
}
