# bagz-rs monorepo

This repository contains the Rust implementation and Python bindings for the
`.bagz` file format.

## Structure

- [`bagz-rs`](./bagz-rs): The core Rust library for reading and writing `.bagz`
  files.
- [`pybagz_rs`](./pybagz_rs): Python bindings for the core library (PyO3).

## About various implementations

This project is a Pure Rust reimplementation of
[bagz](https://github.com/google-deepmind/bagz) because I want to learn about
Rust, library design and PyO3 bindings. Will try my best in making it a drop-in
replacement (no promises tho)

> **Note:** This is a passion project and a work in progress.

## Development

To build the entire workspace:

```bash
cargo build --release
```
