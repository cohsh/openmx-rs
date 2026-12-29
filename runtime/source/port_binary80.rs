//! `long double` of the original on x86-64: the 80-bit extended format of the
//! x87, which Rust does not have. The original keeps such values in two
//! functions, `fact0` and `fact1` of ComplexSH (openmx_common.c) and `sumsize`
//! of PrintMemory_Output (PrintMemory.c).
//!
//! `Port_binary80` has the operations of these functions: the conversion from a
//! double, `*`, `*=`, `/`, `+=` and the conversion to a double. Each result is the
//! exact one, rounded once to nearest, ties to even, with the 64-bit significand
//! of the default control word. The bits are those of the x87 for all operands,
//! subnormal values, infinities and NaNs included. The test compares them with
//! tests/Port_binary80.txt, the output of tests/Port_binary80.c on an x87.
use Class::*;

/// Exponent of the smallest normal values, the subnormal values and the zeros.
const EXPONENT_MIN: i32 = -16382;
/// Exponent of the infinities and the NaNs.
const EXPONENT_SPECIAL: i32 = 16384;
/// The explicit integer bit of the significand.
const INTEGER_BIT: u64 = 1 << 63;

/// (-1)^`negative` * `significand` * 2^(`exponent` - 63).
///
/// `INTEGER_BIT` is clear only in the zeros and the subnormal values, whose
/// exponent is `EXPONENT_MIN`. An infinity has no other bit, a NaN has more.
#[derive(Clone, Copy)]
pub struct Port_binary80 {
    negative: bool,
    exponent: i32,
    significand: u64,
}

enum Class {
    Zero,
    Finite,
    Infinity,
    Nan,
}

/// `value` / 2^`shift`, rounded to nearest, ties to even.
fn rounded_shift(value: u128, shift: i32) -> u128 {
    match shift {
        ..=0 => value << -shift,
        1..=128 => {
            let half = 1_u128 << (shift - 1);
            let quotient = value >> (shift - 1) >> 1;
            let remainder = value & (half | (half - 1));
            // Exactly one half rounds up from an odd quotient.
            quotient + u128::from(remainder + (quotient & 1) > half)
        }
        _ => 0,
    }
}

impl Port_binary80 {
    pub const ZERO: Self = Self {
        negative: false,
        exponent: EXPONENT_MIN,
        significand: 0,
    };
    /// The result of 0 * inf, 0 / 0, inf / inf and inf - inf.
    const INDEFINITE: Self = Self {
        negative: true,
        exponent: EXPONENT_SPECIAL,
        significand: 3 << 62,
    };

    /// The conversion from a double, always exact; an int becomes a double first.
    pub fn new<T: Into<f64>>(value: T) -> Self {
        let bits = value.into().to_bits();
        let negative = bits >> 63 != 0;
        let fraction = bits & ((1 << 52) - 1);
        match ((bits >> 52) & 0x7ff) as i32 {
            0 => Self::rounded(negative, u128::from(fraction), -1074),
            // An infinity, or a NaN, which the x87 makes quiet.
            0x7ff => Self {
                negative,
                exponent: EXPONENT_SPECIAL,
                significand: INTEGER_BIT | (u64::from(fraction != 0) << 62) | (fraction << 11),
            },
            exponent => Self {
                negative,
                exponent: exponent - 1023,
                significand: INTEGER_BIT | (fraction << 11),
            },
        }
    }

    /// The conversion to a double, rounded.
    pub fn to_f64(self) -> f64 {
        let magnitude = if self.exponent == EXPONENT_SPECIAL {
            // An infinity, or a NaN with the leading bits of its payload.
            (0x7ff << 52) | (self.significand << 1 >> 12)
        } else if self.exponent > 1023 {
            0x7ff << 52
        } else {
            // The sum takes a significand that rounds up to the next power of
            // two into the exponent field, up to the infinity.
            let exponent = self.exponent.max(-1022);
            let shift = exponent - self.exponent + 11;
            (((exponent + 1022) as u64) << 52)
                + rounded_shift(u128::from(self.significand), shift) as u64
        };
        f64::from_bits((u64::from(self.negative) << 63) | magnitude)
    }

    /// `value` * 2^`power`, rounded.
    fn rounded(negative: bool, value: u128, power: i32) -> Self {
        if value == 0 {
            return Self {
                negative,
                ..Self::ZERO
            };
        }
        // The exponent of the leading bit, unless the result is subnormal.
        let mut exponent = (power + value.ilog2() as i32).max(EXPONENT_MIN);
        let mut significand = rounded_shift(value, exponent - 63 - power);
        if significand >> 64 != 0 {
            // Rounding up gave the next power of two.
            significand >>= 1;
            exponent += 1;
        }
        if exponent >= EXPONENT_SPECIAL {
            return Self::infinity(negative);
        }
        Self {
            negative,
            exponent,
            significand: significand as u64,
        }
    }

    fn infinity(negative: bool) -> Self {
        Self {
            negative,
            exponent: EXPONENT_SPECIAL,
            significand: INTEGER_BIT,
        }
    }

    fn class(self) -> Class {
        match (self.exponent, self.significand) {
            (EXPONENT_SPECIAL, INTEGER_BIT) => Infinity,
            (EXPONENT_SPECIAL, _) => Nan,
            (_, 0) => Zero,
            _ => Finite,
        }
    }

    /// The operands, the larger magnitude first and of two equal ones the
    /// positive. A NaN is above every number. The first one is therefore the
    /// NaN that the x87 returns when an operand is a NaN.
    fn ordered(self, other: Self) -> (Self, Self) {
        let key = |value: Self| (value.exponent, value.significand, !value.negative);
        if key(self) < key(other) {
            (other, self)
        } else {
            (self, other)
        }
    }
}

impl std::ops::Mul for Port_binary80 {
    type Output = Self;
    fn mul(self, other: Self) -> Self {
        let negative = self.negative != other.negative;
        if self.exponent != EXPONENT_SPECIAL && other.exponent != EXPONENT_SPECIAL {
            return Self::rounded(
                negative,
                u128::from(self.significand) * u128::from(other.significand),
                self.exponent + other.exponent - 126,
            );
        }
        let (large, small) = self.ordered(other);
        match (large.class(), small.class()) {
            (Nan, _) => large,
            (_, Zero) => Self::INDEFINITE,
            _ => Self::infinity(negative),
        }
    }
}

impl std::ops::MulAssign for Port_binary80 {
    fn mul_assign(&mut self, other: Self) {
        *self = *self * other;
    }
}

impl std::ops::Div for Port_binary80 {
    type Output = Self;
    fn div(self, other: Self) -> Self {
        let negative = self.negative != other.negative;
        match (self.class(), other.class()) {
            (Nan, _) | (_, Nan) => self.ordered(other).0,
            (Zero, Zero) | (Infinity, Infinity) => Self::INDEFINITE,
            (Infinity, _) | (_, Zero) => Self::infinity(negative),
            (Zero, _) | (_, Infinity) => Self {
                negative,
                ..Self::ZERO
            },
            (Finite, Finite) => {
                // 64 or 65 bits of the quotient, the next one, and a last one for
                // any rest below them: it then rounds as the exact quotient.
                let shift = self.significand.leading_zeros();
                let other_shift = other.significand.leading_zeros();
                let numerator = u128::from(self.significand) << (64 + shift);
                let denominator = u128::from(other.significand << other_shift);
                let quotient = numerator / denominator;
                let rest = (numerator % denominator) << 1;
                let next = u128::from(rest >= denominator);
                let last = u128::from(rest != next * denominator);
                Self::rounded(
                    negative,
                    (quotient << 2) | (next << 1) | last,
                    self.exponent - other.exponent + other_shift as i32 - shift as i32 - 66,
                )
            }
        }
    }
}

impl std::ops::AddAssign for Port_binary80 {
    fn add_assign(&mut self, other: Self) {
        let (large, small) = self.ordered(other);
        *self = match (large.class(), small.class()) {
            (Infinity, Infinity) if large.negative != small.negative => Self::INDEFINITE,
            (Nan | Infinity, _) => large,
            _ => {
                // 63 places below the significand of the larger one. A bit of
                // the smaller one below them also sets the last place: the sum
                // then rounds as the exact one.
                let shift = (large.exponent - small.exponent).min(127) as u32;
                let addend = u128::from(small.significand) << 63;
                let addend = (addend >> shift) | u128::from(addend.trailing_zeros() < shift);
                let value = u128::from(large.significand) << 63;
                let value = if large.negative == small.negative {
                    value + addend
                } else {
                    value - addend
                };
                Self::rounded(large.negative, value, large.exponent - 126)
            }
        };
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// `<sign and exponent>:<significand>`, the 80 bits as the C program prints them.
    fn binary80(value: Port_binary80) -> String {
        let biased = if value.significand & INTEGER_BIT == 0 {
            0
        } else {
            value.exponent + 16383
        };
        let head = (i32::from(value.negative) << 15) | biased;
        format!("{head:04x}:{:016x}", value.significand)
    }
    fn parse_binary80(text: &str) -> Port_binary80 {
        let (head, significand) = text.split_once(':').unwrap();
        let head = i32::from_str_radix(head, 16).unwrap();
        Port_binary80 {
            negative: head >> 15 != 0,
            exponent: (head & 0x7fff).max(1) - 16383,
            significand: u64::from_str_radix(significand, 16).unwrap(),
        }
    }
    fn binary64(value: f64) -> String {
        format!("{:016x}", value.to_bits())
    }
    fn parse_binary64(text: &str) -> f64 {
        f64::from_bits(u64::from_str_radix(text, 16).unwrap())
    }

    #[test]
    fn every_result_has_the_bits_of_the_x87() {
        let mut lines = 0;
        let mut sumsize = Port_binary80::ZERO;
        for line in include_str!("../../tests/Port_binary80.txt").lines() {
            let fields: Vec<&str> = line.split(' ').collect();
            let (operands, result) = match fields[..] {
                ["ComplexSH", l, m, _, _, _] => {
                    let (l, m): (i32, i32) = (l.parse().unwrap(), m.parse().unwrap());
                    let factorial = |n: i32| {
                        let mut fact = Port_binary80::new(1.0);
                        for i in 1..=n {
                            fact *= Port_binary80::new(i);
                        }
                        fact
                    };
                    let (fact0, fact1) = (factorial(l - m.abs()), factorial(l + m.abs()));
                    let tmp0 = (2.0 * f64::from(l) + 1.0) / (4.0 * std::f64::consts::PI);
                    let tmp0 = (Port_binary80::new(tmp0) * fact0 / fact1).to_f64();
                    let result = [binary80(fact0), binary80(fact1), binary64(tmp0)];
                    (3, result.join(" "))
                }
                ["PrintMemory", size0, _, _] => {
                    let size0: i64 = size0.parse().unwrap();
                    sumsize += Port_binary80::new(size0 as f64 / 1048576.0);
                    let result = [binary80(sumsize), binary64(sumsize.to_f64())];
                    (2, result.join(" "))
                }
                ["double", a, _] => (2, binary80(Port_binary80::new(parse_binary64(a)))),
                ["to_double", a, _] => (2, binary64(parse_binary80(a).to_f64())),
                [operator, a, b, _] => {
                    let (mut a, b) = (parse_binary80(a), parse_binary80(b));
                    match operator {
                        "*" => a *= b,
                        "/" => a = a / b,
                        "+" => a += b,
                        _ => panic!("{line}"),
                    }
                    (3, binary80(a))
                }
                _ => panic!("{line}"),
            };
            assert_eq!(result, fields[operands..].join(" "), "{line}");
            lines += 1;
        }
        assert_eq!(lines, 458);
    }
}
