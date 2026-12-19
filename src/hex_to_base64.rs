static BASE64_DICTIONARY: &[u8; 64] =
    b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

static ERR_INVALID_HEX_STRING_LENGTH: &str =
    "Invalid hex string received: an hex string must have even length";
static ERR_INVALID_HEX_STRING_CHAR: &str = "Invalid hex string received: found unexpected value";

pub fn hex_to_base64(hex: &str) -> Result<String, &'static str> {
    if hex.len() % 2 == 1 {
        return Err(ERR_INVALID_HEX_STRING_LENGTH);
    }

    // transform the hex string in a binary string
    let mut bytes: Vec<u8> = Vec::new();
    for byte in hex.as_bytes() {
        let normalized = match byte {
            b'0'..=b'9' => byte - b'0',
            b'a'..=b'f' => byte - b'a' + 10,
            b'A'..=b'F' => byte - b'A' + 10,
            _ => return Err(ERR_INVALID_HEX_STRING_CHAR),
        };
        bytes.push(normalized)
    }
    bytes = bytes
        .as_chunks::<2>()
        .0 // do not access the remainder, as the length is already proven to be even
        .iter()
        .map(|[byte1, byte2]| (byte1 << 4) + byte2)
        .collect();

    // transform the vector of bytes in a base64 string
    let mut base64 = String::new();
    let (chunks, remainder) = bytes.as_chunks::<3>();
    let mut padded_remainder = [0u8; 3];
    padded_remainder[..remainder.len()].copy_from_slice(remainder);
    for [byte1, byte2, byte3] in chunks.iter().chain(&[padded_remainder]) {
        let char_1_index = (byte1 & 0b1111_1100) >> 2;
        let char_2_index = ((byte1 & 0b0000_0011) << 4) + ((byte2 & 0b1111_0000) >> 4);
        let char_3_index = ((byte2 & 0b0000_1111) << 2) + ((byte3 & 0b1100_0000) >> 6);
        let char_4_index = byte3 & 0b0011_1111;

        let char_1 = BASE64_DICTIONARY[char_1_index as usize];
        let char_2 = BASE64_DICTIONARY[char_2_index as usize];
        let char_3 = BASE64_DICTIONARY[char_3_index as usize];
        let char_4 = BASE64_DICTIONARY[char_4_index as usize];

        base64.push(char::from(char_1));
        base64.push(char::from(char_2));
        base64.push(char::from(char_3));
        base64.push(char::from(char_4));
    }
    let to_transform_in_eq = 3 - remainder.len();
    if remainder.is_empty() {
        base64.pop();
        base64.pop();
        base64.pop();
        base64.pop();
    } else {
        for _ in 0..to_transform_in_eq {
            base64.pop();
        }
        for _ in 0..to_transform_in_eq {
            base64.push('=')
        }
    }

    Ok(base64)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_cryptopals() {
        static HEX: &str = "49276d206b696c6c696e6720796f757220627261696e206c696b65206120706f69736f6e6f7573206d757368726f6f6d";
        static EXPECTED: &str = "SSdtIGtpbGxpbmcgeW91ciBicmFpbiBsaWtlIGEgcG9pc29ub3VzIG11c2hyb29t";

        let result = hex_to_base64(HEX).unwrap();

        assert_eq!(result, EXPECTED.to_string());
    }

    #[test]
    fn test_empty() {
        // empty input → empty output, not an error and not "===="
        assert_eq!(hex_to_base64("").unwrap(), "");
    }

    #[test]
    fn test_rfc4648_vectors() {
        // official test vectors from the standard: cover remainder 0, 1 and 2
        let cases = [
            ("66", "Zg=="),           // "f"
            ("666f", "Zm8="),         // "fo"
            ("666f6f", "Zm9v"),       // "foo"
            ("666f6f62", "Zm9vYg=="), // "foob"
            ("666f6f6261", "Zm9vYmE="),
            ("666f6f626172", "Zm9vYmFy"),
        ];
        for (hex, expected) in cases {
            assert_eq!(hex_to_base64(hex).unwrap(), expected, "input: {hex}");
        }
    }

    #[test]
    fn test_real_zero_bytes() {
        // REAL zero bytes: catches implementations that decide the number
        // of '=' by looking at zeros instead of remainder.len()
        assert_eq!(hex_to_base64("00").unwrap(), "AA==");
        assert_eq!(hex_to_base64("0000").unwrap(), "AAA=");
        assert_eq!(hex_to_base64("000000").unwrap(), "AAAA");
    }

    #[test]
    fn test_plus_and_slash() {
        // last two characters of the alphabet (indices 62 and 63):
        // checks the lookup table isn't wrong or truncated
        assert_eq!(hex_to_base64("ff").unwrap(), "/w==");
        assert_eq!(hex_to_base64("ffffff").unwrap(), "////");
        assert_eq!(hex_to_base64("fbff").unwrap(), "+/8=");
    }

    #[test]
    fn test_uppercase() {
        // hex is case-insensitive (a design choice, but it's the norm)
        assert_eq!(hex_to_base64("49276D").unwrap(), "SSdt");
        assert_eq!(hex_to_base64("FbFf").unwrap(), "+/8=");
    }

    #[test]
    fn test_odd_length() {
        // half a byte makes no sense
        assert!(hex_to_base64("abc").is_err());
        assert!(hex_to_base64("f").is_err());
    }

    #[test]
    fn test_invalid_chars() {
        assert!(hex_to_base64("zz").is_err());
        assert!(hex_to_base64("0x41").is_err()); // 0x prefix is not hex
        assert!(hex_to_base64(" 1").is_err());
    }

    #[test]
    fn test_plus_sign() {
        // sneaky: u8::from_str_radix("+1", 16) returns Ok(1)
        // because it accepts a leading '+' sign
        assert!(hex_to_base64("+1").is_err());
    }

    #[test]
    fn test_non_ascii_no_panic() {
        // "aé1" is 4 bytes long ('é' takes 2), so it passes the even-length
        // check, but &s[0..2] splits 'é' in half → panic
        assert!(hex_to_base64("aé1").is_err());
        assert!(hex_to_base64("éé").is_err());
    }
}
