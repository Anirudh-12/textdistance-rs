# Python Compatibility Tests

Python-level compatibility tests for the `textdistance` Python extension.

These tests verify that the Python API surface matches the upstream
`life4/textdistance` library's API contracts (argument signatures, return
types, edge-case handling) without necessarily being verbatim copies of the
upstream test suite.

Verbatim upstream tests live in `tests/original/`.

## Running

```bash
maturin develop
pip install pytest
pytest tests/python/ -v
```
