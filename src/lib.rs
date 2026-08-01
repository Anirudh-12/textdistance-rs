//! `textdistance` — High-performance Rust port of the Python `textdistance` library.
//!
//! # Architecture
//!
//! The crate is organised into three layers:
//!
//! 1. **`traits`** — Core algorithmic traits (`Distance`, `Similarity`, etc.)
//!    that every algorithm must implement. Import these via [`prelude`].
//!
//! 2. **`algorithms`** — Concrete algorithm implementations grouped by family:
//!    - `edit`        — Edit-distance algorithms (Levenshtein, Jaro, etc.)
//!    - `token`       — Token-set algorithms (Jaccard, Cosine, Overlap, etc.)
//!    - `sequence`    — Sequence-alignment algorithms (LCS, Smith-Waterman, etc.)
//!    - `phonetic`    — Phonetic algorithms (Soundex, Metaphone, etc.)
//!    - `compression` — Compression-based algorithms (NCD, etc.)
//!
//! 3. **`python`** — Optional PyO3 bindings (enabled by the `python` feature).
//!    The bindings are thin wrappers around the Rust implementations and are
//!    kept separate so the pure-Rust library has zero Python overhead.
//!
//! # Feature Flags
//!
//! | Feature   | Default | Description                                      |
//! |-----------|---------|--------------------------------------------------|
//! | `python`  | ✓       | Compiles PyO3 bindings into a Python extension.  |
//! | `simd`    |         | Enables SIMD-accelerated algorithm variants.     |
//! | `nightly` |         | Enables nightly-only Rust features.              |
//!
//! # Quick Start (Rust)
//!
//! ```rust
//! use textdistance::prelude::*;
//! // algorithms will be available here once implemented
//! ```

pub mod algorithms;
pub mod prelude;
pub mod traits;

// ============================================================
// Python extension module (feature-gated)
// ============================================================

/// PyO3 module initialiser.
///
/// This function is called by the Python interpreter when `import textdistance`
/// (or `from textdistance import ...`) is executed.
///
/// The module name **must** match `module-name` in `pyproject.toml`:
///     `textdistance._textdistance`
///
/// User-facing imports are re-exported through
/// `python/textdistance/__init__.py`.
#[cfg(feature = "python")]
use pyo3::prelude::*;

#[cfg(feature = "python")]
#[pymodule]
fn _textdistance(m: &Bound<'_, PyModule>) -> PyResult<()> {
    // Version constant — kept in sync with Cargo.toml via env! macro so
    // there is a single source of truth.
    m.add("__version__", env!("CARGO_PKG_VERSION"))?;
    m.add("__author__", "PORT MORTEM 2026 Contributors")?;
    m.add(
        "__doc__",
        "High-performance Rust port of the Python textdistance library.",
    )?;

    // TODO: register algorithm classes here as they are implemented.
    // Example (once Levenshtein is implemented):
    //   m.add_class::<crate::algorithms::edit::levenshtein::Levenshtein>()?;

    Ok(())
}
