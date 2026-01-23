use pyo3::prelude::*;

// this gets imported as `import pybagz_rs` in Python
#[pymodule]
mod pybagz_rs {
    use bagz_rs::{BagzReader, BagzWriter};
    use pyo3::prelude::*;
    use pyo3::types::{PyBytes, PyList, PySlice};

    // pyo3 boilerplate to allow indexing with both integers and slices
    #[derive(FromPyObject)]
    enum SequenceIndex<'a> {
        #[pyo3(transparent, annotation = "int")]
        Int(isize),
        #[pyo3(transparent, annotation = "slice")]
        Slice(Bound<'a, PySlice>),
    }

    #[pyclass(name = "Reader")]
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

        // Allow python to use reader[i] (i could be negative) or reader[slice]
        fn __getitem__(&self, py: Python<'_>, index: SequenceIndex) -> PyResult<Py<PyAny>> {
            match index {
                SequenceIndex::Int(idx) => {
                    let len = self.inner.len();
                    // support negative indices
                    let i = if idx < 0 { len as isize + idx } else { idx };

                    // negative indices can only go to -len, if idx is still negative, that's an error
                    if i < 0 || i >= len as isize {
                        return Err(pyo3::exceptions::PyIndexError::new_err(format!(
                            "Index {} out of bounds",
                            idx
                        )));
                    }

                    let item = &self.inner[i as usize];
                    Ok(PyBytes::new(py, item).into_any().unbind())
                }

                SequenceIndex::Slice(slice) => {
                    // returning an owned vector if slice
                    let len = self.inner.len();
                    let indices = slice.indices(len as isize)?;

                    // I want to try to rewrite this using iterators
                    let mut elements = Vec::with_capacity(indices.slicelength);
                    let mut i = indices.start;
                    for _ in 0..indices.slicelength {
                        if i >= 0 && i < len as isize {
                            let item = &self.inner[i as usize];
                            elements.push(PyBytes::new(py, item));
                        }
                        i += indices.step;
                    }
                    let list = PyList::new(py, elements)?;
                    Ok(list.into_any().unbind())
                }
            }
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

    #[pyclass(name = "Writer")]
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

        fn __enter__(slf: PyRef<Self>) -> PyRef<Self> {
            slf
        }

        fn __exit__(
            &mut self,
            _exc_type: Option<&Bound<'_, PyAny>>,
            _exc_value: Option<&Bound<'_, PyAny>>,
            _traceback: Option<&Bound<'_, PyAny>>,
        ) -> PyResult<()> {
            // apparently most people ignore exceptions above:
            // https://github.com/search?q=pyo3+AND+__exit__+path%3A%2F%5C.rs%24%2F&type=code
            // I don't have much cleanup to do, so I'll let PyO3 handle PyResult from flush
            self.flush()
        }
    }
}
