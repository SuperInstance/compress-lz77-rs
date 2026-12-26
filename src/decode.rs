//! LZ77 decoding from token streams.

use crate::error::Lz77Error;
use crate::token::Token;

/// Output limit used by [`decode`]: 256 MiB.
pub const DEFAULT_LIMIT: usize = 256 << 20;

/// Decode a token stream back into the original byte data, up to
/// [`DEFAULT_LIMIT`] bytes.
///
/// Supports self-overlapping references (e.g., a reference with length > distance
/// that produces runs like `AAAA`).
pub fn decode(tokens: &[Token]) -> Result<Vec<u8>, Lz77Error> {
    decode_with_limit(tokens, DEFAULT_LIMIT)
}

/// Decode, failing if the output would be longer than `limit` bytes.
pub fn decode_with_limit(tokens: &[Token], limit: usize) -> Result<Vec<u8>, Lz77Error> {
    let mut output = Vec::new();

    for token in tokens {
        if token.output_length() > limit - output.len() {
            return Err(Lz77Error::TooLong);
        }
        match token {
            Token::Literal(b) => output.push(*b),
            Token::Reference { length, distance } => {
                if *distance == 0 || *distance > output.len() {
                    return Err(Lz77Error::BadDistance);
                }
                let start = output.len() - *distance;
                // Copy byte-by-byte to support self-overlapping references
                for i in 0..*length {
                    let byte = output[start + i];
                    output.push(byte);
                }
            }
        }
    }

    Ok(output)
}

/// Decode and check that the output matches the expected data.
pub fn decode_and_verify(tokens: &[Token], expected: &[u8]) -> Result<Vec<u8>, Lz77Error> {
    let output = decode(tokens)?;
    if output == expected {
        Ok(output)
    } else {
        Err(Lz77Error::Mismatch)
    }
}

/// Count the number of literal and reference tokens.
///
/// Returns `(literal_count, reference_count)`.
pub fn count_token_types(tokens: &[Token]) -> (usize, usize) {
    let literals = tokens.iter().filter(|t| t.is_literal()).count();
    (literals, tokens.len() - literals)
}

/// Calculate the total output length from a token stream without decoding.
pub fn output_length(tokens: &[Token]) -> usize {
    tokens
        .iter()
        .fold(0usize, |n, t| n.saturating_add(t.output_length()))
}
