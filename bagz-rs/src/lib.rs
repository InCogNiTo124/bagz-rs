mod reader;
mod writer;

pub use reader::{BagzIterator, BagzReader};
pub use writer::BagzWriter;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_write_simple_file() {
        let mut dir = tempfile::tempdir().unwrap();
        dir.disable_cleanup(true);
        let file_path = dir.path().join("test.bagz");
        let filename = file_path.to_str().unwrap();

        // exiting the scope will flush the data, thanks to the Drop impl
        {
            let mut writer = BagzWriter::new(filename).unwrap();
            writer.push(b"abcdef");
            writer.push(b"123");
            writer.push(b"catcat");
        }

        let reader = BagzReader::new(filename).unwrap();
        assert_eq!(&reader[0], b"abcdef");
        assert_eq!(&reader[1], b"123");
        assert_eq!(&reader[2], b"catcat");
    }

    #[test]
    fn test_iterate_file() {
        let dir = tempfile::tempdir().unwrap();
        let file_path = dir.path().join("test_iter.bagz");
        let filename = file_path.to_str().unwrap();

        let examples: Vec<Vec<u8>> = vec![b"first".to_vec(), b"second".to_vec(), b"third".to_vec()];

        {
            let mut writer = BagzWriter::new(filename).unwrap();
            for item in &examples {
                writer.push(item);
            }
        }

        let reader = BagzReader::new(filename).unwrap();
        for (i, item) in reader.into_iter().enumerate() {
            // item is &[u8], examples[i] is Vec<u8>
            // luckily there's impl PartialEq<Vec<u8>> for &[u8]
            // which compares actual byte sequences (we want that)
            assert_eq!(item, examples[i]);
        }
    }
}
