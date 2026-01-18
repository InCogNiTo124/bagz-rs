# bagz-rs

`bagz-rs` is a small Rust library and CLI tool for handling `.bagz` files. It's
meant to be pure Rust reimplementation of the `.bagz` file format.
[bagz](https://github.com/google-deepmind/bagz) is a simple, custom binary
container format. It's designed to be a straightforward way to store and
retrieve binary blobs with an index.

**This is a passion project and a work in progress.** It is not production-ready
yet, but it's built with love (and a lot of guidance from Gemini).

## What it does

It allows you to:

1. **Write** multiple binary entries into a single file.
2. **Read** them back efficiently using an offset table.
3. **Inspect** files using the included CLI.

In future I want this project to have Python bindings, ideally a drop-in
replacement to the official
[`bagz` Python library](https://pypi.org/project/bagz/)

## Installation

To build the tool, you'll need Rust and Cargo installed.

```bash
git clone https://github.com/your-username/bagz-rs.git
cd bagz-rs
cargo build --release
```

## Why?

I'm brushing up on Rust, library design, and PyO3 interop.
