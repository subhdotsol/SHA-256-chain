// contents :
// Binary representation
// AND OR XOR NOT
// Right rotation
// Right shift
// Modular addition
// Choice and Majority functions

pub fn print_bytes(message: &str) {
    for byte in message.as_bytes() {
        println!(
            "Decimal : {} , Hex: {:02x} , Binary: {:08b}",
            byte, byte, byte
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_hazel_bytes() {
        let message = "hazel";

        let bytes = message.as_bytes();

        assert_eq!(bytes.len(), 5);

        assert_eq!(bytes, &[104, 97, 122, 101, 108]);
    }

    #[test]
    fn test_first_byte() {
        let message = "hazel";

        let first_byte = message.as_bytes()[0];

        assert_eq!(first_byte, 104);
        assert_eq!(first_byte, b'h');
    }

    #[test]
    fn test_empty_string() {
        let message = "";

        assert_eq!(message.as_bytes().len(), 0);
    }

    #[test]
    fn test_utf8_bytes() {
        let message = "é";

        // é occupies two bytes in UTF-8.
        assert_eq!(message.as_bytes().len(), 2);
    }
}
