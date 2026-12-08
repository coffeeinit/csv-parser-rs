use pyo3::exceptions::PyValueError;
use pyo3::prelude::*;
use pyo3::types::{PyList, PyModule};

/// Read a CSV file from disk and give back the rows as a list of lists of strings.
///
/// Args:
///     path: path to the CSV file.
///     delimiter: one-character field separator (default ",").
///     has_header: if true, do not put the first row in the output. (default false)
#[pyfunction]
#[pyo3(signature = (path, delimiter=",".to_string(), has_header=false))]
fn read_csv(py: Python<'_>, path: String, delimiter: String, has_header: bool) -> PyResult<Py<PyList>> {
    let delim_byte = get_delimiter_byte(&delimiter)?;

    let mut reader = csv::ReaderBuilder::new()
        .delimiter(delim_byte)
        .has_headers(has_header)
        .from_path(&path)
        .map_err(|e| PyValueError::new_err(format!("Cannot open file '{}': {}", path, e)))?;

    rows_to_pylist(py, &mut reader)
}

/// Parse CSV text held in a string and give back the rows as a list of lists of strings.
///
/// Args:
///     text: the CSV text.
///     delimiter: one-character field separator (default ",").
///     has_header: if true, do not put the first row in the output. (default false)
#[pyfunction]
#[pyo3(signature = (text, delimiter=",".to_string(), has_header=false))]
fn parse_csv(py: Python<'_>, text: String, delimiter: String, has_header: bool) -> PyResult<Py<PyList>> {
    let delim_byte = get_delimiter_byte(&delimiter)?;

    let mut reader = csv::ReaderBuilder::new()
        .delimiter(delim_byte)
        .has_headers(has_header)
        .from_reader(text.as_bytes());

    rows_to_pylist(py, &mut reader)
}

/// Write rows (a list of lists of strings) to a CSV file.
///
/// Args:
///     path: path to the output file.
///     rows: a list of rows; each row is a list of field values.
///     delimiter: one-character field separator (default ",").
#[pyfunction]
#[pyo3(signature = (path, rows, delimiter=",".to_string()))]
fn write_csv(path: String, rows: Vec<Vec<String>>, delimiter: String) -> PyResult<()> {
    let delim_byte = get_delimiter_byte(&delimiter)?;

    let mut writer = csv::WriterBuilder::new()
        .delimiter(delim_byte)
        .from_path(&path)
        .map_err(|e| PyValueError::new_err(format!("Cannot open file '{}' for write: {}", path, e)))?;

    for row in rows {
        writer
            .write_record(&row)
            .map_err(|e| PyValueError::new_err(format!("Write error: {}", e)))?;
    }
    writer
        .flush()
        .map_err(|e| PyValueError::new_err(format!("Flush error: {}", e)))?;
    Ok(())
}

/// Pure-Rust parse: give back rows as Vec<Vec<String>>, with no Python object.
/// Used by the test suite and by the benchmark code (cargo bench does not
/// link a live Python runtime, so this path must not touch pyo3 types).
pub fn parse_csv_str(text: &str, delimiter: u8, has_header: bool) -> Result<Vec<Vec<String>>, csv::Error> {
    let mut reader = csv::ReaderBuilder::new()
        .delimiter(delimiter)
        .has_headers(has_header)
        .from_reader(text.as_bytes());

    let mut out = Vec::new();
    for result in reader.records() {
        let record = result?;
        out.push(record.iter().map(|s| s.to_string()).collect());
    }
    Ok(out)
}

fn get_delimiter_byte(delimiter: &str) -> PyResult<u8> {
    let bytes = delimiter.as_bytes();
    if bytes.len() != 1 {
        return Err(PyValueError::new_err(
            "delimiter must be exactly one character",
        ));
    }
    Ok(bytes[0])
}

fn rows_to_pylist<R: std::io::Read>(
    py: Python<'_>,
    reader: &mut csv::Reader<R>,
) -> PyResult<Py<PyList>> {
    let out = PyList::empty(py);
    for result in reader.records() {
        let record =
            result.map_err(|e| PyValueError::new_err(format!("Parse error: {}", e)))?;
        let row: Vec<&str> = record.iter().collect();
        let py_row = PyList::new(py, row);
        out.append(py_row)?;
    }
    Ok(out.into())
}

/// Python module definition.
#[pymodule]
fn csv_parser_rs(_py: Python<'_>, m: &PyModule) -> PyResult<()> {
    m.add_function(wrap_pyfunction!(read_csv, m)?)?;
    m.add_function(wrap_pyfunction!(parse_csv, m)?)?;
    m.add_function(wrap_pyfunction!(write_csv, m)?)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_basic_rows() {
        let rows = parse_csv_str("a,b,c\n1,2,3\n", b',', false).unwrap();
        assert_eq!(rows, vec![
            vec!["a".to_string(), "b".to_string(), "c".to_string()],
            vec!["1".to_string(), "2".to_string(), "3".to_string()],
        ]);
    }

    #[test]
    fn skips_header_row() {
        let rows = parse_csv_str("a,b\n1,2\n", b',', true).unwrap();
        assert_eq!(rows, vec![vec!["1".to_string(), "2".to_string()]]);
    }

    #[test]
    fn custom_delimiter() {
        let rows = parse_csv_str("a;b\n1;2\n", b';', false).unwrap();
        assert_eq!(rows, vec![
            vec!["a".to_string(), "b".to_string()],
            vec!["1".to_string(), "2".to_string()],
        ]);
    }

    #[test]
    fn empty_input_gives_empty_rows() {
        let rows = parse_csv_str("", b',', false).unwrap();
        assert!(rows.is_empty());
    }
}
