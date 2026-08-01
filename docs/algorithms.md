# Algorithm Catalogue

Complete list of algorithms from the upstream `life4/textdistance` Python library,
with porting status tracked here.

## Edit-based algorithms

| Algorithm | Upstream class | Status | Notes |
|-----------|---------------|--------|-------|
| Hamming | `Hamming` | ⬜ Not started | |
| Levenshtein | `Levenshtein` | ⬜ Not started | |
| Damerau-Levenshtein | `DamerauLevenshtein` | ⬜ Not started | |
| Jaro | `JaroWinkler` (mode=Jaro) | ⬜ Not started | |
| Jaro-Winkler | `JaroWinkler` | ⬜ Not started | |
| Strcmp95 | `StrCmp95` | ⬜ Not started | |
| Needleman-Wunsch | `NeedlemanWunsch` | ⬜ Not started | |
| Gotoh | `Gotoh` | ⬜ Not started | |
| Smith-Waterman | `SmithWaterman` | ⬜ Not started | |

## Token-based algorithms

| Algorithm | Upstream class | Status | Notes |
|-----------|---------------|--------|-------|
| Jaccard index | `Jaccard` | ⬜ Not started | |
| Sørensen-Dice | `Sorensen` | ⬜ Not started | |
| Tversky index | `Tversky` | ⬜ Not started | |
| Overlap | `Overlap` | ⬜ Not started | |
| Cosine similarity | `Cosine` | ⬜ Not started | |
| Bag distance | `Bag` | ⬜ Not started | |
| Entropy-based distance | `EntropyNCD` | ⬜ Not started | |

## Sequence-based algorithms

| Algorithm | Upstream class | Status | Notes |
|-----------|---------------|--------|-------|
| LCS distance | `LCSSeq` | ⬜ Not started | |
| Longest common substring | `LCSStr` | ⬜ Not started | |
| Ratcliff/Obershelp | `RatcliffObershelp` | ⬜ Not started | |

## Phonetic algorithms

| Algorithm | Upstream class | Status | Notes |
|-----------|---------------|--------|-------|
| Soundex | `Soundex` | ⬜ Not started | |
| Metaphone | `Metaphone` | ⬜ Not started | |
| NYSIIS | `NYSIIS` | ⬜ Not started | |
| Caverphone | `Caverphone` | ⬜ Not started | |
| MRA | `MRA` | ⬜ Not started | |

## Compression-based algorithms

| Algorithm | Upstream class | Status | Notes |
|-----------|---------------|--------|-------|
| NCD (zlib) | `ZLIBNCD` | ⬜ Not started | |
| NCD (BZ2) | `BZ2NCD` | ⬜ Not started | |
| NCD (LZMA) | `LZMANCD` | ⬜ Not started | |
| ArithNCD | `ArithNCD` | ⬜ Not started | |
| RLENCD | `RLENCD` | ⬜ Not started | |
| BWTRLENCD | `BWTRLENCD` | ⬜ Not started | |
| SqrtNCD | `SqrtNCD` | ⬜ Not started | |
| EntropyNCD | `EntropyNCD` | ⬜ Not started | |

---

## Status legend

| Symbol | Meaning |
|--------|---------|
| ⬜ Not started | Not yet implemented |
| 🟡 In progress | Implementation under way |
| 🟠 Partial | Implemented but not all edge cases pass |
| 🟢 Complete | All upstream tests pass |
| ⚡ Optimised | Complete + SIMD / additional optimisations |
