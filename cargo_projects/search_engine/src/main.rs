mod index;
mod text;
mod build;
mod rank;
mod spell;
mod auto;

use index::InvertedIndex;
use text::tokenize;
use build::add_document;

fn main() {
    let mut idx = InvertedIndex::default();

    let docs = vec![
        "Rust is a fast systems programming language",
        "Search engines use inverted indexes",
        "Rust makes memory safety easy",
        "Full text search with ranking algorithms",
    ];

    for (i, doc) in docs.iter().enumerate() {
        add_document(&mut idx, i, doc);
    }

    let query = "rats search";
    let mut terms = tokenize(query);

    // Spelling correction
    for t in &mut terms {
        if !idx.vocab.contains(t) {
            if let Some(s) = spell::suggest(t, &idx.vocab) {
                println!("Did you mean: {} → {}", t, s);
                *t = s;
            }
        }
    }

    // Ranking
    let scores = rank::bm25(&idx, &terms);
    let mut results: Vec<_> = scores.into_iter().collect();
    results.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap());

    println!("\n🔍 Search Results:");
    for (doc, score) in results {
        println!("Score {:.3}: {}", score, idx.documents[&doc]);
    }

    // Autocomplete
    println!("\n💡 Autocomplete for 'se': {:?}", auto::autocomplete("se", &idx.vocab));
}
