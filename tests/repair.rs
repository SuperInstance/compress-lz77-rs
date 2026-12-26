use compress_lz77_rs::{decode, encode, token, Lz77Error, Token};

#[test]
fn what_cannot_be_stored_or_read_is_an_error() {
    for t in [(40000, 5), (3, 70000), (3, 0)] {
        let t = [Token::Reference {
            length: t.0,
            distance: t.1,
        }];
        assert!(token::serialize_tokens(&t).is_err());
    }
    assert_eq!(
        decode::decode(&[Token::Reference {
            length: 1,
            distance: 5
        }]),
        Err(Lz77Error::BadDistance)
    );
    let huge = [
        Token::Literal(0),
        Token::Reference {
            length: usize::MAX,
            distance: 1,
        },
    ];
    assert_eq!(decode::decode(&huge), Err(Lz77Error::TooLong));
    assert!(token::deserialize_tokens(&[0x05, 1]).is_none());
    assert!(encode::encode(b"abab", 8, 0, usize::MAX).len() <= 4);
}

/// Longest match by the plain definition.
fn longest(data: &[u8], pos: usize, window: usize, max: usize) -> usize {
    (pos.saturating_sub(window)..pos)
        .map(|s| {
            (0..max.min(data.len() - pos))
                .take_while(|&i| data[s + i] == data[pos + i])
                .count()
        })
        .max()
        .unwrap_or(0)
}

#[test]
fn greedy_takes_the_longest_match_and_round_trips() {
    let mut seed = 0x1234_5678_9abc_def1u64;
    let mut next = move || {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        seed
    };
    for _ in 0..2000 {
        let data: Vec<u8> = (0..next() % 60).map(|_| (next() % 3) as u8).collect();
        let (window, max) = ((next() % 20) as usize, 3 + (next() % 10) as usize);
        let greedy = encode::encode(&data, window, 3, max);
        let mut pos = 0;
        for t in &greedy {
            let want = longest(&data, pos, window, max);
            match t {
                Token::Literal(_) => assert!(want < 3),
                Token::Reference { length, .. } => assert_eq!(*length, want),
            }
            pos += t.output_length();
        }
        for tokens in [greedy, encode::encode_lazy(&data, window, 3, max)] {
            let bytes = token::serialize_tokens(&tokens).unwrap();
            let back = token::deserialize_tokens(&bytes).unwrap();
            assert_eq!(decode::decode(&back).unwrap(), data);
        }
    }
}
