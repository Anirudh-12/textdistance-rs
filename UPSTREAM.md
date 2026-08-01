# Upstream Provenance

This file records the provenance of the upstream `life4/textdistance` Python
library and documents the porting strategy for **PORT MORTEM 2026** reviewers.

## Upstream repository

| Field | Value |
|-------|-------|
| Repository | https://github.com/life4/textdistance |
| License | MIT |
| Language | Python |
| Author | [@life4](https://github.com/life4) |

## Upstream commit SHA

> **To be recorded** at the start of algorithm porting.
>
> When the first algorithm is ported, record the upstream commit SHA here
> so reviewers can verify behavioral equivalence against a known snapshot.

```
upstream_commit_sha = "TBD"
```

Command to find it:

```bash
git -C /path/to/upstream/textdistance log -1 --format="%H"
```

## License compatibility

The upstream library is MIT-licensed. This port is also MIT-licensed.
There is no license conflict. Attribution is preserved in this file and in
the LICENSE file.

## Porting strategy

### 1. Behavioral equivalence

Every algorithm must produce identical output to the upstream Python library
for all valid inputs, including:

- Empty strings
- Single-character strings
- Unicode text (multi-byte characters, normalization forms)
- Very long strings
- Strings with repeated characters
- Identical strings (distance = 0)
- Completely dissimilar strings (maximum distance)

Property-based testing with `proptest` is used to verify this for random inputs.

### 2. API compatibility

The Python API exposed by this crate aims to be a drop-in replacement for
the upstream library:

```python
# Upstream
from textdistance import Levenshtein
Levenshtein().distance("abc", "xyz")

# This port (target API — identical)
from textdistance import Levenshtein
Levenshtein().distance("abc", "xyz")
```

Method signatures, argument names, and return types must match.

### 3. Test preservation policy

Upstream tests are copied **verbatim** into `tests/original/` without
modification. If an upstream test fails against this port, that is a bug in
this port, not in the test.

The only permitted modification is the import path:

```python
# Original upstream import
import textdistance

# No change needed — the module name is the same.
```

### 4. Performance goals

The Rust port aims to be significantly faster than the Python implementation.
Targets (measured on Criterion benchmarks):

| Algorithm family | Target speedup |
|-----------------|---------------|
| Edit-based | ≥ 10× |
| Token-based | ≥ 5× |
| Sequence-based | ≥ 10× |
| Phonetic | ≥ 5× |
| Compression | ≥ 2× |

These are aspirational targets, not guarantees.

### 5. Known intentional deviations

None yet. Any future deviations from upstream behavior will be documented here
with a rationale.
