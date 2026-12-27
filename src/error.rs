//! Why a token stream could not be written or read.

/// Returned instead of a panic or silently wrong bytes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Lz77Error {
    /// A reference has distance 0 or points before the start of the output.
    BadDistance,
    /// A length or distance does not fit the serialized format.
    TooWide,
    /// The decoded output would be longer than the limit.
    TooLong,
    /// The decoded bytes differ from the expected ones.
    Mismatch,
}

impl std::fmt::Display for Lz77Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::BadDistance => "reference distance is 0 or before the start",
            Self::TooWide => "length or distance does not fit the format",
            Self::TooLong => "decoded output exceeds the limit",
            Self::Mismatch => "decoded bytes differ from the expected ones",
        })
    }
}

impl std::error::Error for Lz77Error {}
