//! Core traits for all text-distance algorithms.
//!
//! Every algorithm in `textdistance-rs` implements at least one trait defined
//! here. The trait hierarchy is inspired by the Python `textdistance` library's
//! class hierarchy but expressed idiomatically in Rust.
//!
//! # Trait Hierarchy
//!
//! ```text
//! Algorithm
//! ├── Distance              — raw distance between two sequences
//! ├── Similarity            — raw similarity between two sequences
//! ├── NormalizedDistance    — distance normalised to [0.0, 1.0]
//! └── NormalizedSimilarity  — similarity normalised to [0.0, 1.0]
//! ```
//!
//! All traits are generic over the sequence element type `T` so they work
//! for `&str`, `&[u8]`, `Vec<char>`, token iterators, etc.

// ============================================================
// Algorithm marker trait
// ============================================================

/// Marker trait shared by all text-distance algorithm implementations.
///
/// Implementing this trait signals that a type is a textdistance algorithm.
/// It provides no methods of its own — it exists to enable blanket impls and
/// trait-object collections.
pub trait Algorithm {}

// ============================================================
// Distance
// ============================================================

/// Compute a raw (unnormalised) distance between two sequences.
///
/// Larger values indicate greater dissimilarity. The exact range and unit
/// depend on the algorithm (e.g., Levenshtein returns the number of edits).
///
/// # Implementing
///
/// Types implementing this trait should also implement [`Algorithm`].
///
/// # Example
///
/// ```rust
/// use textdistance::traits::Distance;
///
/// struct AlwaysZero;
/// impl Distance<str> for AlwaysZero {
///     type Output = usize;
///     fn distance(&self, a: &str, b: &str) -> Self::Output { 0 }
/// }
/// ```
pub trait Distance<Seq: ?Sized> {
    /// The type returned by [`distance`](Distance::distance).
    type Output;

    /// Returns the distance between sequences `a` and `b`.
    fn distance(&self, a: &Seq, b: &Seq) -> Self::Output;
}

// ============================================================
// Similarity
// ============================================================

/// Compute a raw (unnormalised) similarity between two sequences.
///
/// Larger values indicate greater similarity. The exact range and unit depend
/// on the algorithm.
pub trait Similarity<Seq: ?Sized> {
    /// The type returned by [`similarity`](Similarity::similarity).
    type Output;

    /// Returns the similarity between sequences `a` and `b`.
    fn similarity(&self, a: &Seq, b: &Seq) -> Self::Output;
}

// ============================================================
// NormalizedDistance
// ============================================================

/// Compute a distance normalised to the range **[0.0, 1.0]**.
///
/// - `0.0` — the sequences are identical.
/// - `1.0` — the sequences are maximally different.
pub trait NormalizedDistance<Seq: ?Sized> {
    /// Returns the normalised distance between sequences `a` and `b`.
    ///
    /// # Panics
    ///
    /// Implementations **must not** panic. Degenerate inputs (e.g., two empty
    /// sequences) should return a well-defined value (typically `0.0`).
    fn normalized_distance(&self, a: &Seq, b: &Seq) -> f64;
}

// ============================================================
// NormalizedSimilarity
// ============================================================

/// Compute a similarity normalised to the range **[0.0, 1.0]**.
///
/// - `0.0` — the sequences are maximally different.
/// - `1.0` — the sequences are identical.
pub trait NormalizedSimilarity<Seq: ?Sized> {
    /// Returns the normalised similarity between sequences `a` and `b`.
    ///
    /// # Panics
    ///
    /// Implementations **must not** panic.
    fn normalized_similarity(&self, a: &Seq, b: &Seq) -> f64;
}

// ============================================================
// Blanket conversions
// ============================================================

/// Blanket impl: any algorithm with a [`NormalizedSimilarity`] impl can derive
/// a [`NormalizedDistance`] automatically via `1.0 - similarity`.
impl<T, Seq: ?Sized> NormalizedDistance<Seq> for T
where
    T: NormalizedSimilarity<Seq>,
{
    #[inline]
    fn normalized_distance(&self, a: &Seq, b: &Seq) -> f64 {
        1.0 - self.normalized_similarity(a, b)
    }
}
