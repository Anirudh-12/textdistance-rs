# textdistance-rs

> **PORT MORTEM 2026** — A high-performance Rust port of the Python
> [`life4/textdistance`](https://github.com/life4/textdistance) library,
> with Python bindings via [PyO3](https://pyo3.rs) + [maturin](https://maturin.rs).

[![CI](https://github.com/akshatmittal61/textdistance-rs/actions/workflows/ci.yml/badge.svg)](https://github.com/akshatmittal61/textdistance-rs/actions/workflows/ci.yml)
[![License: MIT](https://img.shields.io/badge/License-MIT-yellow.svg)](LICENSE)
[![Rust](https://img.shields.io/badge/Rust-stable-orange)](rust-toolchain.toml)
[![Python](https://img.shields.io/badge/Python-≥3.10-blue)](pyproject.toml)

---

## Description

`textdistance-rs` is a **Rust reimplementation** of the popular Python
[`textdistance`](https://github.com/life4/textdistance) library. It provides:

- **Identical Python API** — a drop-in replacement for `import textdistance`.
- **High performance** — Rust implementations typically run 5–20× faster than
  the CPython equivalents.
- **Pure Rust library** — usable directly from Rust without any Python dependency.
- **Behavioral equivalence** — every algorithm is tested against the original
  Python implementation's test suite.

The library supports 30+ text-distance algorithms across five families:
edit-based, token-based, sequence-based, phonetic, and compression-based.

---

## Motivation

The Python `textdistance` library is a comprehensive and well-designed package,
but pure-Python implementations have significant throughput limitations when
processing millions of string pairs. This port delivers the same API surface
with Rust-level performance, enabling usage in data pipelines, search engines,
and NLP preprocessing at scale.

---

## PORT MORTEM 2026 Hackathon

This repository is a **PORT MORTEM 2026** submission.

Port Mortem is a hackathon where participants port well-known libraries from
one language to another, evaluated on:

1. **Behavioral equivalence** — the port must pass the original test suite.
2. **Performance** — the port should be faster than the original.
3. **Code quality** — idiomatic, well-documented, maintainable code.
4. **API compatibility** — users should be able to switch with minimal changes.

**Upstream repository:** https://github.com/life4/textdistance  
**See also:** [`UPSTREAM.md`](UPSTREAM.md) for detailed provenance and porting strategy.

---

## Current status

> ⚠️ **This project is in initial setup phase.** No algorithms have been
> implemented yet. The repository skeleton, build system, CI, and Python
> extension infrastructure are complete and functional.

See [`docs/roadmap.md`](docs/roadmap.md) for the full implementation roadmap.

| Phase | Status |
|-------|--------|
| Project setup | ✅ Complete |
| Edit-based algorithms | ⬜ Not started |
| Token-based algorithms | ⬜ Not started |
| Sequence-based algorithms | ⬜ Not started |
| Phonetic algorithms | ⬜ Not started |
| Compression algorithms | ⬜ Not started |

---

## Planned algorithms

### Edit-based
Hamming · Levenshtein · Damerau-Levenshtein · Jaro · Jaro-Winkler · Needleman-Wunsch · Gotoh · Smith-Waterman · Strcmp95

### Token-based
Jaccard · Sørensen-Dice · Tversky · Overlap · Cosine · Bag · Entropy

### Sequence-based
LCS · Longest common substring · Ratcliff/Obershelp

### Phonetic
Soundex · Metaphone · Double Metaphone · NYSIIS · Caverphone · MRA

### Compression-based
NCD (zlib · BZ2 · LZMA · LZ4 · Zstd) · RLE · BWT-RLE

---

## Build instructions

### Prerequisites

- [Rust stable](https://rustup.rs) — see `rust-toolchain.toml` for exact version
- Python ≥ 3.10
- [maturin](https://maturin.rs) ≥ 1.7

### Building the Rust library

```bash
# Check (no output files)
cargo check

# Build
cargo build

# Test
cargo test

# Documentation
cargo doc --no-deps --open
```

### Building the Python extension

```bash
# Create and activate a virtual environment
python -m venv .venv
source .venv/bin/activate      # Windows: .venv\Scripts\activate

# Install maturin
pip install "maturin>=1.7,<2.0"

# Build and install in development mode
maturin develop --features python

# Verify
python -c "import textdistance; print(textdistance.__version__)"
```

### Python installation (once published)

```bash
pip install textdistance-rs
```

---

## Usage

### Python

```python
# Once algorithms are implemented:
import textdistance

lev = textdistance.Levenshtein()
print(lev.distance("hello", "hallo"))          # → 1
print(lev.normalized_similarity("hello", "hallo"))  # → 0.8
```

### Rust

```rust
use textdistance::prelude::*;

// Once algorithms are implemented:
// let lev = textdistance::algorithms::edit::Levenshtein::default();
// let dist = lev.distance("hello", "hallo");
```

---

## Benchmarks

> Benchmarks will be populated once algorithms are implemented.

Criterion benchmark results will appear here. Run locally with:

```bash
cargo bench
# HTML report: target/criterion/report/index.html
```

---

## Testing strategy

| Test suite | Location | Purpose |
|------------|----------|---------|
| Rust unit tests | `src/**/*.rs` (`#[test]`) | Fast, in-process algorithm correctness |
| Rust integration tests | `tests/rust/` | Cross-module integration |
| Python compatibility | `tests/python/` | Python API surface verification |
| Upstream tests (verbatim) | `tests/original/` | Behavioral equivalence with upstream |

See [`tests/original/README.md`](tests/original/README.md) for the upstream test policy.

---

## Architecture

See [`docs/architecture.md`](docs/architecture.md) for a detailed architecture
overview, layer diagram, and design decisions.

---

## Contributing

See [`docs/CONTRIBUTING.md`](docs/CONTRIBUTING.md).

---

## License

MIT — see [LICENSE](LICENSE).

The upstream `textdistance` Python library is also MIT-licensed.
See [UPSTREAM.md](UPSTREAM.md) for full provenance information.
