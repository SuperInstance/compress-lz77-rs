use compress_lz77_rs::{decode, encode, token, Lz77Error};

fn main() -> Result<(), Lz77Error> {
    let data = b"abracadabra abracadabra";
    let tokens = encode::encode(data, 4096, 3, 258);
    let bytes = token::serialize_tokens(&tokens)?;
    let back = token::deserialize_tokens(&bytes).expect("just written");
    assert_eq!(decode::decode(&back)?, data);
    Ok(())
}
