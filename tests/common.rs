#![allow(dead_code)]
use dec64_rs::Dec64;

pub const NAN: Dec64 = Dec64::NAN;
pub const NONNAN: Dec64 = Dec64::NAN; // C: 128 (0x80) is NAN.
pub const NANNAN: Dec64 = Dec64::new(128, -128); // 32896 = 0x8080.
pub const ZERO: Dec64 = Dec64::ZERO;
pub const ZIP: Dec64 = Dec64::new(0, -6); // 250 in core tests.
pub const ZIP1: Dec64 = Dec64::new(0, 1); // 1 in math/string tests.

pub const ONE: Dec64 = Dec64::ONE;
pub const TWO: Dec64 = Dec64::TWO;
pub const THREE: Dec64 = Dec64::new(3, 0);
pub const FOUR: Dec64 = Dec64::new(4, 0);
pub const FIVE: Dec64 = Dec64::new(5, 0);
pub const SIX: Dec64 = Dec64::new(6, 0);
pub const SEVEN: Dec64 = Dec64::new(7, 0);
pub const EIGHT: Dec64 = Dec64::new(8, 0);
pub const NINE: Dec64 = Dec64::new(9, 0);
pub const TEN: Dec64 = Dec64::new(10, 0);
pub const ELEVEN: Dec64 = Dec64::new(11, 0);
pub const HUNDRED: Dec64 = Dec64::new(100, 0);

pub const MINNUM: Dec64 = Dec64::new(1, -127);
pub const EPSILON: Dec64 = Dec64::new(1, -16);
pub const NEGATIVE_EPSILON: Dec64 = Dec64::new(-1, -16);

pub const CENT: Dec64 = Dec64::new(1, -2);
pub const HALF: Dec64 = Dec64::new(5, -1);
pub const ALMOST_ONE: Dec64 = Dec64::new(9999999999999999, -16);
pub const E: Dec64 = Dec64::new(27182818284590452, -16);
pub const PI: Dec64 = Dec64::new(31415926535897932, -16);
pub const HALF_PI: Dec64 = Dec64::new(15707963267948966, -16);

pub const MAXINT: Dec64 = Dec64::new(36028797018963967, 0);
pub const MAXINT_PLUS: Dec64 = Dec64::new(3602879701896397, 1);
pub const ONE_OVER_MAXINT: Dec64 = Dec64::new(27755575615628914, -33);
pub const MAXNUM: Dec64 = Dec64::new(36028797018963967, 127);
pub const GOOGOL: Dec64 = Dec64::new(1, 100);
pub const TWO_55: Dec64 = Dec64::new(36028797018963968, 0);

pub const NEGATIVE_MINNUM: Dec64 = Dec64::new(-1, -127);
pub const NEGATIVE_ONE: Dec64 = Dec64::NEGATIVE_ONE;
pub const NEGATIVE_TWO: Dec64 = Dec64::new(-2, 0);
pub const NEGATIVE_THREE: Dec64 = Dec64::new(-3, 0);
pub const NEGATIVE_FOUR: Dec64 = Dec64::new(-4, 0);
pub const NEGATIVE_FIVE: Dec64 = Dec64::new(-5, 0);
pub const NEGATIVE_SIX: Dec64 = Dec64::new(-6, 0);
pub const NEGATIVE_NINE: Dec64 = Dec64::new(-9, 0);
pub const NEGATIVE_PI: Dec64 = Dec64::new(-31415926535897932, -16);
pub const NEGATIVE_MAXINT: Dec64 = Dec64::new(-36028797018963968, 0);
pub const NEGATIVE_MAXINT_MINUS: Dec64 = Dec64::new(-3602879701896397, 1);
pub const NEGATIVE_MAXNUM: Dec64 = Dec64::new(-36028797018963968, 127);
pub const ALMOST_NEGATIVE_ONE: Dec64 = Dec64::new(-9999999999999999, -16);
