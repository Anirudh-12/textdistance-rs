//! Prelude — convenience re-exports for algorithm implementors and users.
//!
//! Import everything at once:
//!
//! ```rust
//! use textdistance::prelude::*;
//! ```
//!
//! This re-exports all traits so algorithm implementations only need a single
//! `use` statement rather than a long list of individual trait paths.

pub use crate::traits::{
    Algorithm, Distance, NormalizedDistance, NormalizedSimilarity, Similarity,
};
