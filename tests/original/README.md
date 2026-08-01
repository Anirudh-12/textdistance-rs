# Original Upstream Tests

This directory will contain the original test suite from the upstream Python
`textdistance` library — copied **verbatim** (or with minimal adaptation to
run under `pytest`) — as required by the **PORT MORTEM 2026** hackathon's
behavioral-equivalence requirements.

## Why verbatim?

Port Mortem evaluates ports not only on performance but on **exact behavioral
parity** with the original implementation. The canonical way to demonstrate
this is to run the upstream test suite unchanged against the Rust port's Python
bindings and show every test passing.

Copying tests verbatim (rather than rewriting them) also makes it clear exactly
which behaviors are being claimed as equivalent, and makes regressions obvious.

## When to populate this directory

Copy tests from the upstream repository at the point when:

1. The first algorithm implementation in `src/algorithms/` is complete.
2. The Python extension (`maturin develop`) successfully imports that algorithm.
3. You want to demonstrate behavioral equivalence for that algorithm.

**Do not copy tests for algorithms that have not yet been implemented.**

## Source

Upstream repository: https://github.com/life4/textdistance

At the time of copying each test file, record:

| File | Upstream commit SHA | Date copied |
|------|--------------------:|-------------|
| _(none yet)_ | — | — |

## Running the original tests

```bash
# Install the package and test dependencies
maturin develop
pip install pytest

# Run all original tests
pytest tests/original/ -v
```
