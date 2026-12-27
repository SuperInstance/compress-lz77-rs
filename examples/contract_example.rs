// Compile-verified copy of the CONTRACT.md example.
fn main() {
    use compress_lz77_rs::{decode, encode};
    let data = b"abcabcabcabc";
    let tokens = encode::encode(data, 64, 3, 18);
    assert_eq!(decode::decode(&tokens).unwrap(), data);
    assert!(tokens.len() < data.len());
}
