# pybagz-rs

Python bindings for `bagz-rs`, providing a drop-in replacement for the official
bagz library where possible.

## Installation

You can build and install development bindings using `maturin`.

```bash
pip install maturin
maturin develop
```

## Usage

```python
import pybagz_rs

# Writing
writer = pybagz_rs.BagzWriter("data.bagz")
writer.push(b"item1")
writer.push(b"item2")
writer.flush()

# Reading
reader = pybagz_rs.BagzReader("data.bagz")
print(reader[1]) # b"item2"

# Supports iter
for item in reader:
    print(item)
```
