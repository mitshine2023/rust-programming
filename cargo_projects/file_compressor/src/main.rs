use flate2::{Compression, write::GzEncoder, read::GzDecoder};
use std::fs::{File, metadata};
use std::io::{self, Read, Write};
use std::time::Instant;
use std::env;

/* ---------------- MAIN ---------------- */

fn main() {
    let args: Vec<String> = env::args().collect();

    if args.len() < 3 {
        print_usage();
        return;
    }

    match args[1].as_str() {
        "compress" => compress_file(&args[2]),
        "extract" => extract_file(&args[2]),
        "benchmark" => benchmark(&args[2]),
        _ => print_usage(),
    }
}

/* ---------------- COMPRESS ---------------- */

fn compress_file(input: &str) {
    let output = format!("{}.gz", input);

    let mut input_file = File::open(input).expect("Failed to open input file");
    let output_file = File::create(&output).expect("Failed to create output file");

    let mut encoder = GzEncoder::new(output_file, Compression::default());

    io::copy(&mut input_file, &mut encoder).expect("Compression failed");
    encoder.finish().unwrap();

    println!("✅ Compressed: {} → {}", input, output);
}

/* ---------------- EXTRACT ---------------- */

fn extract_file(input: &str) {
    let output = input.trim_end_matches(".gz");

    let input_file = File::open(input).expect("Failed to open compressed file");
    let mut decoder = GzDecoder::new(input_file);

    let mut output_file = File::create(output).expect("Failed to create output file");
    io::copy(&mut decoder, &mut output_file).expect("Extraction failed");

    println!("✅ Extracted: {} → {}", input, output);
}

/* ---------------- BENCHMARK ---------------- */

fn benchmark(input: &str) {
    let compressed = format!("{}.gz", input);

    let original_size = metadata(input).unwrap().len();

    let start = Instant::now();
    compress_file(input);
    let compression_time = start.elapsed();

    let compressed_size = metadata(&compressed).unwrap().len();
    let ratio = compressed_size as f64 / original_size as f64;

    println!("\n📊 Benchmark Results");
    println!("Original Size   : {} bytes", original_size);
    println!("Compressed Size : {} bytes", compressed_size);
    println!("Compression Ratio: {:.2}", ratio);
    println!("Time Taken      : {:?}", compression_time);
}

/* ---------------- HELP ---------------- */

fn print_usage() {
    println!("\n📦 File Compression Tool");
    println!("Usage:");
    println!("  compress <file>");
    println!("  extract <file.gz>");
    println!("  benchmark <file>");
}
