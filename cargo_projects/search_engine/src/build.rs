use crate::{index::InvertedIndex, text::tokenize};

pub fn add_document(idx: &mut InvertedIndex, doc_id: usize, text: &str) {
    let tokens = tokenize(text);

    idx.documents.insert(doc_id, text.to_string());
    idx.doc_len.insert(doc_id, tokens.len());

    for token in tokens {
        idx.vocab.insert(token.clone());
        let entry = idx.index.entry(token).or_default();
        *entry.entry(doc_id).or_insert(0) += 1;
    }
}
