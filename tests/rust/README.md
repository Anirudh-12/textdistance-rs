# Rust Integration Tests

Rust integration tests for `textdistance-rs`.

These tests live in `tests/rust/` and are compiled by Cargo as integration
tests (distinct from `#[test]` unit tests inside `src/`).

## Structure (planned)

```
tests/rust/
├── mod.rs          ← this file, declares test modules
├── traits_test.rs  ← tests for core trait contracts
├── edit/           ← integration tests per algorithm family
│   └── ...
├── token/
├── sequence/
├── phonetic/
└── compression/
```

## Running

```bash
cargo test
```
