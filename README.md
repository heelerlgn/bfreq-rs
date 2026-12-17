# bfreq-rs

A small Rust utility that computes a byte-frequency table and Shannon entropy for a binary file. It is useful for inspecting webhook payload captures and other opaque byte streams.

```
cargo run --release -- sample.bin --top 16
```

The command prints total bytes, entropy in bits per byte, distinct byte count, and the most frequent byte values. It uses only the Rust standard library.

Run the test suite with `cargo test`.
