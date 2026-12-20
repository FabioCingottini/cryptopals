static ERR_INVALID_HEX_STRING_LENGTH: &str =
    "Invalid hex string received: an hex string must have even length";
static ERR_INVALID_HEX_STRING_CHAR: &str = "Invalid hex string received: found unexpected value";

pub fn decode_hex(hex: &str) -> Result<Vec<u8>, &'static str> {
    if hex.len() % 2 == 1 {
        return Err(ERR_INVALID_HEX_STRING_LENGTH);
    }

    let mut result = Vec::new();
    for chunk in hex.as_bytes().as_chunks::<2>().0 {
        let mut to_add: u8 = 0;
        for (i, byte) in chunk.iter().enumerate() {
            let nibble = match byte {
                b'0'..=b'9' => byte - b'0',
                b'a'..=b'f' => byte - b'a' + 10,
                b'A'..=b'F' => byte - b'A' + 10,
                _ => return Err(ERR_INVALID_HEX_STRING_CHAR),
            };
            to_add += nibble << (4 * (1 - i as u8))
        }
        result.push(to_add)
    }

    Ok(result)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_single_byte() {
        assert_eq!(decode_hex("49").unwrap(), vec![0x49]);
        assert_eq!(decode_hex("00").unwrap(), vec![0x00]);
        assert_eq!(decode_hex("ff").unwrap(), vec![0xff]);
    }

    #[test]
    fn test_nibble_order() {
        // catches the inverted-shift bug: high nibble must come first
        assert_eq!(decode_hex("10").unwrap(), vec![16]);
        assert_eq!(decode_hex("01").unwrap(), vec![1]);
        assert_eq!(decode_hex("f0").unwrap(), vec![0xf0]);
        assert_eq!(decode_hex("0f").unwrap(), vec![0x0f]);
    }

    #[test]
    fn test_multiple_bytes() {
        assert_eq!(decode_hex("49276d").unwrap(), vec![0x49, 0x27, 0x6d]);
        // ASCII "foo"
        assert_eq!(decode_hex("666f6f").unwrap(), b"foo".to_vec());
    }

    #[test]
    fn test_empty() {
        assert_eq!(decode_hex("").unwrap(), Vec::<u8>::new());
    }

    #[test]
    fn test_uppercase_and_mixed_case() {
        assert_eq!(decode_hex("FF").unwrap(), vec![0xff]);
        assert_eq!(decode_hex("aB").unwrap(), vec![0xab]);
        assert_eq!(decode_hex("49276D").unwrap(), decode_hex("49276d").unwrap());
    }

    #[test]
    fn test_all_digits() {
        assert_eq!(
            decode_hex("0123456789abcdef").unwrap(),
            vec![0x01, 0x23, 0x45, 0x67, 0x89, 0xab, 0xcd, 0xef]
        );
    }

    #[test]
    fn test_odd_length() {
        assert_eq!(decode_hex("f"), Err(ERR_INVALID_HEX_STRING_LENGTH));
        assert_eq!(decode_hex("abc"), Err(ERR_INVALID_HEX_STRING_LENGTH));
    }

    #[test]
    fn test_invalid_chars() {
        assert_eq!(decode_hex("zz"), Err(ERR_INVALID_HEX_STRING_CHAR));
        assert_eq!(decode_hex("0x41"), Err(ERR_INVALID_HEX_STRING_CHAR));
        assert_eq!(decode_hex(" 1"), Err(ERR_INVALID_HEX_STRING_CHAR));
        assert_eq!(decode_hex("+1"), Err(ERR_INVALID_HEX_STRING_CHAR));
        // 'g' is just past 'f'
        assert_eq!(decode_hex("1g"), Err(ERR_INVALID_HEX_STRING_CHAR));
    }

    #[test]
    fn test_non_ascii() {
        // 'é' takes 2 bytes, so the length is even: it must fail on the chars
        assert_eq!(decode_hex("é"), Err(ERR_INVALID_HEX_STRING_CHAR));
        assert_eq!(decode_hex("aé1"), Err(ERR_INVALID_HEX_STRING_CHAR));
    }
}
