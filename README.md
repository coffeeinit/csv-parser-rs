# csv-parser-rs

[![CI](https://github.com/coffeeinit/csv-parser-rs/actions/workflows/ci.yml/badge.svg)](https://github.com/coffeeinit/csv-parser-rs/actions/workflows/ci.yml)
[![PyPI](https://img.shields.io/pypi/v/csv-parser-rs.svg?label=PyPI&cacheSeconds=300)](https://pypi.org/project/csv-parser-rs/)

A fast CSV parser for Python. The parser logic is written in Rust, exposed
to Python through [PyO3](https://pyo3.rs) and the
[`csv`](https://docs.rs/csv) crate, and packaged as a normal installable
Python package (not a loose `.whl` file you have to manually track).

- PyPI: https://pypi.org/project/csv-parser-rs/
- Source: https://github.com/coffeeinit/csv-parser-rs

## Why this instead of Python's built-in `csv` module or `pandas`?

- **Speed.** The parsing loop runs as compiled, native Rust code, not
  interpreted Python bytecode. For large files this is several times
  faster than the Python standard library's `csv` module, with none of
  the memory overhead of loading a full `pandas.DataFrame` just to read
  rows.
- **No heavy dependency tree.** `pandas` pulls in numpy and a large
  install footprint. This package is a single small compiled extension
  with no runtime Python dependencies at all.
- **Still simple Python on the outside.** You call plain functions and
  get back plain Python lists of strings — no special object, no new
  API to learn.
- **Memory safety from Rust.** The parsing code cannot segfault or read
  out-of-bounds memory the way a naive C extension could; Rust's
  compiler rules this out at compile time.

## Install

Once published, install it like any other PyPI package:

```bash
pip install csv-parser-rs
```

This installs a prebuilt wheel for your platform (Linux, macOS, or
Windows; CPython 3.9–3.12) — no Rust compiler needed on your machine.
`pip` picks the right wheel automatically; you never touch a `.whl`
file by hand.

## Import and use

```python
import csv_parser_rs

# 1. Read a CSV file straight from disk
rows = csv_parser_rs.read_csv("data.csv")
print(rows)  # [["a", "b"], ["1", "2"]]

# 2. Read a file that has a header row (header is left out of the result)
rows = csv_parser_rs.read_csv("data.csv", has_header=True)

# 3. Parse CSV text you already have in memory, as a string
rows = csv_parser_rs.parse_csv("a,b\n1,2\n")

# 4. Use a different delimiter — tab, semicolon, pipe, anything one character
rows = csv_parser_rs.read_csv("data.tsv", delimiter="\t")

# 5. Write rows out to a CSV file
csv_parser_rs.write_csv("out.csv", [["a", "b"], ["1", "2"]])
```

### Function reference

| Function | Signature | Returns |
|---|---|---|
| `read_csv` | `read_csv(path, delimiter=",", has_header=False)` | `list[list[str]]` |
| `parse_csv` | `parse_csv(text, delimiter=",", has_header=False)` | `list[list[str]]` |
| `write_csv` | `write_csv(path, rows, delimiter=",")` | `None` |

All three raise a plain `ValueError` on bad input (missing file,
delimiter that isn't exactly one character, malformed CSV), so normal
Python `try`/`except ValueError` handles errors the way you'd expect.

Quoted fields, embedded commas, and Unicode text are all handled
correctly (see `tests/e2e/test_e2e.py` for worked examples), and the
output of `write_csv` round-trips cleanly with Python's own `csv`
module in both directions.

## Repository layout

```
.
├── src/lib.rs              # Rust implementation + Rust unit tests
├── benches/csv_bench.rs    # Criterion benchmarks (parsing throughput)
├── tests/
│   ├── test_csv_parser_rs.py   # Python unit tests
│   └── e2e/test_e2e.py         # End-to-end tests (real files, round trips)
├── .github/workflows/
│   ├── ci.yml               # Build + test (Rust & Python) + benchmark, on every push/PR
│   └── release.yml          # Build wheels for Linux/macOS/Windows, publish
│                             # a GitHub Release, and publish to PyPI, on a
│                             # version tag (e.g. v0.1.0)
├── Cargo.toml
└── pyproject.toml
```

## Build and test it yourself

Needs a Rust toolchain (`cargo`, `rustc`) and Python 3.9+.

```bash
git clone https://github.com/coffeeinit/csv-parser-rs.git
cd csv-parser-rs

python3 -m venv .venv
source .venv/bin/activate          # on Windows: .venv\Scripts\activate
pip install maturin pytest

# Build the Rust extension and install it into the active venv
maturin develop --release

# Run Rust unit tests
cargo test --lib

# Run Python unit tests + end-to-end tests
pytest tests/ -v

# Run the benchmark suite
cargo bench --bench csv_bench
```

## Benchmark results

`cargo bench` uses [Criterion](https://bheisler.github.io/criterion.rs/)
and writes an HTML report to `target/criterion/report/index.html` with
timing graphs and statistical comparison against the previous run. CI
runs this on every push to `main` and uploads the report as a build
artifact.

## Releasing a new version

1. Bump the version number in both `Cargo.toml` and `pyproject.toml`.
2. Commit, then tag and push:
   ```bash
   git tag v0.1.0
   git push origin v0.1.0
   ```
3. Pushing the tag triggers `.github/workflows/release.yml`, which:
   - builds wheels for Linux, macOS, and Windows (CPython 3.9–3.12),
   - builds a source distribution (`sdist`),
   - attaches all of them to a new GitHub Release for that tag,
   - and publishes the package to PyPI (needs a configured
     [Trusted Publisher](https://docs.pypi.org/trusted-publishers/) or
     `PYPI_API_TOKEN` secret — see below).

### One-time PyPI setup

PyPI's modern, recommended way needs no stored token at all — it's set
up on PyPI's side, under your project's settings:

1. Push the project to GitHub first (so PyPI can verify the repo).
2. On PyPI, go to your project's **Publishing** settings and add a
   trusted publisher: GitHub repo `coffeeinit/csv-parser-rs`, workflow
   file `release.yml`, environment `pypi`.
3. That's it — `release.yml` is already set up to use this (the
   `permissions: id-token: write` and `environment: pypi` lines).

## License

MIT
