use pyo3::prelude::*;

mod reader;
mod writer;

pub use reader::{BagzIterator, BagzReader};
pub use writer::BagzWriter;

// this gets imported as `import bagz_rs` in Python
#[pymodule]
mod bagz_rs {
    use super::{BagzReader, BagzWriter};
    use pyo3::prelude::*;

    #[pyclass(name = "BagzReader")]
    struct PyBagzReader {
        inner: BagzReader,
    }

    #[pymethods]
    impl PyBagzReader {
        #[new]
        fn new(filename: &str) -> PyResult<Self> {
            // bagz reader might fail to open the file, and it returns std::io::Result (not the usual Result)
            // we need to convert that to PyResult to respect PyO3 api
            match BagzReader::new(filename) {
                Ok(reader) => Ok(PyBagzReader { inner: reader }),
                Err(e) => Err(pyo3::exceptions::PyIOError::new_err(e.to_string())),
            }
        }

        fn __len__(&self) -> usize {
            self.inner.len()
        }

        fn __iter__(slf: PyRef<Self>) -> PyBagzIter {
            PyBagzIter {
                reader: slf.into(),
                index: 0,
            }
        }

        // Allow python to use reader[i]
        fn __getitem__(&self, index: usize) -> PyResult<&[u8]> {
            if index >= self.inner.len() {
                return Err(pyo3::exceptions::PyIndexError::new_err(format!(
                    "Index {} out of bounds",
                    index
                )));
            }
            Ok(&self.inner[index])
        }
    }

    // this is for the iterator returned by BagzReader.__iter__()
    #[pyclass(name = "BagzIter")]
    struct PyBagzIter {
        // Py is here to have a reference to a Python object
        // I don't understand this 100%, but iter is one of the examples of this in the PyO3 docs
        reader: Py<PyBagzReader>,
        index: usize,
    }

    #[pymethods]
    impl PyBagzIter {
        fn __iter__(slf: PyRef<Self>) -> PyRef<Self> {
            slf
        }

        fn __next__(mut slf: PyRefMut<Self>) -> Option<PyResult<Vec<u8>>> {
            let index = slf.index;
            // Acquire the GIL to access the Python object
            // We map the borrow to access the inner BagzReader
            let data = Python::attach(|py| {
                let reader = slf.reader.borrow(py);
                if index < reader.inner.len() {
                    // We must own the data to return it without lifetimes linked to the borrow
                    Some(Ok(reader.inner[index].to_vec()))
                } else {
                    None
                }
            });

            if data.is_some() {
                slf.index += 1;
            }
            data
        }
    }

    #[pyclass(name = "BagzWriter")]
    struct PyBagzWriter {
        inner: BagzWriter,
    }

    #[pymethods]
    impl PyBagzWriter {
        #[new]
        fn new(filename: &str) -> PyResult<Self> {
            // same thing as with BagzReader
            match BagzWriter::new(filename) {
                Ok(writer) => Ok(PyBagzWriter { inner: writer }),
                Err(e) => Err(pyo3::exceptions::PyIOError::new_err(e.to_string())),
            }
        }

        fn push(&mut self, data: &[u8]) {
            self.inner.push(data);
        }

        fn flush(&mut self) -> PyResult<()> {
            self.inner
                .flush()
                .map_err(|e| pyo3::exceptions::PyIOError::new_err(e.to_string()))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_write_simple_file() {
        let dir = tempfile::tempdir().unwrap();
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
