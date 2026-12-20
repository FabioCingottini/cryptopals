use std::iter::zip;

static ERR_INVALID_PARAM_LENGTH: &str =
    "Invalid parameters: buffers must have same length to perform fixed XOR";

pub fn fixed_xor(buffer_1: &[u8], buffer_2: &[u8]) -> Result<Vec<u8>, &'static str> {
    if buffer_1.len() != buffer_2.len() {
        return Err(ERR_INVALID_PARAM_LENGTH);
    }

    let mut result: Vec<u8> = Vec::new();
    for (byte1, byte2) in zip(buffer_1, buffer_2) {
        result.push(byte1 ^ byte2)
    }

    Ok(result)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_cryptopals() {
        // 1c0111001f010100061a024b53535009181c
        let a = [
            0x1c, 0x01, 0x11, 0x00, 0x1f, 0x01, 0x01, 0x00, 0x06,
            0x1a, 0x02, 0x4b, 0x53, 0x53, 0x50, 0x09, 0x18, 0x1c,
        ];
        // 686974207468652062756c6c277320657965 is ASCII text
        let b = b"hit the bull's eye";
        // 746865206b696420646f6e277420706c6179 is ASCII text too
        let expected = b"the kid don't play";

        assert_eq!(fixed_xor(&a, b).unwrap(), expected.to_vec());
    }

    #[test]
    fn test_single_byte() {
        assert_eq!(fixed_xor(&[0b1100], &[0b1010]).unwrap(), vec![0b0110]);
        assert_eq!(fixed_xor(&[0xff], &[0x0f]).unwrap(), vec![0xf0]);
    }

    #[test]
    fn test_xor_with_itself_is_zero() {
        let a = b"any data";
        assert_eq!(fixed_xor(a, a).unwrap(), vec![0; a.len()]);
    }

    #[test]
    fn test_xor_with_zero_is_identity() {
        let a = b"any data";
        assert_eq!(fixed_xor(a, &[0; 8]).unwrap(), a.to_vec());
    }

    #[test]
    fn test_commutative() {
        let a = b"abc";
        let b = b"xyz";
        assert_eq!(fixed_xor(a, b).unwrap(), fixed_xor(b, a).unwrap());
    }

    #[test]
    fn test_xor_twice_gives_back_original() {
        // the property all XOR ciphers rely on: (a ^ key) ^ key == a
        let plain = b"secret";
        let key = b"k3y!!!";
        let encrypted = fixed_xor(plain, key).unwrap();
        assert_eq!(fixed_xor(&encrypted, key).unwrap(), plain.to_vec());
    }

    #[test]
    fn test_empty() {
        assert_eq!(fixed_xor(&[], &[]).unwrap(), Vec::<u8>::new());
    }

    #[test]
    fn test_different_length() {
        assert_eq!(fixed_xor(b"ab", b"abc"), Err(ERR_INVALID_PARAM_LENGTH));
        assert_eq!(fixed_xor(b"", b"a"), Err(ERR_INVALID_PARAM_LENGTH));
    }
}