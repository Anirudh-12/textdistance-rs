# Module Layout

## Crate structure

```
src/
├── lib.rs                    Entry point; declares modules; PyO3 module init
├── prelude.rs                Re-exports all core traits
├── traits.rs                 Algorithm, Distance, Similarity, Normalized*
└── algorithms/
    ├── mod.rs                Re-exports all algorithm families
    ├── edit/
    │   └── mod.rs            Edit-distance family stub
    ├── token/
    │   └── mod.rs            Token-based family stub
    ├── sequence/
    │   └── mod.rs            Sequence-alignment family stub
    ├── phonetic/
    │   └── mod.rs            Phonetic family stub
    └── compression/
        └── mod.rs            Compression-based family stub
```

## Adding a new algorithm

### 1 — Create the implementation file

```
src/algorithms/<family>/<algorithm>.rs
```

### 2 — Implement the algorithm

```rust
use crate::prelude::*;

pub struct MyAlgorithm {
    // configuration fields
}

impl Algorithm for MyAlgorithm {}

impl Distance<str> for MyAlgorithm {
    type Output = usize;

    fn distance(&self, a: &str, b: &str) -> Self::Output {
        todo!()
    }
}

impl NormalizedSimilarity<str> for MyAlgorithm {
    fn normalized_similarity(&self, a: &str, b: &str) -> f64 {
        todo!()
    }
    // NormalizedDistance is derived automatically via the blanket impl
}
```

### 3 — Expose from the family module

In `src/algorithms/<family>/mod.rs`:

```rust
pub mod my_algorithm;
pub use my_algorithm::MyAlgorithm;
```

### 4 — Register with PyO3 (optional)

In `src/lib.rs` inside `fn _textdistance`:

```rust
m.add_class::<crate::algorithms::edit::MyAlgorithm>()?;
```

### 5 — Re-export in Python

In `python/textdistance/__init__.py`:

```python
__all__ = [..., "MyAlgorithm"]
```

### 6 — Copy upstream tests

```bash
cp upstream/tests/test_my_algorithm.py tests/original/
```

### 7 — Write Rust integration tests

```
tests/rust/<family>/<algorithm>_test.rs
```

### 8 — Update `docs/roadmap.md`
