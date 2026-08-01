# Roadmap

Tracks porting progress, parity with the Python library, and optimisation milestones.

## Overall progress

| Category | Total | Done | In progress | Not started |
|----------|-------|------|-------------|-------------|
| Edit-based | 9 | 0 | 0 | 9 |
| Token-based | 7 | 0 | 0 | 7 |
| Sequence-based | 3 | 0 | 0 | 3 |
| Phonetic | 5 | 0 | 0 | 5 |
| Compression | 8 | 0 | 0 | 8 |
| **Total** | **32** | **0** | **0** | **32** |

---

## Phase 0 — Project setup ✅

- [x] Repository initialised
- [x] Cargo.toml + pyproject.toml
- [x] Feature flags (`python`, `simd`, `nightly`)
- [x] PyO3 module compiles and imports successfully
- [x] CI: fmt, clippy, check --all-targets, test, doc, maturin
- [x] GitHub Actions (Ubuntu, Windows, macOS)
- [x] Issue templates + PR template
- [x] Documentation skeleton

---

## Phase 1 — Edit-distance algorithms 🔜

Target: complete the most commonly used edit-distance algorithms with full
upstream test parity.

- [ ] Hamming distance
- [ ] Levenshtein distance (classic DP, O(n·m) space)
- [ ] Levenshtein (optimised, O(min(n,m)) space)
- [ ] Damerau-Levenshtein
- [ ] Jaro
- [ ] Jaro-Winkler
- [ ] Python bindings for all of the above
- [ ] Upstream tests copied and passing
- [ ] Criterion benchmarks

---

## Phase 2 — Token-based algorithms 🔜

- [ ] Jaccard index
- [ ] Sørensen-Dice
- [ ] Overlap
- [ ] Cosine similarity
- [ ] Tversky
- [ ] Bag distance

---

## Phase 3 — Sequence-based algorithms 🔜

- [ ] LCS distance
- [ ] Longest common substring
- [ ] Ratcliff/Obershelp

---

## Phase 4 — Phonetic algorithms 🔜

- [ ] Soundex
- [ ] Metaphone
- [ ] NYSIIS
- [ ] Caverphone

---

## Phase 5 — Compression algorithms 🔜

- [ ] NCD (zlib)
- [ ] NCD (BZ2)
- [ ] NCD (LZMA)

---

## Phase 6 — Optimisations 🔜

- [ ] SIMD-accelerated Levenshtein (`simd` feature)
- [ ] Parallelised batch API
- [ ] Memory-pooled matrix allocations
- [ ] Profile-guided optimisation (PGO)

---

## Parity tracking

Once an algorithm reaches 🟢 Complete:

1. Note the upstream commit SHA used to validate behaviour.
2. Record any known intentional deviations (e.g., Unicode normalisation).
3. Add a row to the table in `docs/algorithms.md`.
