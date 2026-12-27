#![forbid(unsafe_code)]
//! # compress-lz77-rs
//!
//! A pure-Rust LZ77 sliding window compression library.
//!
//! # Modules
//!
//! - [`window`] — Sliding window buffer for back-reference management.
//! - [`match_`] — Match finding with configurable search parameters.
//! - [`token`] — Length-distance token representation.
//! - [`encode`] — LZ77 encoding with optional lazy matching.
//! - [`decode`] — LZ77 decoding from token streams.
//!
//! # Quick Start
//!
//! ```
//! use compress_lz77_rs::{encode, decode};
//!
//! let data = b"abracadabra abracadabra";
//! let tokens = encode::encode(data, 4096, 3, 258);
//! let decoded = decode::decode(&tokens).unwrap();
//! assert_eq!(data.as_slice(), decoded.as_slice());
//! ```

#[cfg(doctest)]
#[doc = include_str!("../README.md")]
struct ReadmeDoctests;

pub mod decode;
pub mod encode;
pub mod error;
pub mod match_;
pub mod token;
pub mod window;

pub use error::Lz77Error;
pub use token::Token;

#[cfg(test)]
mod tests;
