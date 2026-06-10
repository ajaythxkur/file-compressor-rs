## File Compression in Rust

A file compression utility based on Huffman Coding.

### Note

Since Rust's `BinaryHeap` is a max-heap by default, a custom `Ord` implementation is used to reverse the ordering and simulate a min-heap. This ensures that the nodes with the lowest frequencies are always extracted first during Huffman tree construction.