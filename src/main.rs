use std::{collections::{BinaryHeap, HashMap}, fs, path::PathBuf};

use bit_vec::BitVec;
use serde::{Deserialize, Serialize};
use clap::{Parser, ValueEnum};

#[derive(Debug)]
struct Node {
    ch: Option<char>,
    freq: usize,
    left: Option<Box<Node>>,
    right: Option<Box<Node>>,
}

impl Ord for Node {
    // defines the rules
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        other.freq.cmp(&self.freq)
    }
}

impl PartialOrd for Node {
    // delegates to the rules defined in Ord
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

impl PartialEq for Node {
    fn eq(&self, other: &Self) -> bool {
        self.freq == other.freq
    }
}
impl Eq for Node {}

#[derive(Debug, Serialize, Deserialize)]
struct CompressedData {
    data: BitVec,
    codes: HashMap<char, String>
}

#[derive(Debug, Parser)]
struct Args {
    #[arg(value_enum)]
    action: Action,
    input: PathBuf,
    output: PathBuf
}

#[derive(Debug, ValueEnum, Clone)]
enum Action {
    Compress,
    Decompress
}

fn main() {
    let args = Args::parse();

    match args.action {
        Action::Compress => {
            let text = fs::read_to_string(args.input).unwrap();
            let map = build_frequency_map(&text);
            let root = build_huffman_tree(&map).unwrap();
            let codes = generate_codes(&root);
            let encoded = encode_text(&text, &codes);
            let packed = pack_bits(&encoded);
            let compressed_data = CompressedData {
                data: packed,
                codes
            };
            let compressed = rmp_serde::encode::to_vec(&compressed_data).unwrap();
            std::fs::write(args.output, compressed).expect("Failed to write output file");
        }
        Action::Decompress => {
            let data = fs::read(args.input).unwrap();
            let compressed_data: CompressedData = rmp_serde::decode::from_slice(&data).expect("Failed to parse compressed data");
            let mut reverse_codes = HashMap::new();
            for (ch, code) in compressed_data.codes {
                reverse_codes.insert(code, ch);
            }

            let contents = decode(&compressed_data.data, &reverse_codes);
            fs::write(args.output, contents).expect("Failed to write output file path");

        }
    }
   
}

fn build_frequency_map(text: &str) -> HashMap<char, usize> {
    let mut map = HashMap::new();

    for ch in text.chars() {
        *map.entry(ch).or_insert(0) += 1;
    }

    map
}

fn build_huffman_tree(map: &HashMap<char, usize>) -> Option<Node> {
    let mut heap = BinaryHeap::new();

    for (ch, freq) in map.iter() {
        heap.push(Node {
            ch: Some(*ch),
            freq: *freq,
            left: None,
            right: None,
        });
    }

    while heap.len() > 1 {
        let left = heap.pop().unwrap();
        let right = heap.pop().unwrap();
        let parent: Node = Node {
            ch: None,
            freq: left.freq + right.freq,
            left: Some(Box::new(left)),
            right: Some(Box::new(right)),
        };
        heap.push(parent);
    }

    heap.pop()
}

fn generate_codes(root: &Node) -> HashMap<char, String> {
    let mut codes = HashMap::new();
    if let Some(ch) = root.ch {
        codes.insert(ch, "0".to_string());
        return codes;
    }

    let current_code = String::new();
    build_codes(root, current_code, &mut codes);
    codes
}

fn build_codes(node: &Node, current_code: String, codes: &mut HashMap<char, String>) {
    if let Some(ch) = node.ch {
        codes.insert(ch, current_code);
        return;
    };

    if let Some(left) = &node.left {
        build_codes(left, format!("{}0", current_code), codes);
    }

    if let Some(right) = &node.right {
        build_codes(right, format!("{}1", current_code), codes);
    }
}

fn encode_text(
    text: &str,
    codes: &HashMap<char, String>
) -> String {
    let mut encoded = String::new();

    for ch in text.chars() {
        if let Some(code) = codes.get(&ch) {
            encoded.push_str(code);
        }
    }

    encoded
}

fn pack_bits(encoded: &str) -> BitVec {
    let mut bits = BitVec::new();

    for bit in encoded.chars() {
        bits.push(bit == '1');
    }

    bits
}

fn decode(data: &BitVec, reverse_codes: &HashMap<String, char>) -> String {
    let mut output = String::new();
    let mut current = String::new();

    for bit in data.iter() {
        current.push(if bit { '1' } else { '0' });

        if let Some(ch) = reverse_codes.get(&current) {
            output.push(*ch);
            current.clear();
        }
    }

    output
} 