use std::{
    fs::{File, OpenOptions},
    io::Write,
};

pub struct BagzWriter {
    file: File,
    data: Vec<Vec<u8>>,
}

impl BagzWriter {
    fn new(filename: &str) -> std::io::Result<Self> {
        Ok(BagzWriter {
            file: OpenOptions::new()
                .write(true) // open file for writing
                .create(true) // create file if it doesn't exist
                .truncate(true) // if exists and has content, delete the content
                .open(filename)?,
            data: vec![],
        })
    }

    fn push(&mut self, item: &[u8]) {
        self.data.push(item.to_vec());
    }

    fn flush(&mut self) -> std::io::Result<()> {
        let mut writer = std::io::BufWriter::new(&self.file);
        // first dump all data concatenated
        // then write limits at the end
        for (i, item) in self.data.iter().enumerate() {
            let bytes_written = writer.write(item)?;
            if bytes_written != item.len() {
                return Err(std::io::Error::other(format!(
                    "Failed to write all bytes for item at index {i}"
                )));
            }
        }

        // limits are accumulative, of course
        let mut accum = 0u64;
        for item in &self.data {
            accum += item.len() as u64;
            let bytes_written = writer.write(&accum.to_le_bytes())?;
            if bytes_written != 8 {
                return Err(std::io::Error::other("Failed to write limits"));
            }
        }
        Ok(())
    }
}

impl Drop for BagzWriter {
    fn drop(&mut self) {
        let _ = self.flush();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_write_simple_file() {
        let mut writer = BagzWriter::new("test.bagz").unwrap();
        writer.push(b"abcdef");
        writer.push(b"123");
        writer.push(b"catcat");

        // exiting the scope will flush the data, thanks to the Drop impl
        // confirmed the binary content is what we expect as per Bag readme
        // I should probably write to a temp file, tho
    }
}
