use std::{fs, path::PathBuf};

use clap::{Parser, ValueEnum};

mod compression;
mod huffman;

#[derive(Debug, Parser)]
struct Args {
    #[arg(value_enum)]
    action: Action,
    input: PathBuf,
    output: PathBuf,
}

#[derive(Debug, ValueEnum, Clone)]
enum Action {
    Compress,
    Decompress,
}

fn main() {
    let args = Args::parse();

    match args.action {
        Action::Compress => {
            let text = fs::read_to_string(args.input).expect("Failed to read the file path");
            let start = std::time::Instant::now();
            let compressed = compression::compress(&text);
            let duration = start.elapsed();
            println!("Compression Time: {:?}", duration);
            fs::write(args.output, &compressed).expect("Failed to write output file path");
            let original_size = text.len();
            let compressed_size = compressed.len();
            let ratio = 100.0 * (1.0 - compressed_size as f64 / original_size as f64);
            println!("Original Size:   {} bytes", original_size);
            println!("Compressed Size: {} bytes", compressed_size);
            println!("Compression:     {:.2}%", ratio);
        }
        Action::Decompress => {
            let data = fs::read(args.input).expect("Failed to read the file path");
            let start = std::time::Instant::now();
            let contents = compression::decompress(data);
            let duration = start.elapsed();
            println!("Decompression Time: {:?}", duration);
            fs::write(args.output, contents).expect("Failed to write output file path");
        }
    }
}
