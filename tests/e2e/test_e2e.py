"""
End-to-end tests for csv_parser_rs.

These tests use only the installed, built package (the compiled Rust
extension through its Python API). No internal Rust function is called
direct. Each test does real file I/O in a temp directory, the way a
real user of the package would.
"""
import csv
import os

import pytest

import csv_parser_rs


def test_e2e_write_then_read_round_trip(tmp_path):
    path = tmp_path / "round_trip.csv"
    rows_in = [
        ["id", "name", "score"],
        ["1", "Ann", "88.5"],
        ["2", "Raj", "91.0"],
        ["3", "Mei", "76.2"],
    ]
    csv_parser_rs.write_csv(str(path), rows_in)
    rows_out = csv_parser_rs.read_csv(str(path))
    assert rows_out == rows_in


def test_e2e_header_is_dropped_on_request(tmp_path):
    path = tmp_path / "with_header.csv"
    rows_in = [["id", "value"], ["1", "a"], ["2", "b"]]
    csv_parser_rs.write_csv(str(path), rows_in)

    rows_out = csv_parser_rs.read_csv(str(path), has_header=True)
    assert rows_out == [["1", "a"], ["2", "b"]]


def test_e2e_tab_delimiter_file(tmp_path):
    path = tmp_path / "data.tsv"
    rows_in = [["a", "b"], ["1", "2"]]
    csv_parser_rs.write_csv(str(path), rows_in, delimiter="\t")

    rows_out = csv_parser_rs.read_csv(str(path), delimiter="\t")
    assert rows_out == rows_in

    # the file on disk must really be tab-separated
    text = path.read_text()
    assert "\t" in text


def test_e2e_fields_with_commas_and_quotes(tmp_path):
    path = tmp_path / "quoted.csv"
    rows_in = [
        ["note", "amount"],
        ['He said "hello, world"', "1,000"],
        ["plain text", "2"],
    ]
    csv_parser_rs.write_csv(str(path), rows_in)
    rows_out = csv_parser_rs.read_csv(str(path))
    assert rows_out == rows_in


def test_e2e_unicode_fields(tmp_path):
    path = tmp_path / "unicode.csv"
    rows_in = [["city", "note"], ["Chennai", "நன்றி"], ["Tokyo", "ありがとう"]]
    csv_parser_rs.write_csv(str(path), rows_in)
    rows_out = csv_parser_rs.read_csv(str(path))
    assert rows_out == rows_in


def test_e2e_empty_file_gives_empty_list(tmp_path):
    path = tmp_path / "empty.csv"
    path.write_text("")
    rows_out = csv_parser_rs.read_csv(str(path))
    assert rows_out == []


def test_e2e_interop_with_python_stdlib_csv(tmp_path):
    """A file written by Python's own csv module must read back the same
    way through csv_parser_rs, and the reverse."""
    path = tmp_path / "stdlib_written.csv"
    rows_in = [["a", "b", "c"], ["1", "2", "3"]]
    with open(path, "w", newline="") as f:
        writer = csv.writer(f)
        writer.writerows(rows_in)

    rows_out = csv_parser_rs.read_csv(str(path))
    assert rows_out == rows_in

    path2 = tmp_path / "rust_written.csv"
    csv_parser_rs.write_csv(str(path2), rows_in)
    with open(path2, newline="") as f:
        reader = csv.reader(f)
        stdlib_rows = [row for row in reader]
    assert stdlib_rows == rows_in


def test_e2e_large_file(tmp_path):
    path = tmp_path / "large.csv"
    rows_in = [["id", "value"]] + [[str(i), f"v{i}"] for i in range(20_000)]
    csv_parser_rs.write_csv(str(path), rows_in)

    rows_out = csv_parser_rs.read_csv(str(path))
    assert len(rows_out) == len(rows_in)
    assert rows_out[0] == rows_in[0]
    assert rows_out[-1] == rows_in[-1]


def test_e2e_file_not_found_raises():
    with pytest.raises(ValueError):
        csv_parser_rs.read_csv("/path/does/not/exist/nope.csv")


def test_e2e_parse_text_matches_file_read(tmp_path):
    text = "a,b\n1,2\n3,4\n"
    path = tmp_path / "small.csv"
    path.write_text(text)

    from_text = csv_parser_rs.parse_csv(text)
    from_file = csv_parser_rs.read_csv(str(path))
    assert from_text == from_file
