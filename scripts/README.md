# Scripts

Utility scripts for development, benchmarking, and maintenance.

## Planned scripts

| Script | Purpose |
|--------|---------|
| `copy_upstream_tests.sh` | Copies upstream tests into `tests/original/` for a given commit SHA |
| `gen_benchmark_data.py` | Generates benchmark corpora in `benches/data/` |
| `check_parity.py` | Runs both Python and Rust implementations on the same inputs and diffs |
| `update_roadmap.py` | Scans test results and updates `docs/roadmap.md` status table |

Scripts should be self-documenting with a `--help` flag.
