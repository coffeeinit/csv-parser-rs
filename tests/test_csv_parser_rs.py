import csv_parser_rs


def test_parse_csv_basic():
    text = "a,b,c\n1,2,3\n4,5,6\n"
    rows = csv_parser_rs.parse_csv(text)
    assert rows == [["a", "b", "c"], ["1", "2", "3"], ["4", "5", "6"]]


def test_parse_csv_with_header():
    text = "a,b,c\n1,2,3\n"
    rows = csv_parser_rs.parse_csv(text, has_header=True)
    assert rows == [["1", "2", "3"]]


def test_parse_csv_custom_delimiter():
    text = "a;b;c\n1;2;3\n"
    rows = csv_parser_rs.parse_csv(text, delimiter=";")
    assert rows == [["a", "b", "c"], ["1", "2", "3"]]


def test_read_and_write_csv(tmp_path):
    path = tmp_path / "data.csv"
    rows_in = [["name", "age"], ["Ann", "30"], ["Raj", "25"]]
    csv_parser_rs.write_csv(str(path), rows_in)

    rows_out = csv_parser_rs.read_csv(str(path))
    assert rows_out == rows_in


def test_bad_delimiter_raises():
    try:
        csv_parser_rs.parse_csv("a,b\n1,2\n", delimiter="::")
        assert False, "should have raised ValueError"
    except ValueError:
        pass
