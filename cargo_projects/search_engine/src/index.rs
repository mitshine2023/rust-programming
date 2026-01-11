use std::collections::{HashMap, HashSet};

pub type DocId = usize;

#[derive(Default)]
pub struct InvertedIndex {
    pub index: HashMap<String, HashMap<DocId, usize>>,
    pub doc_len: HashMap<DocId, usize>,
    pub documents: HashMap<DocId, String>,
    pub vocab: HashSet<String>,
}
