# bagz-rs

`bagz-rs` is a small Rust library and CLI tool for handling `.bagz` files. It's
meant to be a pure Rust reimplementation of the `.bagz` file format.
[bagz](https://github.com/google-deepmind/bagz) is a simple, custom binary
container format designed to be a straightforward way to store and retrieve
binary blobs with an index.

> **Note:** This is a passion project and a work in progress. It is not
> production-ready yet, but it's built with love (and some guidance from
> Gemini).

## What it does

It allows you to:

1. **Write** multiple binary entries into a single file.
2. **Read** them back efficiently using an offset table.
3. **Inspect** files using the included CLI.

## Installation

To build the tool, you'll need Rust and Cargo installed.

```bash
git clone https://github.com/your-username/bagz-rs.git
cd bagz-rs
cargo build --release
```

## Usage

### Rust

You can use `bagz-rs` directly in your Rust applications to read and write
`.bagz` files.

```rust
use bagz_rs::{BagzWriter, BagzReader};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Writing a bagz file
    let mut writer = BagzWriter::new("test.bagz")?;
    writer.push(b"Hello")?;
    writer.push(b"World")?;
    writer.flush()?;

    // Reading a bagz file
    let mut reader = BagzReader::new("test.bagz")?;

    // Efficient random access
    let item = reader.get(1)?;
    println!("{:?}", item); // Some(b"World")

    Ok(())
}
```

### Python

`bagz-rs` aims to provide Python bindings that can serve as a drop-in
replacement for the official
[`bagz` Python library](https://pypi.org/project/bagz/).

Ensure you have built the Python extension (e.g., using `maturin build`).

```python
import bagz_rs

examples = [b"abcdef", b"123", b"catcat"]

# Writing
writer = bagz_rs.BagzWriter("test.bagz")
for example in examples:
    writer.push(example)
writer.flush()

# Reading
reader = bagz_rs.BagzReader("test.bagz")
for i, item in enumerate(reader):
    print(f"Read item {i}: {item}")
```

## Why?

I'm brushing up on Rust, library design, and PyO3 interop.
