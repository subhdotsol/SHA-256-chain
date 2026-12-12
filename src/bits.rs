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

fn rotate_right(x: u32, n: u32) -> u32 {
    x.rotate_right(n)
}

fn shift_right(x: u32, n: u32) -> u32 {
    x >> n
}

// SHA-256 arithmetic is modulo 2^32, so overflow wraps around instead of failing.
fn add(a: u32, b: u32) -> u32 {
    a.wrapping_add(b)
}

// Choice: for each bit, take the bit from y where x is 1, otherwise from z.
fn ch(x: u32, y: u32, z: u32) -> u32 {
    (x & y) ^ (!x & z)
}

// Majority: for each bit, take the value held by at least two of x, y and z.
fn maj(x: u32, y: u32, z: u32) -> u32 {
    (x & y) ^ (x & z) ^ (y & z)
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

    // shift_right

    #[test]
    fn test_shift_right_drops_the_lowest_bit() {
        assert_eq!(shift_right(0b101, 1), 0b010);
        assert_eq!(shift_right(0x8000_0001, 1), 0x4000_0000);
    }

    #[test]
    fn test_shift_right_by_zero_is_identity() {
        assert_eq!(shift_right(0x1234_5678, 0), 0x1234_5678);
    }

    #[test]
    fn test_shift_right_fills_the_top_with_zeros() {
        assert_eq!(shift_right(u32::MAX, 4), 0x0FFF_FFFF);
        assert_eq!(shift_right(u32::MAX, 31), 1);
        assert_eq!(shift_right(0x8000_0000, 31), 1);
    }

    #[test]
    fn test_shift_right_by_n_divides_by_2_pow_n() {
        assert_eq!(shift_right(0x1234_5678, 4), 0x1234_5678 / 16);
        assert_eq!(shift_right(1000, 3), 1000 / 8);
    }

    #[test]
    fn test_repeated_shift_right_eventually_reaches_zero() {
        let mut x = 0xB2CA_AD69u32;
        for _ in 0..32 {
            x = shift_right(x, 1);
        }
        assert_eq!(x, 0);
    }

    // rotate_right

    #[test]
    fn test_rotate_right_moves_the_lowest_bit_to_the_top() {
        assert_eq!(rotate_right(0b101, 1), 0x8000_0002);
        assert_eq!(rotate_right(0x0000_0001, 1), 0x8000_0000);
        assert_eq!(rotate_right(0x1234_5678, 8), 0x7812_3456);
    }

    #[test]
    fn test_rotate_right_by_five_matches_the_worked_example() {
        // 10110010 11001010 10101101 01101001 -> 01001101 10010110 01010101 01101011
        assert_eq!(rotate_right(0xB2CA_AD69, 5), 0x4D96_556B);
    }

    #[test]
    fn test_rotate_right_by_zero_or_word_size_is_identity() {
        assert_eq!(rotate_right(0x1234_5678, 0), 0x1234_5678);
        assert_eq!(rotate_right(0x1234_5678, 32), 0x1234_5678);
    }

    #[test]
    fn test_rotate_right_amount_wraps_modulo_32() {
        assert_eq!(rotate_right(0x1234_5678, 33), rotate_right(0x1234_5678, 1));
        assert_eq!(rotate_right(0x1234_5678, 40), rotate_right(0x1234_5678, 8));
    }

    #[test]
    fn test_rotate_right_amounts_add_up() {
        let x = 0xB2CA_AD69;
        assert_eq!(rotate_right(rotate_right(x, 7), 18), rotate_right(x, 25));
        assert_eq!(rotate_right(rotate_right(x, 7), 25), x);
    }

    #[test]
    fn test_rotate_right_is_undone_by_rotate_left() {
        let x = 0xB2CA_AD69u32;
        assert_eq!(rotate_right(x, 13).rotate_left(13), x);
    }

    #[test]
    fn test_repeated_rotate_right_never_loses_bits() {
        let original = 0xB2CA_AD69u32;
        let mut x = original;
        for _ in 0..32 {
            x = rotate_right(x, 1);
            assert_eq!(x.count_ones(), original.count_ones());
        }
        assert_eq!(x, original);
    }

    #[test]
    fn test_rotate_right_fixed_points() {
        for n in 0..32 {
            assert_eq!(rotate_right(0, n), 0);
            assert_eq!(rotate_right(u32::MAX, n), u32::MAX);
        }
    }

    #[test]
    fn test_rotate_right_and_shift_right_differ_on_the_dropped_bit() {
        assert_eq!(rotate_right(1, 1), 0x8000_0000);
        assert_eq!(shift_right(1, 1), 0);
    }

    // SHA-256 sigma functions built from the two primitives

    #[test]
    fn test_small_sigma_functions_on_a_single_bit() {
        let small_sigma0 =
            |x: u32| rotate_right(x, 7) ^ rotate_right(x, 18) ^ shift_right(x, 3);
        let small_sigma1 =
            |x: u32| rotate_right(x, 17) ^ rotate_right(x, 19) ^ shift_right(x, 10);
        assert_eq!(small_sigma0(1), 0x0200_4000);
        assert_eq!(small_sigma1(1), 0x0000_A000);
        assert_eq!(small_sigma0(0), 0);
        assert_eq!(small_sigma1(0), 0);
    }

    #[test]
    fn test_big_sigma_functions_on_a_single_bit() {
        let big_sigma0 =
            |x: u32| rotate_right(x, 2) ^ rotate_right(x, 13) ^ rotate_right(x, 22);
        let big_sigma1 =
            |x: u32| rotate_right(x, 6) ^ rotate_right(x, 11) ^ rotate_right(x, 25);
        assert_eq!(big_sigma0(1), 0x4008_0400);
        assert_eq!(big_sigma1(1), 0x0420_0080);
    }

    // add (addition modulo 2^32)

    #[test]
    fn test_add_without_overflow_is_ordinary_addition() {
        assert_eq!(add(1, 2), 3);
        assert_eq!(add(0x1234_5678, 0x0000_0008), 0x1234_5680);
    }

    #[test]
    fn test_add_wraps_around_on_overflow() {
        assert_eq!(add(u32::MAX, 1), 0);
        assert_eq!(add(u32::MAX, 2), 1);
        assert_eq!(add(0xFFFF_FFF0, 0x20), 0x10);
        assert_eq!(add(u32::MAX, u32::MAX), 0xFFFF_FFFE);
    }

    #[test]
    fn test_add_matches_u64_addition_reduced_modulo_2_pow_32() {
        let values = [0, 1, 0x7FFF_FFFF, 0x8000_0000, 0xDEAD_BEEF, u32::MAX];
        for &a in &values {
            for &b in &values {
                assert_eq!(add(a, b) as u64, (a as u64 + b as u64) % (1u64 << 32));
            }
        }
    }

    #[test]
    fn test_add_on_sha256_initial_hash_values() {
        // 0x6a09e667 + 0xbb67ae85 = 0x1_2571_94ec, which wraps to 0x2571_94ec.
        assert_eq!(add(0x6A09_E667, 0xBB67_AE85), 0x2571_94EC);
    }

    #[test]
    fn test_add_is_commutative_and_associative_even_when_wrapping() {
        let (a, b, c) = (0xFFFF_FFF0u32, 0x8000_0000u32, 0x1234_5678u32);
        assert_eq!(add(a, b), add(b, a));
        assert_eq!(add(add(a, b), c), add(a, add(b, c)));
    }

    #[test]
    fn test_add_zero_is_identity_and_twos_complement_negation_cancels() {
        let x = 0xDEAD_BEEFu32;
        assert_eq!(add(x, 0), x);
        assert_eq!(add(x, add(!x, 1)), 0);
    }

    #[test]
    fn test_checked_addition_would_fail_where_add_wraps() {
        assert_eq!(u32::MAX.checked_add(1), None);
        assert_eq!(add(u32::MAX, 1), 0);
    }

    // ch (choice)

    #[test]
    fn test_ch_truth_table() {
        // Per bit: if x is 1 the result is y, otherwise z.
        for x in 0..=1u32 {
            for y in 0..=1u32 {
                for z in 0..=1u32 {
                    let expected = if x == 1 { y } else { z };
                    assert_eq!(ch(x, y, z), expected, "ch({x}, {y}, {z})");
                }
            }
        }
    }

    #[test]
    fn test_ch_selects_y_where_x_is_one_else_z() {
        assert_eq!(ch(0xFFFF_0000, 0x1234_5678, 0x9ABC_DEF0), 0x1234_DEF0);
        assert_eq!(ch(u32::MAX, 0x1234_5678, 0x9ABC_DEF0), 0x1234_5678);
        assert_eq!(ch(0, 0x1234_5678, 0x9ABC_DEF0), 0x9ABC_DEF0);
    }

    #[test]
    fn test_ch_special_cases() {
        let x = 0xF0F0_1234u32;
        let y = 0x1234_5678u32;
        assert_eq!(ch(x, y, y), y);
        assert_eq!(ch(x, u32::MAX, 0), x);
        assert_eq!(ch(x, 0, u32::MAX), !x);
    }

    // maj (majority)

    #[test]
    fn test_maj_truth_table() {
        // Per bit: the result is 1 when at least two inputs are 1.
        for x in 0..=1u32 {
            for y in 0..=1u32 {
                for z in 0..=1u32 {
                    let expected = if x + y + z >= 2 { 1 } else { 0 };
                    assert_eq!(maj(x, y, z), expected, "maj({x}, {y}, {z})");
                }
            }
        }
    }

    #[test]
    fn test_maj_returns_the_bit_held_by_at_least_two_inputs() {
        assert_eq!(maj(0b1100, 0b1010, 0b0110), 0b1110);
        assert_eq!(maj(A, A, B), A);
        assert_eq!(maj(0, 0, u32::MAX), 0);
    }

    #[test]
    fn test_maj_is_symmetric_in_its_arguments() {
        let (x, y, z) = (0xF0F0_1234u32, 0x1234_5678u32, 0x9ABC_DEF0u32);
        let expected = maj(x, y, z);
        assert_eq!(maj(x, z, y), expected);
        assert_eq!(maj(y, x, z), expected);
        assert_eq!(maj(y, z, x), expected);
        assert_eq!(maj(z, x, y), expected);
        assert_eq!(maj(z, y, x), expected);
    }

    #[test]
    fn test_maj_with_a_constant_input_reduces_to_and_or_or() {
        let x = 0xF0F0_1234u32;
        let y = 0x1234_5678u32;
        assert_eq!(maj(x, y, 0), x & y);
        assert_eq!(maj(x, y, u32::MAX), x | y);
    }
}
