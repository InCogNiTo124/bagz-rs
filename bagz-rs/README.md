# bagz-rs (Core)

`bagz-rs` is a pure Rust library for handling `.bagz` files. It provides
efficient random access reading and sequential writing.

## Installation

Add this to your `Cargo.toml`:

```toml
[dependencies]
bagz-rs = { path = "../bagz-rs" } # not yet available on crates.io
```

## Simple usage

```rust
use bagz_rs::{BagzWriter, BagzReader};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Writing
    let mut writer = BagzWriter::new("test.bagz")?;
    writer.push(b"Hello")?;
    writer.push(b"World")?;
    writer.flush()?;

    // Reading
    let mut reader = BagzReader::new("test.bagz")?;

    // Random access
    assert_eq!(&reader[1], b"World");

    Ok(())
}
```
