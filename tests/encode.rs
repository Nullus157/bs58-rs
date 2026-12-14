mod cases;

const FILLER: [u8; 512] = [b'~'; 512];

#[test]
fn test_encode() {
    for &(val, s) in cases::TEST_CASES.iter() {
        assert_eq!(s, bs58::encode(val).into_string());

        assert_eq!(s.as_bytes(), &*bs58::encode(val).into_vec());

        {
            let mut bytes = FILLER;
            assert_eq!(Ok(s.len()), bs58::encode(val).onto(&mut bytes[..]));
            assert_eq!(s.as_bytes(), &bytes[..s.len()]);
            assert_eq!(&FILLER[s.len()..], &bytes[s.len()..]);
        }

        {
            let mut bytes = FILLER;
            if !s.is_empty() {
                bytes[(s.len() - 1)..=s.len()].copy_from_slice("Ę".as_bytes());
            }
            let string = core::str::from_utf8_mut(&mut bytes[..]).unwrap();
            assert_eq!(Ok(s.len()), bs58::encode(val).onto(string));
            assert_eq!(s.as_bytes(), &bytes[..s.len()]);
            if !s.is_empty() {
                assert_eq!(0, bytes[s.len()]);
            }
            assert_eq!(&FILLER[(s.len() + 1)..], &bytes[(s.len() + 1)..]);
        }

        const PREFIX: &[u8] = &[0, 1, 2];

        {
            let mut vec = PREFIX.to_vec();
            assert_eq!(Ok(s.len()), bs58::encode(val).onto(&mut vec));
            assert_eq!((PREFIX, s.as_bytes()), vec.split_at(3));
        }

        #[cfg(feature = "smallvec")]
        {
            let mut vec = smallvec::SmallVec::<[u8; 36]>::from(PREFIX);
            assert_eq!(Ok(s.len()), bs58::encode(val).onto(&mut vec));
            assert_eq!((PREFIX, s.as_bytes()), vec.split_at(3));
        }

        #[cfg(feature = "tinyvec")]
        {
            {
                let mut vec = tinyvec::ArrayVec::<[u8; 36]>::from_iter(PREFIX.iter().copied());
                let res = bs58::encode(val).onto(&mut vec);
                if PREFIX.len() + s.len() <= vec.capacity() {
                    assert_eq!(Ok(s.len()), res);
                    assert_eq!((PREFIX, s.as_bytes()), vec.split_at(3));
                } else {
                    assert_eq!(Err(bs58::encode::Error::BufferTooSmall), res);
                }
            }

            {
                let mut array = [0; 36];
                array[..PREFIX.len()].copy_from_slice(PREFIX);
                let mut vec = tinyvec::SliceVec::from_slice_len(&mut array, PREFIX.len());
                let res = bs58::encode(val).onto(&mut vec);
                if PREFIX.len() + s.len() <= vec.capacity() {
                    assert_eq!(Ok(s.len()), res);
                    assert_eq!((PREFIX, s.as_bytes()), vec.split_at(3));
                } else {
                    assert_eq!(Err(bs58::encode::Error::BufferTooSmall), res);
                }
            }

            {
                let mut vec = tinyvec::TinyVec::<[u8; 36]>::from(PREFIX);
                assert_eq!(Ok(s.len()), bs58::encode(val).onto(&mut vec));
                assert_eq!((PREFIX, s.as_bytes()), vec.split_at(3));
            }
        }
    }
}

#[test]
#[cfg(feature = "check")]
fn test_encode_check() {
    for &(val, s) in cases::CHECK_TEST_CASES.iter() {
        assert_eq!(s, bs58::encode(val).with_check().into_string());

        assert_eq!(s.as_bytes(), &*bs58::encode(val).with_check().into_vec());

        {
            let mut bytes = FILLER;
            assert_eq!(
                Ok(s.len()),
                bs58::encode(val).with_check().onto(&mut bytes[..])
            );
            assert_eq!(s.as_bytes(), &bytes[..s.len()]);
            assert_eq!(&FILLER[s.len()..], &bytes[s.len()..]);

            if !val.is_empty() {
                assert_eq!(
                    Ok(s.len()),
                    bs58::encode(&val[1..])
                        .with_check_version(val[0])
                        .onto(&mut bytes[..])
                );
                assert_eq!(s.as_bytes(), &bytes[..s.len()]);
                assert_eq!(&FILLER[s.len()..], &bytes[s.len()..]);
            }
        }

        {
            let mut bytes = FILLER;
            if !s.is_empty() {
                bytes[(s.len() - 1)..=s.len()].copy_from_slice("Ę".as_bytes());
            }
            let string = core::str::from_utf8_mut(&mut bytes[..]).unwrap();
            assert_eq!(Ok(s.len()), bs58::encode(val).with_check().onto(string));
            assert_eq!(s.as_bytes(), &bytes[..s.len()]);
            if !s.is_empty() {
                assert_eq!(0, bytes[s.len()]);
            }
            assert_eq!(&FILLER[(s.len() + 1)..], &bytes[(s.len() + 1)..]);
        }
    }
}

#[test]
fn append() {
    let mut buf = "hello world".to_string();
    bs58::encode(&[92]).onto(&mut buf).unwrap();
    assert_eq!("hello world2b", buf.as_str());
}

/// Verify that encode_into doesn’t try to write over provided buffer.
#[test]
fn test_buffer_too_small() {
    let mut output = [0u8; 256];
    for &(val, s) in cases::TEST_CASES.iter() {
        let expected_len = s.len();
        if expected_len > 0 {
            let res = bs58::encode(val).onto(&mut output[..(expected_len - 1)]);
            assert_eq!(Err(bs58::encode::Error::BufferTooSmall), res);
        }
        let res = bs58::encode(val).onto(&mut output[..expected_len]);
        assert_eq!(Ok(expected_len), res);
    }
}

/// Verify that encode_into doesn’t try to write over provided buffer.
#[test]
#[cfg(feature = "check")]
fn test_buffer_too_small_check() {
    let mut output = [0u8; 256];
    for &(val, s) in cases::CHECK_TEST_CASES.iter() {
        let expected_len = s.len();
        if expected_len > 0 {
            let res = bs58::encode(val)
                .with_check()
                .onto(&mut output[..(expected_len - 1)]);
            assert_eq!(Err(bs58::encode::Error::BufferTooSmall), res);
        }
        let res = bs58::encode(val)
            .with_check()
            .onto(&mut output[..expected_len]);
        assert_eq!(Ok(expected_len), res);
    }
}

/// Stress test encoding by trying to encode increasingly long buffers.
#[test]
fn encode_stress_test() {
    let input = b"\xff".repeat(512);
    for len in 0..=input.len() {
        bs58::encode(&input[..len]).into_string();
        #[cfg(feature = "check")]
        bs58::encode(&input[..len]).with_check().into_string();
        #[cfg(feature = "check")]
        bs58::encode(&input[..len])
            .with_check_version(255)
            .into_string();
    }
}

/// Deterministic bytes for the inputs that are too long to write out.
fn pseudo_random_bytes(len: usize, seed: u64) -> Vec<u8> {
    let mut state = seed;
    (0..len)
        .map(|_| {
            state = state
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1_442_695_040_888_963_407);
            (state >> 56) as u8
        })
        .collect()
}

/// Encode through `onto` with a fixed buffer, which converts one input byte at a time.
fn encode_onto_slice(input: &[u8], alpha: &bs58::Alphabet) -> Vec<u8> {
    let mut output = vec![0; input.len() * 2];
    let len = bs58::encode(input)
        .with_alphabet(alpha)
        .onto(&mut output[..])
        .unwrap();
    output.truncate(len);
    output
}

/// `into_string` and `into_vec` convert several input bytes at a time. Verify that they agree
/// with `onto` and with another implementation.
#[test]
fn test_encode_owned_matches_onto() {
    use base58::ToBase58;

    let lengths = (0..=300).chain([511, 512, 513, 1023, 1024, 1025, 4096]);
    for len in lengths {
        let zero_counts: &[usize] = if len > 300 {
            &[0, 3]
        } else {
            &[0, 1, 2, 3, 4, 5, len / 2]
        };
        for base in [
            pseudo_random_bytes(len, len as u64),
            vec![0xff; len],
            vec![0; len],
        ] {
            for &zeros in zero_counts {
                let mut input = base.clone();
                input[..zeros.min(len)].fill(0);

                let expected = encode_onto_slice(&input, bs58::Alphabet::DEFAULT);
                assert_eq!(
                    expected,
                    bs58::encode(&input).into_vec(),
                    "len={len} zeros={zeros}"
                );
                assert_eq!(expected, bs58::encode(&input).into_string().into_bytes());
                assert_eq!(expected, input.to_base58().into_bytes());
                assert_eq!(input, bs58::decode(&expected).into_vec().unwrap());
            }
        }
    }
}

/// Verify the owned outputs for another alphabet, and for a checksum.
#[test]
fn test_encode_owned_alphabet_and_check() {
    for len in [0, 7, 8, 9, 32, 64, 65, 300, 1024] {
        let input = pseudo_random_bytes(len, 58);

        let expected = encode_onto_slice(&input, bs58::Alphabet::RIPPLE);
        let encode = || bs58::encode(&input).with_alphabet(bs58::Alphabet::RIPPLE);
        assert_eq!(expected, encode().into_vec(), "len={len}");
        assert_eq!(expected, encode().into_string().into_bytes());

        #[cfg(feature = "check")]
        {
            let mut expected = vec![0; (len + 4) * 2];
            let written = bs58::encode(&input)
                .with_check()
                .onto(&mut expected[..])
                .unwrap();
            expected.truncate(written);
            assert_eq!(expected, bs58::encode(&input).with_check().into_vec());
            assert_eq!(
                input,
                bs58::decode(&expected).with_check(None).into_vec().unwrap()
            );
        }
    }
}
