//! Compression-based distance algorithms.
//!
//! This family estimates the information distance between two strings by
//! compressing them and examining how much extra space is needed to compress
//! one given the other (Normalised Compression Distance — NCD).
//!
//! ## Planned algorithms
//!
//! - [ ] NCD with DEFLATE / zlib
//! - [ ] NCD with BZ2
//! - [ ] NCD with LZMA
//! - [ ] NCD with LZ4
//! - [ ] NCD with Zstd
//! - [ ] RLE (Run-Length Encoding) distance
