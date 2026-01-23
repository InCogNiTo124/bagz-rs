import pybagz_rs

examples = [b"abcdef", b"123", b"catcat"]

# TODO: context manager
writer = pybagz_rs.Writer("test.bagz")
for example in examples:
    writer.push(example)
writer.flush()

reader = pybagz_rs.Reader("test.bagz")
for i, item in enumerate(reader):
    assert item == examples[i]

# test throwing a correct exception
try:
    assert reader[3] is None
except IndexError:
    pass  # expected

assert set(reader[:2]) & set(reader[1:]) == {reader[-2]}
