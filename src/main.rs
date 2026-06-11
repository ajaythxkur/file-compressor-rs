use std::collections::{BinaryHeap, HashMap};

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

fn main() {
    let text = r#"abhishek"#;
    let map = build_frequency_map(text);
    let root = build_huffman_tree(&map).unwrap();
    let codes = generate_codes(&root);
    println!("{:?}", codes);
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
