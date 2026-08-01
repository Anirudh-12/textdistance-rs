# Benchmark Corpora

This directory stores text corpora used as input data for Criterion benchmarks.

## Planned files

| File | Description |
|------|-------------|
| `words_en.txt` | English word list (e.g., from SCOWL or Unix `/usr/share/dict/words`) |
| `names.txt` | Name pairs for phonetic algorithm benchmarks |
| `sentences.txt` | Short sentences for token-based similarity benchmarks |
| `dna_sequences.txt` | DNA sequences for sequence-alignment benchmarks |

## Notes

- Keep files small enough to be version-controlled (< 1 MB each).
- For larger corpora, document download instructions here and add the files
  to `.gitignore`.
- Benchmarks should read from these files at runtime rather than embedding
  strings in source code, so inputs can be adjusted without recompilation.
