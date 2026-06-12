# file-compressor-rs

A file compression utility written in Rust that implements Huffman Coding from scratch.

## Features

- File compression using Huffman Coding
- Lossless decompression
- Fast command-line workflow
- Written entirely in Rust

## Usage

### Compress

```bash
cargo run -- compress input.txt output.huff
```

### Decompress

```bash
cargo run -- decompress output.huff output.txt
```
