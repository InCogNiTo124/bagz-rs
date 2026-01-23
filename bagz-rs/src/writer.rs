use std::{
    fs::{File, OpenOptions},
    io::Write,
};
pub struct BagzWriter {
    file: File,
    data: Vec<Vec<u8>>,
}

impl BagzWriter {
    pub fn new(filename: &str) -> std::io::Result<Self> {
        Ok(BagzWriter {
            file: OpenOptions::new()
                .write(true) // open file for writing
                .create(true) // create file if it doesn't exist
                .truncate(true) // if exists and has content, delete the content
                .open(filename)?,
            data: vec![],
        })
    }

    pub fn push(&mut self, item: &[u8]) {
        self.data.push(item.to_vec());
    }

    pub fn flush(&mut self) -> std::io::Result<()> {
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
        // there are some subleties with flushing
        // since buffer is written on Drop, too, there was an interesting bug where running
        // flush and exiting the scope (function, or Python binding) would cause double flush
        // i.e. twice the data in a file. By pure accident, a file writen twice is still a valid
        // bagz file, so tests would pass, but hexdump or a diff would show the difference
        // clearing the data buffer seems to fix it... but I honestly think this is a loaded gun
        // waiting to go off in some other scenario
        self.data.clear();
        Ok(())
    }
}

impl Drop for BagzWriter {
    fn drop(&mut self) {
        let _ = self.flush();
    }
}
