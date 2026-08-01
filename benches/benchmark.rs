//! Criterion benchmarks for `textdistance-rs`.
//!
//! # Adding benchmarks
//!
//! 1. Add a `bench_<algorithm>` function for each algorithm.
//! 2. Use input data from `benches/data/` (plain-text corpora).
//! 3. Run with:  `cargo bench`
//! 4. HTML reports are written to `target/criterion/`.
//!
//! # Structure (planned)
//!
//! ```text
//! benches/
//! ├── benchmark.rs          ← this file (entry point)
//! ├── edit.rs               ← edit-distance benchmarks
//! ├── token.rs              ← token-based benchmarks
//! ├── sequence.rs           ← sequence-alignment benchmarks
//! ├── phonetic.rs           ← phonetic benchmarks
//! ├── compression.rs        ← compression-based benchmarks
//! └── data/
//!     ├── words_en.txt      ← English word list
//!     ├── names.txt         ← Name pairs for phonetic benchmarks
//!     └── sentences.txt     ← Full sentences for token-based benchmarks
//! ```

use criterion::{criterion_group, criterion_main, Criterion};

/// Placeholder benchmark — replaced as algorithms are implemented.
fn bench_placeholder(c: &mut Criterion) {
    c.bench_function("placeholder (no-op)", |b| {
        b.iter(|| {
            // This benchmark will be replaced once algorithms are implemented.
            // It exists so `cargo bench` succeeds from day one.
            std::hint::black_box(42_u64)
        })
    });
}

criterion_group!(benches, bench_placeholder);
criterion_main!(benches);
