use std::collections::{BinaryHeap, HashMap};

#[derive(Debug)]
struct Node {
    ch: Option<char>,
    freq: usize,
    left: Option<Box<Node>>,
    right: Option<Box<Node>>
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


fn main() {
    let text = "abhishek";
    let map = build_frequency_map(text);
    let root = build_huffman_tree(&map);
    println!("{:?}", root);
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
            right: None
        });
    }

    while heap.len() > 1 {
        let left = heap.pop().unwrap();
        let right = heap.pop().unwrap();
        let parent: Node = Node {
            ch: None,
            freq: left.freq + right.freq,
            left: Some(Box::new(left)),
            right: Some(Box::new(right))
        };
        heap.push(parent);
    }

    heap.pop()

}