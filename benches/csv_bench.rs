use criterion::{black_box, criterion_group, criterion_main, Criterion};
use csv_parser_rs::parse_csv_str;

fn make_csv_text(rows: usize, cols: usize) -> String {
    let mut text = String::new();
    for r in 0..rows {
        let fields: Vec<String> = (0..cols).map(|c| format!("row{}col{}", r, c)).collect();
        text.push_str(&fields.join(","));
        text.push('\n');
    }
    text
}

fn bench_parse_small(c: &mut Criterion) {
    let text = make_csv_text(100, 10);
    c.bench_function("parse_csv_100_rows_10_cols", |b| {
        b.iter(|| parse_csv_str(black_box(&text), b',', false).unwrap())
    });
}

fn bench_parse_medium(c: &mut Criterion) {
    let text = make_csv_text(10_000, 10);
    c.bench_function("parse_csv_10000_rows_10_cols", |b| {
        b.iter(|| parse_csv_str(black_box(&text), b',', false).unwrap())
    });
}

fn bench_parse_large(c: &mut Criterion) {
    let text = make_csv_text(100_000, 10);
    c.bench_function("parse_csv_100000_rows_10_cols", |b| {
        b.iter(|| parse_csv_str(black_box(&text), b',', false).unwrap())
    });
}

fn bench_parse_wide(c: &mut Criterion) {
    let text = make_csv_text(1_000, 100);
    c.bench_function("parse_csv_1000_rows_100_cols", |b| {
        b.iter(|| parse_csv_str(black_box(&text), b',', false).unwrap())
    });
}

criterion_group!(
    benches,
    bench_parse_small,
    bench_parse_medium,
    bench_parse_large,
    bench_parse_wide
);
criterion_main!(benches);
