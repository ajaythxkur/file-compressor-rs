use std::collections::HashMap;

use bit_vec::BitVec;
use serde::{Deserialize, Serialize};

use crate::huffman::{
    build_frequency_map, build_huffman_tree, decode, encode, generate_huffman_codes,
};

#[derive(Debug, Serialize, Deserialize)]
struct CompressedData {
    data: BitVec,
    codes: HashMap<char, String>,
}
pub fn compress(text: &str) -> Vec<u8> {
    let map = build_frequency_map(text);
    let root = build_huffman_tree(&map).unwrap();
    let codes = generate_huffman_codes(&root);
    let encoded = encode(text, &codes);
    let packed = pack_bits(&encoded);
    let compressed_data = CompressedData {
        data: packed,
        codes,
    };
    rmp_serde::encode::to_vec(&compressed_data).unwrap()
}

fn pack_bits(encoded: &str) -> BitVec {
    let mut bits = BitVec::new();

    for bit in encoded.chars() {
        bits.push(bit == '1');
    }

    bits
}

pub fn decompress(data: Vec<u8>) -> String {
    let compressed_data: CompressedData = rmp_serde::decode::from_slice(&data).unwrap();
    let mut reverse_codes = HashMap::new();
    for (ch, code) in compressed_data.codes {
        reverse_codes.insert(code, ch);
    }

    decode(&compressed_data.data, &reverse_codes)
}
