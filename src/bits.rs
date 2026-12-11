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

enum BitwiseOperation {
    And,
    Or,
    Xor,
    Not,
}

struct Bitwise {
    operation: BitwiseOperation,
}

impl Bitwise {
    fn new(operation: BitwiseOperation) -> Self {
        Bitwise { operation }
    }

    // why u32 ? because SHA256 operation on 32 bit words. it uses eight 32 bit state words and 64
    // rounds
    fn apply(&self, a: u32, b: u32) -> u32 {
        match self.operation {
            BitwiseOperation::And => a & b,
            BitwiseOperation::Or => a | b,
            BitwiseOperation::Xor => a ^ b,
            BitwiseOperation::Not => !a,
        }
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

    const A: u32 = 0xF0F0_F0F0;
    const B: u32 = 0xFF00_FF00;

    fn apply(operation: BitwiseOperation, a: u32, b: u32) -> u32 {
        Bitwise::new(operation).apply(a, b)
    }

    #[test]
    fn test_and() {
        assert_eq!(apply(BitwiseOperation::And, A, B), 0xF000_F000);
        assert_eq!(apply(BitwiseOperation::And, A, 0), 0);
        assert_eq!(apply(BitwiseOperation::And, A, u32::MAX), A);
    }

    #[test]
    fn test_or() {
        assert_eq!(apply(BitwiseOperation::Or, A, B), 0xFFF0_FFF0);
        assert_eq!(apply(BitwiseOperation::Or, A, 0), A);
        assert_eq!(apply(BitwiseOperation::Or, A, u32::MAX), u32::MAX);
    }

    #[test]
    fn test_xor() {
        assert_eq!(apply(BitwiseOperation::Xor, A, B), 0x0FF0_0FF0);
        assert_eq!(apply(BitwiseOperation::Xor, A, A), 0);
        assert_eq!(apply(BitwiseOperation::Xor, A, 0), A);
    }

    #[test]
    fn test_xor_is_its_own_inverse() {
        let masked = apply(BitwiseOperation::Xor, A, B);
        assert_eq!(apply(BitwiseOperation::Xor, masked, B), A);
    }

    #[test]
    fn test_not() {
        assert_eq!(apply(BitwiseOperation::Not, A, 0), 0x0F0F_0F0F);
        assert_eq!(apply(BitwiseOperation::Not, 0, 0), u32::MAX);
        assert_eq!(apply(BitwiseOperation::Not, u32::MAX, 0), 0);
    }

    #[test]
    fn test_not_ignores_second_operand() {
        assert_eq!(
            apply(BitwiseOperation::Not, A, 0),
            apply(BitwiseOperation::Not, A, B)
        );
    }

    #[test]
    fn test_double_not_returns_original() {
        let once = apply(BitwiseOperation::Not, A, 0);
        assert_eq!(apply(BitwiseOperation::Not, once, 0), A);
    }

    #[test]
    fn test_de_morgan() {
        // !(a & b) == !a | !b
        let not_a = apply(BitwiseOperation::Not, A, 0);
        let not_b = apply(BitwiseOperation::Not, B, 0);
        let and = apply(BitwiseOperation::And, A, B);
        assert_eq!(
            apply(BitwiseOperation::Not, and, 0),
            apply(BitwiseOperation::Or, not_a, not_b)
        );
    }

    // The tests below pin down the behaviour the remaining planned primitives
    // (SHR, ROTR, wrapping addition, Ch, Maj) must have.

    #[test]
    fn test_right_shift_discards_low_bits() {
        assert_eq!(0x8000_0001u32 >> 1, 0x4000_0000);
        assert_eq!(1u32 >> 1, 0);
    }

    #[test]
    fn test_right_rotation_wraps_low_bits_to_top() {
        assert_eq!(0x0000_0001u32.rotate_right(1), 0x8000_0000);
        assert_eq!(0x1234_5678u32.rotate_right(8), 0x7812_3456);
        assert_eq!(0x1234_5678u32.rotate_right(32), 0x1234_5678);
    }

    #[test]
    fn test_rotation_preserves_bits_but_shift_does_not() {
        let x = 0x1234_5678u32;
        assert_eq!(x.rotate_right(7).rotate_right(25), x);
        assert_ne!((x >> 7) << 7, x);
        assert_eq!(x.rotate_right(7).count_ones(), x.count_ones());
    }

    #[test]
    fn test_wrapping_addition_is_modulo_2_pow_32() {
        assert_eq!(u32::MAX.wrapping_add(1), 0);
        assert_eq!(u32::MAX.wrapping_add(2), 1);
        assert_eq!(0xFFFF_FFF0u32.wrapping_add(0x20), 0x10);
        assert_eq!(u32::MAX.checked_add(1), None);
    }

    #[test]
    fn test_choice_selects_y_where_x_is_one_else_z() {
        let ch = |x: u32, y: u32, z: u32| (x & y) ^ (!x & z);
        assert_eq!(ch(0xFFFF_0000, 0x1234_5678, 0x9ABC_DEF0), 0x1234_DEF0);
        assert_eq!(ch(u32::MAX, 0x1234_5678, 0x9ABC_DEF0), 0x1234_5678);
        assert_eq!(ch(0, 0x1234_5678, 0x9ABC_DEF0), 0x9ABC_DEF0);
    }

    #[test]
    fn test_majority_returns_the_bit_held_by_at_least_two_inputs() {
        let maj = |x: u32, y: u32, z: u32| (x & y) ^ (x & z) ^ (y & z);
        assert_eq!(maj(0b1100, 0b1010, 0b0110), 0b1110);
        assert_eq!(maj(A, A, B), A);
        assert_eq!(maj(0, 0, u32::MAX), 0);
    }
}
