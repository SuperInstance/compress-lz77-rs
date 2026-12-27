# compress-lz77-rs

LZ77 sliding window compression library in Rust.

## Features

- Sliding window buffer with configurable size
- Brute-force and lazy match finding
- Length-distance token encoding/decoding
- Token serialization/deserialization (lengths to 32767, distances to 65535)
- Pure Rust, no external dependencies

This is LZ77 on its own with its own byte format: it is not DEFLATE or gzip. Match finding searches the whole window, so large windows are slow.

## Install

```sh
cargo add compress-lz77-rs
```

## Usage

```rust
use compress_lz77_rs::{decode, encode, token, Lz77Error};

fn main() -> Result<(), Lz77Error> {
    let data = b"abracadabra abracadabra";
    let tokens = encode::encode(data, 4096, 3, 258);
    let bytes = token::serialize_tokens(&tokens)?;
    let back = token::deserialize_tokens(&bytes).expect("just written");
    assert_eq!(decode::decode(&back)?, data);
    Ok(())
}
```

## Version history

See [CHANGELOG.md](CHANGELOG.md). Current release: see crates.io.

## Installation

```toml
[dependencies]
compress-lz77-rs = "0.2"
```

## Limitations

This is a 0.x research-grade crate: the API may change between minor versions, and it has not been independently audited. Where results are numerical, they are computed in floating point with tolerances, so validate against your own references before relying on them in production.

## Links

- API docs: https://docs.rs/compress-lz77-rs
- crates.io: https://crates.io/crates/compress-lz77-rs

## License

MIT
