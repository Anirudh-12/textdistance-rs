//! Algorithm sub-crates.
//!
//! Each submodule corresponds to a family of text-distance algorithms,
//! mirroring the organisation used in the upstream Python `textdistance`
//! library.
//!
//! | Submodule     | Examples                                        |
//! |---------------|-------------------------------------------------|
//! | [`edit`]      | Levenshtein, Damerau, Jaro, Jaro-Winkler, ...  |
//! | [`token`]     | Jaccard, Cosine, Overlap, Sorensen-Dice, ...   |
//! | [`sequence`]  | LCS, Smith-Waterman, Gotoh, ...                 |
//! | [`phonetic`]  | Soundex, Metaphone, Caverphone, ...             |
//! | [`compression`] | NCD, LZMA, BZ2, ...                           |
//!
//! # Adding a New Algorithm
//!
//! 1. Choose the appropriate submodule (or create a new one).
//! 2. Create `src/algorithms/<family>/<algorithm_name>.rs`.
//! 3. Implement [`crate::traits::Algorithm`] and the relevant distance/
//!    similarity traits.
//! 4. Re-export from `src/algorithms/<family>/mod.rs`.
//! 5. Add a `[[bench]]` entry or extend the existing benchmark.
//! 6. Copy the corresponding Python tests into `tests/original/`.

pub mod compression;
pub mod edit;
pub mod phonetic;
pub mod sequence;
pub mod token;
