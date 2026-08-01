# Contributing to textdistance-rs

Thank you for helping port `life4/textdistance` to Rust!

## Prerequisites

| Tool | Minimum version | Install |
|------|----------------|---------|
| Rust (stable) | see `rust-toolchain.toml` | https://rustup.rs |
| Python | 3.10 | https://python.org |
| maturin | 1.7 | `pip install maturin` |

## Development setup

```bash
# Clone the repository
git clone https://github.com/akshatmittal61/textdistance-rs
cd textdistance-rs

# Create a Python virtual environment
python -m venv .venv
source .venv/bin/activate  # Windows: .venv\Scripts\activate

# Install maturin
pip install "maturin>=1.7,<2.0"

# Build and install the extension in development mode
maturin develop --features python

# Verify the installation
python -c "import textdistance; print(textdistance.__version__)"
```

## Running checks

```bash
cargo fmt --all              # auto-format
cargo clippy --all-targets --all-features -- -D warnings
cargo check --all-targets --all-features
cargo test --all-features
cargo doc --no-deps --all-features
```

## Adding an algorithm

See `docs/modules.md` for the step-by-step guide.

## Pull request process

1. Open an issue first (unless fixing an obvious bug).
2. Fork the repository and create a feature branch.
3. Implement the algorithm following the conventions in `docs/modules.md`.
4. Copy the relevant upstream Python tests into `tests/original/`.
5. Ensure all CI checks pass locally before opening a PR.
6. Fill in the PR template completely.
7. Update `docs/roadmap.md`.

## Code style

- Format with `rustfmt` (configuration in `rustfmt.toml` if present).
- No `clippy` warnings.
- Every public item must have a `///` doc comment.
- Prefer `#[inline]` on hot-path functions.
- Prefer const generics over runtime parameters where applicable.

## Behavioral equivalence requirement

This is the most important constraint:

> **Every algorithm must produce identical results to the upstream Python
> `textdistance` library for the same inputs.**

If the upstream library has a bug, document it and match the buggy behaviour
until the upstream fixes it (then fix both simultaneously with a version bump).
