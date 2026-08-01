# Architecture

> **textdistance-rs** — a high-performance Rust port of the Python
> `life4/textdistance` library, with Python bindings via PyO3 + maturin.

## Guiding principles

1. **Behavioral equivalence first** — every algorithm must produce identical
   results to the upstream Python implementation for the same inputs, including
   edge cases and degenerate inputs (empty strings, Unicode, etc.).

2. **Zero-cost abstractions** — algorithm implementations must not pay runtime
   costs for features they do not use. Trait dispatch is static (monomorphic)
   by default; dynamic dispatch (`dyn Trait`) is opt-in.

3. **Optional Python overhead** — all PyO3 code is gated behind the `python`
   feature flag. A downstream Rust crate can depend on `textdistance` without
   pulling in Python bindings.

4. **Progressive enhancement** — SIMD and nightly features are isolated behind
   feature flags and do not affect the default build.

---

## Layer diagram

```
┌─────────────────────────────────────────────────────────────────┐
│  Python consumers                                               │
│  import textdistance                                            │
└──────────────────────────────┬──────────────────────────────────┘
                               │ PyO3 bindings (feature = "python")
┌──────────────────────────────▼──────────────────────────────────┐
│  python/textdistance/__init__.py                                │
│  (re-exports from compiled extension _textdistance)             │
└──────────────────────────────┬──────────────────────────────────┘
                               │
┌──────────────────────────────▼──────────────────────────────────┐
│  src/lib.rs  #[pymodule] fn _textdistance(…)                   │
│  Registers algorithm classes, constants, utility functions       │
└──────────────────────────────┬──────────────────────────────────┘
                               │
┌──────────────────────────────▼──────────────────────────────────┐
│  src/algorithms/                                                │
│  ├── edit/          Levenshtein, Jaro, Hamming, …              │
│  ├── token/         Jaccard, Cosine, Dice, …                   │
│  ├── sequence/      LCS, Ratcliff, …                           │
│  ├── phonetic/      Soundex, Metaphone, …                      │
│  └── compression/   NCD variants                               │
└──────────────────────────────┬──────────────────────────────────┘
                               │ impl Distance / Similarity traits
┌──────────────────────────────▼──────────────────────────────────┐
│  src/traits.rs                                                  │
│  Algorithm, Distance, Similarity,                               │
│  NormalizedDistance, NormalizedSimilarity                       │
└─────────────────────────────────────────────────────────────────┘
```

---

## Key design decisions

### Trait hierarchy

The core traits mirror the Python `textdistance.base` module:

| Rust trait | Python equivalent |
|---|---|
| `Distance<Seq>` | `Base.distance()` |
| `Similarity<Seq>` | `Base.similarity()` |
| `NormalizedDistance<Seq>` | `Base.normalized_distance()` |
| `NormalizedSimilarity<Seq>` | `Base.normalized_similarity()` |

The blanket impl `NormalizedDistance for T: NormalizedSimilarity` avoids
duplicated `1.0 - x` code across every algorithm.

### Generic sequences

Traits are generic over `Seq: ?Sized` rather than hardcoded to `str`. This
allows the same trait impl to work for `str`, `[u8]`, `[char]`, or any custom
sequence type, without virtual dispatch.

### Feature flags

| Flag | Purpose |
|---|---|
| `python` (default) | Compiles PyO3 bindings |
| `simd` | Future SIMD intrinsics |
| `nightly` | Future nightly-only features |

### `Cargo.lock` policy

`Cargo.lock` is committed. This is intentional for reproducible CI builds.
See `UPSTREAM.md` for the full rationale.

### Release profile

`lto = true` + `codegen-units = 1` produce the most aggressively optimised
binary at the cost of longer compile times. This is appropriate for a
performance-focused library.
