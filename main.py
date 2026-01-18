import bagz_rs

# TODO: context manager
writer = bagz_rs.BagzWriter("test.bagz")
writer.push(b"abcdef")
writer.push(b"123")
writer.push(b"catcat")
writer.flush()

# TODO: for loop iterator
reader = bagz_rs.BagzReader("test.bagz")
assert reader[0] == b"abcdef"
assert reader[1] == b"123"
assert reader[2] == b"catcat"
try:
    assert reader[3] is None
except IndexError:
    pass  # expected
