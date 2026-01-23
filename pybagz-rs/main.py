import pybagz_rs

examples = [b"abcdef", b"123", b"catcat"]

with pybagz_rs.Writer("test.bagz") as writer:
    for example in examples:
        writer.push(example)

reader = pybagz_rs.Reader("test.bagz")
for i, item in enumerate(reader):
    assert item == examples[i]

# test throwing a correct exception
try:
    assert reader[3] is None
except IndexError:
    pass  # expected

assert set(reader[:2]) & set(reader[1:]) == {reader[-2]}
