# Changelog

## 0.2.0

- `serialize_tokens` silently cut off large lengths and distances; it now returns an error.
- A minimum match of 0 looped forever; it now counts as 1.
- `decode` panicked on a bad distance; it returns `Lz77Error`, and output is limited (256 MiB, or `decode_with_limit`).
- `deserialize_tokens` rejects unknown header bytes. `Token::reference` returns `None` for distance 0.
- Lazy matching no longer copies the input at every step.
- Licence is MIT.
