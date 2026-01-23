use std::ops::Index;

pub struct BagzReader {
    contents: Vec<u8>,
    limits: Vec<u64>,
}

impl BagzReader {
    pub fn new(filename: &str) -> std::io::Result<Self> {
        let contents = std::fs::read(filename)?;

        // read last 8 bytes to get the offset of the limits section
        match contents.last_chunk::<8>() {
            None => Err(std::io::Error::other("Malformed Bagz file")),
            Some(limits_start_le_bytes) => {
                let offset = u64::from_le_bytes(*limits_start_le_bytes);
                let mut limits = vec![0]; // for easier slicing
                limits.extend(
                    &contents[offset as usize..]
                        // this would be a perfect place for array_chunks(8)
                        // but alas, it's still not stable
                        // that's why I have to do the map shenanigans
                        .chunks_exact(8)
                        .map(|chunk| {
                            let mut arr = [0u8; 8];
                            arr.copy_from_slice(chunk);
                            u64::from_le_bytes(arr)
                        })
                        .collect::<Vec<u64>>(),
                );
                Ok(BagzReader {
                    contents: contents[..offset as usize].to_vec(),
                    limits,
                })
            }
        }
    }

    pub fn len(&self) -> usize {
        // -1 because limits has N+1 entries for N items (0 to end)
        self.limits.len().saturating_sub(1)
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
}

impl Index<usize> for BagzReader {
    type Output = [u8];

    fn index(&self, index: usize) -> &Self::Output {
        let start = self.limits[index] as usize;
        let end = self.limits[index + 1] as usize;
        &self.contents[start..end]
    }
}

pub struct BagzIterator<'a> {
    reader: &'a BagzReader,
    index: usize,
}

impl<'a> Iterator for BagzIterator<'a> {
    type Item = &'a [u8];

    fn next(&mut self) -> Option<Self::Item> {
        if self.index >= self.reader.limits.len() - 1 {
            None
        } else {
            let item = &self.reader[self.index];
            self.index += 1;
            Some(item)
        }
    }
}

impl<'a> IntoIterator for &'a BagzReader {
    type Item = &'a [u8];
    type IntoIter = BagzIterator<'a>;

    fn into_iter(self) -> Self::IntoIter {
        BagzIterator {
            reader: self,
            index: 0,
        }
    }
}
