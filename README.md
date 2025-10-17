# avro-rs

A Rust implementation of `avro-phonetic`. It is a small Rust library for writing Bangla (বাংলা) with Latin script.

This crate exposes a simple `parse` function that accepts a string and returns a transliterated Bangla string.

## Example

```rust
use avro_rs::parse;

fn main() {
    let input = "ami banglar gan gai";
    let output = parse(input);
    assert_eq!(output, "আমি বাংলার গান গাই");
    println!("{} -> {}", input, output);
}
```

## Running tests

This project uses Cargo. From the repository root run:

```bash
cargo test
```

## License

This project is provided under the MIT License. See the `LICENSE` file for details.
