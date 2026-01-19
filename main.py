import bagz_rs

examples = [b"abcdef", b"123", b"catcat"]

# TODO: context manager
writer = bagz_rs.BagzWriter("test.bagz")
for example in examples:
    writer.push(example)
writer.flush()

reader = bagz_rs.BagzReader("test.bagz")
for i, item in enumerate(reader):
    assert item == examples[i]

# test throwing a correct exception
try:
    assert reader[3] is None
except IndexError:
    pass  # expected
