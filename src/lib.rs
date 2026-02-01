//! # DEC64
//!
//! Decimal floating point with 16 digits of precision and a 64-bit encoding.
//! The main entry point is [`Dec64`].
//!
//! ```rust
//! use dec64_rs::Dec64;
//!
//! let a: Dec64 = "0.1".parse().unwrap();
//! let b: Dec64 = "0.2".parse().unwrap();
//! assert_eq!(a + b, "0.3".parse().unwrap());
//! ```

/// A 64-bit decimal floating point number.
///
/// `value = coefficient * 10^exponent` with a 56-bit coefficient and 8-bit exponent.
///
/// # Basic Usage
///
/// Base-10 arithmetic can represent common decimal fractions exactly, with up to
/// **16 decimal digits** of precision.
///
/// ```
/// use dec64_rs::Dec64;
///
/// let a: Dec64 = "0.1".parse().unwrap();
/// let b: Dec64 = "0.2".parse().unwrap();
/// let c: Dec64 = "0.3".parse().unwrap();
/// assert_eq!(a + b, c);
///
/// let x = Dec64::from(123);
/// let y = Dec64::new(456, -2);
/// assert_eq!((x + y).to_string(), "127.56");
/// assert_eq!((x * y).to_string(), "560.88");
/// ```
///
/// # Special Values
///
/// `Dec64::NAN` represents invalid results (e.g. division by zero).
///
/// # Precision and Range
///
/// Coefficient range: `-36,028,797,018,963,968` to `36,028,797,018,963,967`.
/// Exponent range: `-127` to `127`.
///
/// # Math Functions
/// ```
/// use dec64_rs::Dec64;
///
/// let x = Dec64::PI;
/// let s = x.sin(); // ~0
/// assert!(s.abs() < Dec64::new(1, -10));
/// ```
///
/// # Formatting
///
/// The `Dec64Formatter` allows for customized output:
/// ```
/// use dec64_rs::{Dec64, Dec64Formatter, Mode};
///
/// let n = Dec64::new(1234567, -2); // 12345.67
/// let f = Dec64Formatter::new()
///     .separator(Some(','))
///     .places(4);
///
/// assert_eq!(f.format(n), "12,345.6700");
/// ```
///
/// Note: `Dec64Formatter` formats NaN as `"NaN"` (unlike the C reference).
///
/// # Traits
///
/// `Dec64` implements the standard numeric traits for ergonomic use:
/// `Add`, `Sub`, `Mul`, `Div`, `Rem`, `Neg`, the corresponding `*_Assign`
/// traits, `Sum`, `Product`, `Ord`, `Hash`, and `Default`.
///
/// Conversions are explicit: integer types use `From`, while floats use
/// `TryFrom<f64>` and return `Dec64Error::NonFiniteFloat` or
/// `Dec64Error::OutOfRange` on failure.
#[derive(Debug, Clone, Copy)]
pub struct Dec64(i64);

mod math;
pub mod rand;
pub mod string;

pub use rand::Dec64Rng;
pub use string::{Dec64Formatter, Mode};

/// Errors returned by checked operations and conversions.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Dec64Error {
    /// Input was NaN (including DEC64_NULL/TRUE/FALSE).
    NaN,
    /// Division by zero.
    DivideByZero,
    /// Input is outside the valid domain for the operation.
    Domain,
    /// Root index must be an integer.
    NonIntegerIndex,
    /// Negative radicand with an even root index.
    EvenRootOfNegative,
    /// Rounding place must be an integer power of 10.
    NonIntegerPlace,
    /// Result is outside the representable DEC64 range.
    OutOfRange,
    /// Float was NaN or infinite.
    NonFiniteFloat,
    /// Parsing failed.
    Parse,
}

impl Dec64 {
    /// The value 0.
    pub const ZERO: Dec64 = Dec64(0x000);
    /// The value 1.
    pub const ONE: Dec64 = Dec64(0x100);
    /// The value 2.
    pub const TWO: Dec64 = Dec64(0x200);
    /// The value -1.
    pub const NEGATIVE_ONE: Dec64 = Dec64(-0x100);

    /// The maximum possible coefficient value (36,028,797,018,963,967).
    pub const MAX_COEFF: i64 = 36_028_797_018_963_967;
    /// The minimum possible coefficient value (-36,028,797,018,963,968).
    pub const MIN_COEFF: i64 = -36_028_797_018_963_968;

    /// A null value (Not a Number with exponent -128 and coefficient 0).
    pub const NULL: Dec64 = Dec64(0x80);
    /// Boolean True value.
    pub const TRUE: Dec64 = Dec64(0x380);
    /// Boolean False value.
    pub const FALSE: Dec64 = Dec64(0x280);
    /// Not a Number (NaN).
    pub const NAN: Dec64 = Dec64(0x80);

    /// Euler's number (e).
    pub const E: Dec64 = Dec64(0x6092A113D8D574F0u64 as i64);
    /// 0.5.
    pub const HALF: Dec64 = Dec64(0x5FF);
    /// Pi / 2.
    pub const HALF_PI: Dec64 = Dec64(0x37CE4F32BB21A6F0u64 as i64);
    /// Pi.
    pub const PI: Dec64 = Dec64(0x6F9C9E6576434CF0u64 as i64);
    /// 2 * Pi.
    pub const TWO_PI: Dec64 = Dec64(0x165286144ADA42F1u64 as i64);

    /// Creates a new `Dec64` number from a coefficient and exponent.
    ///
    /// `value = coefficient * 10^exponent`
    ///
    /// If the coefficient exceeds the 56-bit range, it is automatically
    /// normalized by dividing by 10 and incrementing the exponent.
    pub const fn new(mut coefficient: i64, mut exponent: i8) -> Self {
        if exponent == -128 {
            return Dec64((coefficient << 8) | 0x80);
        }

        while coefficient > Self::MAX_COEFF || coefficient < Self::MIN_COEFF {
            if exponent == 127 {
                return Self::NAN;
            }
            let sign = if coefficient > 0 { 1 } else { -1 };
            let remainder = coefficient % 10;
            coefficient /= 10;
            if remainder.abs() >= 5 {
                coefficient += sign;
            }
            exponent += 1;
        }

        let shifted = coefficient << 8;
        let exp_bits = (exponent as u8) as i64;
        Dec64(shifted | exp_bits)
    }

    /// Returns the coefficient component of the number.
    pub const fn coefficient(&self) -> i64 {
        self.0 >> 8
    }

    /// Returns the exponent component of the number.
    pub const fn exponent(&self) -> i8 {
        self.0 as i8
    }

    /// Returns true if the number is NaN (Not a Number).
    pub fn is_nan(&self) -> bool {
        self.exponent() == -128
    }

    /// Returns true if the number is mathematically an integer.
    pub fn is_integer(&self) -> bool {
        if self.is_nan() {
            return false;
        }
        if self.is_zero() {
            return true;
        }
        self.is_integer_value()
    }

    /// Returns true if the number is mathematically zero.
    pub fn is_zero(&self) -> bool {
        self.coefficient() == 0 && !self.is_nan()
    }

    /// Returns true if the number is explicitly the `TRUE` constant.
    pub fn is_true(&self) -> bool {
        self.0 == Self::TRUE.0
    }

    /// Returns true if the number is explicitly the `FALSE` constant.
    pub fn is_false(&self) -> bool {
        self.0 == Self::FALSE.0
    }

    /// Returns true if this number is equal to another `Dec64`.
    pub fn is_equal(&self, other: &Self) -> bool {
        if self.is_nan() && other.is_nan() {
            return true;
        }
        if self.is_nan() || other.is_nan() {
            return false;
        }

        if self.is_zero() && other.is_zero() {
            return true;
        }
        if self.is_zero() || other.is_zero() {
            return false;
        }

        let c1 = self.coefficient();
        let e1 = self.exponent();
        let c2 = other.coefficient();
        let e2 = other.exponent();

        if e1 == e2 {
            return c1 == c2;
        }

        let diff = (e1 as i32) - (e2 as i32);

        if diff > 0 {
            compare_scaled(c1, diff, c2)
        } else {
            compare_scaled(c2, -diff, c1)
        }
    }

    /// Subtracts another `Dec64` from this one.
    pub fn subtract(&self, other: &Self) -> Self {
        if self.is_nan() || other.is_nan() {
            return Self::NAN;
        }

        let c2 = other.coefficient();
        let e2 = other.exponent();
        let neg_c2 = -c2;

        let c1 = self.coefficient();
        let e1 = self.exponent();

        if e1 == e2 {
            let sum = c1.checked_add(neg_c2);
            if let Some(s) = sum {
                if s >= Self::MIN_COEFF && s <= Self::MAX_COEFF {
                    return Self::new(s, e1);
                }
            }
            return fit_to_dec64(c1 as i128 + neg_c2 as i128, e1);
        }

        let diff = (e1 as i32) - (e2 as i32);
        if diff > 0 {
            scale_and_add(c1, diff, neg_c2, e2)
        } else {
            scale_and_add(neg_c2, -diff, c1, e1)
        }
    }

    /// Adds another `Dec64` to this one.
    pub fn add(&self, other: &Self) -> Self {
        if self.is_nan() || other.is_nan() {
            return Self::NAN;
        }

        let c1 = self.coefficient();
        let e1 = self.exponent();
        let c2 = other.coefficient();
        let e2 = other.exponent();

        if e1 == e2 {
            let sum = c1.checked_add(c2);
            if let Some(s) = sum {
                if s >= Self::MIN_COEFF && s <= Self::MAX_COEFF {
                    return Self::new(s, e1);
                }
            }
            return fit_to_dec64(c1 as i128 + c2 as i128, e1);
        }

        let diff = (e1 as i32) - (e2 as i32);
        if diff > 0 {
            scale_and_add(c1, diff, c2, e2)
        } else {
            scale_and_add(c2, -diff, c1, e1)
        }
    }

    /// Multiplies this `Dec64` by another.
    pub fn multiply(&self, other: &Self) -> Self {
        if self.is_nan() || other.is_nan() {
            return Self::NAN;
        }

        let c1 = self.coefficient();
        let e1 = self.exponent();
        let c2 = other.coefficient();
        let e2 = other.exponent();

        let prod = (c1 as i128) * (c2 as i128);

        let exp_sum = (e1 as i32) + (e2 as i32);

        fit_to_dec64_extended(prod, exp_sum)
    }

    /// Divides this `Dec64` by another.
    pub fn divide(&self, other: &Self) -> Self {
        if self.is_nan() || other.is_nan() {
            return Self::NAN;
        }
        if other.is_zero() {
            return Self::NAN;
        }
        if self.is_zero() {
            return Self::ZERO;
        }

        let c1 = self.coefficient();
        let e1 = self.exponent();
        let c2 = other.coefficient();
        let e2 = other.exponent();

        let mut dividend = c1 as i128;
        let mut scale_log = 0;
        while scale_log < 34 && dividend.abs() < 10_000_000_000_000_000_000_000_000_000_000_000i128
        {
            dividend *= 10;
            scale_log += 1;
        }

        let divisor = c2 as i128;
        let quotient = dividend / divisor;
        let exp_res = (e1 as i32) - (e2 as i32) - (scale_log as i32);

        fit_to_dec64_extended(quotient, exp_res)
    }

    /// Returns true if this number is less than another `Dec64`.
    pub fn is_less(&self, other: &Self) -> bool {
        if self.is_nan() && other.is_nan() {
            return false;
        }
        if self.is_nan() {
            return false;
        }
        if other.is_nan() {
            return true;
        }

        let c1 = self.coefficient();

        let c2 = other.coefficient();

        let s1 = c1.signum();

        let s2 = c2.signum();

        if s1 != s2 {
            return c1 < c2;
        }

        if c1 == 0 && c2 == 0 {
            return false;
        }

        let e1 = self.exponent();

        let e2 = other.exponent();

        if e1 == e2 {
            return c1 < c2;
        }

        let diff = (e1 as i32) - (e2 as i32);

        if diff > 0 {
            compare_scaled_ordering(c1, diff, c2) == std::cmp::Ordering::Less
        } else {
            compare_scaled_ordering(c2, -diff, c1) == std::cmp::Ordering::Greater
        }
    }

    /// Returns the ordering between self and other.
    pub fn compare(&self, other: &Self) -> std::cmp::Ordering {
        if self.is_nan() {
            if other.is_nan() {
                return std::cmp::Ordering::Equal;
            }
            return std::cmp::Ordering::Greater;
        }
        if other.is_nan() {
            return std::cmp::Ordering::Less;
        }

        if self.is_equal(other) {
            return std::cmp::Ordering::Equal;
        }

        if self.is_less(other) {
            return std::cmp::Ordering::Less;
        }

        std::cmp::Ordering::Greater
    }

    /// Returns the absolute value of the number.
    pub fn abs(&self) -> Self {
        if self.is_nan() {
            return Self::NAN;
        }

        if self.coefficient() >= 0 {
            *self
        } else {
            self.neg()
        }
    }

    /// Returns the negation of the number (-x).
    pub fn neg(&self) -> Self {
        if self.is_nan() {
            return Self::NAN;
        }

        if self.is_zero() {
            return *self;
        }

        let c = self.coefficient();

        if c == Self::MIN_COEFF {
            fit_to_dec64(-(c as i128), self.exponent())
        } else {
            Self::new(-c, self.exponent())
        }
    }

    /// Returns the signum of the number (-1, 0, or 1).
    pub fn signum(&self) -> Self {
        if self.is_nan() {
            return Self::NAN;
        }

        if self.is_zero() {
            return Self::ZERO;
        }

        if self.coefficient() > 0 {
            Self::ONE
        } else {
            Self::NEGATIVE_ONE
        }
    }

    /// Increments the number by 1.
    pub fn inc(&self) -> Self {
        self.add(&Self::ONE)
    }

    /// Decrements the number by 1.
    pub fn dec(&self) -> Self {
        self.subtract(&Self::ONE)
    }

    /// Normalizes the number representation.
    ///
    /// This reduces the exponent if the coefficient has trailing zeros, or increases it if the coefficient is too large.
    /// However, DEC64 spec says "Normalization is not required, and is usually not desired."
    pub fn normal(&self) -> Self {
        if self.is_nan() || self.is_zero() {
            return *self;
        }

        let mut c = self.coefficient();
        let mut e = self.exponent();

        if e == 0 {
            return *self;
        }

        if e > 0 {
            while e > 0 {
                if c > Self::MAX_COEFF / 10 || c < Self::MIN_COEFF / 10 {
                    break;
                }
                c *= 10;
                e -= 1;
            }
        } else {
            while e < 0 {
                if c % 10 != 0 {
                    break;
                }
                c /= 10;
                e += 1;
            }
        }

        Self::new(c, e)
    }

    /// Returns the largest integer less than or equal to the number.
    pub fn floor(&self) -> Self {
        self.round_to_integer(false)
    }

    /// Returns the smallest integer greater than or equal to the number.
    pub fn ceiling(&self) -> Self {
        self.round_to_integer(true)
    }

    fn round_to_integer(&self, ceil: bool) -> Self {
        if self.is_nan() {
            return Self::NAN;
        }

        if self.is_zero() {
            return *self;
        }

        let c = self.coefficient();
        let e = self.exponent();

        if e >= 0 {
            return *self;
        }

        // If exp is very small, number is < 1.
        if e <= -18 {
            // |val| < 1.

            if c > 0 {
                // 0 < val < 1.
                // Floor: 0. Ceil: 1.

                if ceil {
                    return Self::ONE;
                } else {
                    return Self::ZERO;
                }
            } else {
                if ceil {
                    return Self::ZERO;
                } else {
                    return Self::NEGATIVE_ONE;
                }
            }
        }

        // -17 <= e <= -1.
        // Divisor fits in i64.
        let scale = 10i64.pow((-e) as u32);
        let q = c / scale;
        let r = c % scale;
        if r == 0 {
            return Self::new(q, 0);
        }

        if ceil {
            if c > 0 {
                Self::new(q + 1, 0)
            } else {
                Self::new(q, 0)
            }
        } else {
            if c > 0 {
                Self::new(q, 0)
            } else {
                Self::new(q - 1, 0)
            }
        }
    }

    /// Returns the integer part of the division result.
    pub fn integer_divide(&self, other: &Self) -> Self {
        self.divide(other).floor()
    }

    /// Returns the remainder of the division.
    pub fn modulo(&self, other: &Self) -> Self {
        let q = self.integer_divide(other);

        self.subtract(&other.multiply(&q))
    }

    /// Rounds the number to the nearest multiple of `place`.
    ///
    /// `place` should be a power of 10 (e.g., 0.01, 1, 100).
    pub fn round(&self, place: &Self) -> Self {
        if self.is_nan() || place.is_nan() {
            return Self::NAN;
        }

        if !place.is_integer_value() {
            return Self::NAN;
        }

        let target_exp_val = place.to_i64();

        // Check reasonable range for exponent i8
        if target_exp_val > 127 || target_exp_val < -128 {
            return Self::NAN;
        }

        let target_exp = target_exp_val as i8;
        let c = self.coefficient();
        let e = self.exponent();

        if e == target_exp {
            return *self;
        }

        let diff = (e as i32) - (target_exp as i32);

        if diff >= 0 {
            // Increasing precision. Multiply coeff by 10^diff.
            if diff >= 20 {
                return Self::NAN; // Overflow likely
            }

            let scale = 10i128.pow(diff as u32);
            let new_c = (c as i128) * scale;
            fit_to_dec64(new_c, target_exp)
        } else {
            let abs_diff = -diff;
            if abs_diff >= 20 {
                return Self::new(0, target_exp);
            }

            let scale = 10i128.pow(abs_diff as u32);
            let c_i128 = c as i128;
            let rem = c_i128 % scale;
            let mut q = c_i128 / scale;

            let threshold = scale / 2;
            let abs_rem = rem.abs();

            if abs_rem > threshold {
                if q >= 0 {
                    q += 1;
                } else {
                    q -= 1;
                }
            } else if abs_rem == threshold {
                if q >= 0 {
                    q += 1;
                } else {
                    q -= 1;
                }
            }

            fit_to_dec64(q, target_exp)
        }
    }

    fn is_integer_value(&self) -> bool {
        // A number is an integer if its normalized exponent is >= 0.
        self.normal().exponent() >= 0
    }

    fn to_i64(&self) -> i64 {
        let n = self.normal();
        let c = n.coefficient();
        let e = n.exponent();

        if e >= 0 {
            if e >= 19 {
                return 0;
            }
            let scale = 10i64.pow(e as u32);
            c.saturating_mul(scale)
        } else {
            if e <= -19 {
                return 0;
            }
            let scale = 10i64.pow((-e) as u32);
            c / scale
        }
    }

    /// Returns Ok(self) if not NaN, otherwise the provided error.
    ///
    /// Useful for turning NaN-returning operations into checked variants.
    pub fn not_nan_or(self, err: Dec64Error) -> Result<Self, Dec64Error> {
        if self.is_nan() { Err(err) } else { Ok(self) }
    }

    /// Checked add. Returns an error instead of NaN.
    pub fn checked_add(&self, other: &Self) -> Result<Self, Dec64Error> {
        if self.is_nan() || other.is_nan() {
            return Err(Dec64Error::NaN);
        }
        self.add(other).not_nan_or(Dec64Error::OutOfRange)
    }

    /// Checked subtract. Returns an error instead of NaN.
    pub fn checked_subtract(&self, other: &Self) -> Result<Self, Dec64Error> {
        if self.is_nan() || other.is_nan() {
            return Err(Dec64Error::NaN);
        }
        self.subtract(other).not_nan_or(Dec64Error::OutOfRange)
    }

    /// Checked multiply. Returns an error instead of NaN.
    pub fn checked_multiply(&self, other: &Self) -> Result<Self, Dec64Error> {
        if self.is_nan() || other.is_nan() {
            return Err(Dec64Error::NaN);
        }
        self.multiply(other).not_nan_or(Dec64Error::OutOfRange)
    }

    /// Checked divide. Returns an error instead of NaN.
    ///
    /// Returns `DivideByZero` when `other` is zero.
    pub fn checked_divide(&self, other: &Self) -> Result<Self, Dec64Error> {
        if self.is_nan() || other.is_nan() {
            return Err(Dec64Error::NaN);
        }
        if other.is_zero() {
            return Err(Dec64Error::DivideByZero);
        }
        self.divide(other).not_nan_or(Dec64Error::OutOfRange)
    }

    /// Checked modulo. Returns an error instead of NaN.
    ///
    /// Returns `DivideByZero` when `other` is zero.
    pub fn checked_modulo(&self, other: &Self) -> Result<Self, Dec64Error> {
        if self.is_nan() || other.is_nan() {
            return Err(Dec64Error::NaN);
        }
        if other.is_zero() {
            return Err(Dec64Error::DivideByZero);
        }
        self.modulo(other).not_nan_or(Dec64Error::OutOfRange)
    }

    /// Checked integer division. Returns an error instead of NaN.
    ///
    /// Returns `DivideByZero` when `other` is zero.
    pub fn checked_integer_divide(&self, other: &Self) -> Result<Self, Dec64Error> {
        if self.is_nan() || other.is_nan() {
            return Err(Dec64Error::NaN);
        }
        if other.is_zero() {
            return Err(Dec64Error::DivideByZero);
        }
        self.integer_divide(other)
            .not_nan_or(Dec64Error::OutOfRange)
    }

    /// Checked negation. Returns an error instead of NaN.
    pub fn checked_neg(&self) -> Result<Self, Dec64Error> {
        if self.is_nan() {
            return Err(Dec64Error::NaN);
        }
        Ok(self.neg())
    }

    /// Checked absolute value. Returns an error instead of NaN.
    pub fn checked_abs(&self) -> Result<Self, Dec64Error> {
        if self.is_nan() {
            return Err(Dec64Error::NaN);
        }
        Ok(self.abs())
    }

    /// Checked floor. Returns an error instead of NaN.
    pub fn checked_floor(&self) -> Result<Self, Dec64Error> {
        if self.is_nan() {
            return Err(Dec64Error::NaN);
        }
        Ok(self.floor())
    }

    /// Checked ceiling. Returns an error instead of NaN.
    pub fn checked_ceiling(&self) -> Result<Self, Dec64Error> {
        if self.is_nan() {
            return Err(Dec64Error::NaN);
        }
        Ok(self.ceiling())
    }

    /// Checked rounding. Returns an error instead of NaN.
    ///
    /// `place` must be an integer power of 10.
    pub fn checked_round(&self, place: &Self) -> Result<Self, Dec64Error> {
        if self.is_nan() || place.is_nan() {
            return Err(Dec64Error::NaN);
        }
        if !place.is_integer_value() {
            return Err(Dec64Error::NonIntegerPlace);
        }
        self.round(place).not_nan_or(Dec64Error::OutOfRange)
    }
}

impl std::str::FromStr for Dec64 {
    type Err = Dec64Error;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let s = s.trim();
        if s.is_empty() {
            return Err(Dec64Error::Parse);
        }

        if s.eq_ignore_ascii_case("nan") {
            return Ok(Dec64::NAN);
        }

        let mut chars = s.chars().peekable();
        let mut sign = 1;

        if let Some(&c) = chars.peek() {
            if c == '-' {
                sign = -1;
                chars.next();
            } else if c == '+' {
                chars.next();
            }
        }

        let mut coefficient: i64 = 0;
        let mut exponent: i64 = 0;
        let mut digits_count = 0;
        let mut point_seen = false;
        let mut valid_digit_seen = false;

        while let Some(&c) = chars.peek() {
            if c == '.' {
                if point_seen {
                    return Err(Dec64Error::Parse);
                }
                point_seen = true;
                chars.next();
            } else if c == 'e' || c == 'E' {
                break;
            } else if let Some(digit) = c.to_digit(10) {
                valid_digit_seen = true;
                if digits_count < 18 {
                    coefficient = coefficient * 10 + (digit as i64);
                    digits_count += 1;
                    if point_seen {
                        exponent -= 1;
                    }
                } else {
                    if !point_seen {
                        exponent += 1;
                    }
                }
                chars.next();
            } else if c == '_' || c == ',' {
                chars.next();
            } else {
                return Err(Dec64Error::Parse);
            }
        }

        if !valid_digit_seen {
            return Err(Dec64Error::Parse);
        }

        if let Some(&c) = chars.peek() {
            if c == 'e' || c == 'E' {
                chars.next();
                let mut exp_str = String::new();
                if let Some(&sign_c) = chars.peek() {
                    if sign_c == '-' || sign_c == '+' {
                        exp_str.push(sign_c);
                        chars.next();
                    }
                }
                while let Some(c) = chars.next() {
                    exp_str.push(c);
                }
                if exp_str.is_empty() {
                    return Err(Dec64Error::Parse);
                }
                let explicit_exp: i64 = exp_str.parse().map_err(|_| Dec64Error::Parse)?;
                exponent += explicit_exp;
            } else {
                return Err(Dec64Error::Parse);
            }
        }

        coefficient *= sign;

        if exponent > 2_000_000_000 {
            return Ok(Dec64::NAN);
        }
        if exponent < -2_000_000_000 {
            return Ok(Dec64::ZERO);
        }

        Ok(fit_to_dec64_extended(coefficient as i128, exponent as i32))
    }
}

fn compare_scaled_ordering(coeff: i64, power: i32, other_coeff: i64) -> std::cmp::Ordering {
    if power >= 30 {
        if coeff > 0 {
            return std::cmp::Ordering::Greater;
        }
        if coeff < 0 {
            return std::cmp::Ordering::Less;
        }
        return 0.cmp(&other_coeff);
    }

    let scale = 10u128.pow(power as u32);
    let lhs = (coeff as i128) * (scale as i128);
    lhs.cmp(&(other_coeff as i128))
}

impl PartialOrd for Dec64 {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.compare(other))
    }
}

impl Ord for Dec64 {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        self.compare(other)
    }
}

impl std::hash::Hash for Dec64 {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        if self.is_nan() {
            Dec64::NAN.0.hash(state);
            return;
        }
        if self.is_zero() {
            Dec64::ZERO.0.hash(state);
            return;
        }
        let n = self.normal();
        n.0.hash(state);
    }
}

impl std::convert::TryFrom<Dec64> for i64 {
    type Error = ();

    fn try_from(value: Dec64) -> Result<Self, Self::Error> {
        if value.is_nan() {
            return Err(());
        }

        let n = value.normal();
        let c = n.coefficient();
        let e = n.exponent();

        if e == 0 {
            return Ok(c);
        }
        if e > 0 {
            if c == 0 {
                return Ok(0);
            }
            if e >= 19 {
                return Err(());
            }
            let scale = 10i64.pow(e as u32);
            c.checked_mul(scale).ok_or(())
        } else {
            if e <= -19 {
                return Ok(0);
            }
            let scale = 10i64.pow((-e) as u32);
            Ok(c / scale)
        }
    }
}

impl From<Dec64> for f64 {
    fn from(value: Dec64) -> Self {
        if value.is_nan() {
            return f64::NAN;
        }
        let c = value.coefficient() as f64;
        let e = value.exponent() as i32;
        c * 10f64.powi(e)
    }
}

fn fit_to_dec64_extended(mut coeff: i128, mut exp: i32) -> Dec64 {
    const MAX: i128 = 36_028_797_018_963_967;
    const MIN: i128 = -36_028_797_018_963_968;

    if coeff == 0 {
        return Dec64::ZERO; // Exponent doesn't matter for zero.
    }

    while exp < -127 {
        if coeff == 0 {
            return Dec64::ZERO;
        }

        let sign = if coeff > 0 { 1 } else { -1 };
        let remainder = coeff % 10;
        coeff /= 10;
        if remainder.abs() >= 5 {
            coeff += sign;
        }
        exp += 1;
    }

    while exp > 127 {
        if coeff > MAX / 10 || coeff < MIN / 10 {
            return Dec64::NAN;
        }
        coeff *= 10;
        exp -= 1;
    }

    fit_to_dec64(coeff, exp as i8)
}

fn compare_scaled(coeff: i64, power: i32, other_coeff: i64) -> bool {
    if power >= 30 {
        return false;
    }

    let scale = 10u128.pow(power as u32);
    let lhs = (coeff as i128) * (scale as i128);
    lhs == (other_coeff as i128)
}

fn scale_and_add(c_large: i64, diff: i32, c_small: i64, target_exp: i8) -> Dec64 {
    if c_large == 0 {
        return Dec64::new(c_small, target_exp);
    }

    if diff >= 20 {
        let result_exp = (target_exp as i32 + diff) as i8;
        return Dec64::new(c_large, result_exp);
    }

    let scale = 10u128.pow(diff as u32);
    let lhs = (c_large as i128) * (scale as i128);
    let sum = lhs + (c_small as i128);

    fit_to_dec64(sum, target_exp)
}

fn fit_to_dec64(mut coeff: i128, mut exp: i8) -> Dec64 {
    const MAX: i128 = 36_028_797_018_963_967;
    const MIN: i128 = -36_028_797_018_963_968;

    if coeff == 0 {
        return Dec64::new(0, exp);
    }

    while coeff > MAX || coeff < MIN {
        let sign = if coeff > 0 { 1 } else { -1 };
        let remainder = coeff % 10;

        coeff = coeff / 10;

        if remainder.abs() >= 5 {
            coeff += sign;
        }

        if exp == 127 {
            return Dec64::NAN;
        }
        exp += 1;
    }

    Dec64::new(coeff as i64, exp)
}

impl std::ops::Add for Dec64 {
    type Output = Self;
    fn add(self, other: Self) -> Self {
        Dec64::add(&self, &other)
    }
}

impl std::ops::Sub for Dec64 {
    type Output = Self;
    fn sub(self, other: Self) -> Self {
        Dec64::subtract(&self, &other)
    }
}

impl Eq for Dec64 {}

impl PartialEq for Dec64 {
    fn eq(&self, other: &Self) -> bool {
        self.is_equal(other)
    }
}

impl std::ops::Mul for Dec64 {
    type Output = Self;
    fn mul(self, other: Self) -> Self {
        Dec64::multiply(&self, &other)
    }
}

impl std::ops::Div for Dec64 {
    type Output = Self;
    fn div(self, other: Self) -> Self {
        Dec64::divide(&self, &other)
    }
}

impl std::ops::Rem for Dec64 {
    type Output = Self;
    fn rem(self, other: Self) -> Self {
        self.modulo(&other)
    }
}

impl std::ops::Neg for Dec64 {
    type Output = Self;
    fn neg(self) -> Self {
        Dec64::neg(&self)
    }
}

impl std::ops::AddAssign for Dec64 {
    fn add_assign(&mut self, other: Self) {
        *self = self.add(&other);
    }
}

impl std::ops::SubAssign for Dec64 {
    fn sub_assign(&mut self, other: Self) {
        *self = self.subtract(&other);
    }
}

impl std::ops::MulAssign for Dec64 {
    fn mul_assign(&mut self, other: Self) {
        *self = self.multiply(&other);
    }
}

impl std::ops::DivAssign for Dec64 {
    fn div_assign(&mut self, other: Self) {
        *self = self.divide(&other);
    }
}

impl std::ops::RemAssign for Dec64 {
    fn rem_assign(&mut self, other: Self) {
        *self = self.modulo(&other);
    }
}

impl std::iter::Sum for Dec64 {
    fn sum<I: Iterator<Item = Self>>(iter: I) -> Self {
        iter.fold(Dec64::ZERO, |acc, x| acc + x)
    }
}

impl std::iter::Product for Dec64 {
    fn product<I: Iterator<Item = Self>>(iter: I) -> Self {
        iter.fold(Dec64::ONE, |acc, x| acc * x)
    }
}

impl Default for Dec64 {
    fn default() -> Self {
        Dec64::ZERO
    }
}

impl From<i64> for Dec64 {
    fn from(n: i64) -> Self {
        if n >= Dec64::MIN_COEFF && n <= Dec64::MAX_COEFF {
            Dec64::new(n, 0)
        } else {
            fit_to_dec64(n as i128, 0)
        }
    }
}

impl From<u64> for Dec64 {
    fn from(n: u64) -> Self {
        if n <= Dec64::MAX_COEFF as u64 {
            Dec64::new(n as i64, 0)
        } else {
            fit_to_dec64(n as i128, 0)
        }
    }
}

impl From<i32> for Dec64 {
    fn from(n: i32) -> Self {
        Dec64::new(n as i64, 0)
    }
}

impl From<u32> for Dec64 {
    fn from(n: u32) -> Self {
        Dec64::new(n as i64, 0)
    }
}

impl TryFrom<f64> for Dec64 {
    type Error = Dec64Error;

    /// Converts a finite `f64` using the string parser.
    ///
    /// Returns `NonFiniteFloat` for NaN/inf and `OutOfRange` when the value is
    /// outside the DEC64 range.
    fn try_from(n: f64) -> Result<Self, Self::Error> {
        if n.is_nan() || n.is_infinite() {
            return Err(Dec64Error::NonFiniteFloat);
        }
        let s = n.to_string();
        let value = s.parse::<Dec64>()?;
        if value.is_nan() {
            return Err(Dec64Error::OutOfRange);
        }
        Ok(value)
    }
}

impl std::fmt::Display for Dec64 {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let formatter = string::Dec64Formatter::new();
        formatter.format_to(f, *self)
    }
}
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_constants() {
        assert!(Dec64::ZERO.is_zero());
        assert!(!Dec64::ONE.is_zero());
        assert!(Dec64::NAN.is_nan());
        assert!(Dec64::TRUE.is_true());
        assert!(!Dec64::FALSE.is_true());
        assert!(Dec64::FALSE.is_false());
        assert!(!Dec64::TRUE.is_false());
        assert_eq!(Dec64::ZERO.coefficient(), 0);
        assert_eq!(Dec64::ONE.coefficient(), 1);
        assert_eq!(Dec64::ONE.exponent(), 0);
    }

    #[test]
    fn test_equality() {
        let zero = Dec64::ZERO;
        let zip = Dec64::new(0, -6);
        assert!(zero.is_equal(&zip));
        assert_eq!(zero, zip);

        let one = Dec64::ONE;
        let ten_e_minus_1 = Dec64::new(10, -1);
        assert_eq!(one, ten_e_minus_1);

        let nan = Dec64::NAN;
        assert!(nan.is_equal(&nan));

        let val1 = Dec64::new(1, -1);
        let val2 = Dec64::new(10, -2);
        assert_eq!(val1, val2);
    }

    #[test]
    fn test_add() {
        let one = Dec64::ONE;
        let two = Dec64::TWO;
        let three = Dec64::new(3, 0);

        assert_eq!(one + one, two);
        assert_eq!(one + two, three);

        let p1 = Dec64::new(1, -1);
        let p2 = Dec64::new(2, -1);
        let p3 = Dec64::new(3, -1);
        assert_eq!(p1 + p2, p3);

        let max_int = Dec64::new(Dec64::MAX_COEFF, 0);
        let plus_one = max_int + one;
        assert_eq!(plus_one.coefficient(), 3602879701896397);
        assert_eq!(plus_one.exponent(), 1);
    }

    #[test]
    fn test_subtract() {
        let one = Dec64::ONE;
        let two = Dec64::TWO;
        assert_eq!(two - one, one);

        let zero = Dec64::ZERO;
        assert_eq!(one - one, zero);

        // 0.3 - 0.1 = 0.2
        let p3 = Dec64::new(3, -1);
        let p1 = Dec64::new(1, -1);
        let p2 = Dec64::new(2, -1);
        assert_eq!(p3 - p1, p2);
    }

    #[test]
    fn test_scale_add() {
        let v1 = Dec64::new(1, 1);
        let v2 = Dec64::new(1, 0);
        let res = v1 + v2;
        assert_eq!(res.coefficient(), 11);
        assert_eq!(res.exponent(), 0);

        let big = Dec64::new(1, 16);
        let small = Dec64::new(1, -1);
        let sum = big + small;

        assert_eq!(sum, big);

        let ten = Dec64::new(1, 1);
        let half = Dec64::new(5, -1);
        let res = ten + half;
        assert_eq!(res.coefficient(), 105);
        assert_eq!(res.exponent(), -1);
    }

    #[test]
    fn test_multiply() {
        let two = Dec64::TWO;
        let three = Dec64::new(3, 0);
        let six = Dec64::new(6, 0);
        assert_eq!(two * three, six);

        // 2.5 * 4 = 10
        let v1 = Dec64::new(25, -1);
        let v2 = Dec64::new(4, 0);
        let p = v1 * v2;
        assert_eq!(p, Dec64::new(10, 0));

        let max = Dec64::new(Dec64::MAX_COEFF, 0);
        let res = max * two;
        assert_eq!(res.exponent(), 1);
    }

    #[test]
    fn test_divide() {
        let one = Dec64::ONE;
        let two = Dec64::TWO;
        let half = Dec64::new(5, -1);

        assert_eq!(one / two, half);

        let ten = Dec64::new(10, 0);
        let three = Dec64::new(3, 0);
        let res = ten / three;
        assert_eq!(res.exponent(), -16);
        assert_eq!(res.coefficient(), 33333333333333333);

        assert!((one / Dec64::ZERO).is_nan());
    }

    #[test]
    fn test_ordering() {
        let one = Dec64::ONE;
        let two = Dec64::TWO;
        let neg_one = Dec64::NEGATIVE_ONE;

        assert!(one < two);
        assert!(neg_one < one);
        assert!(!(two < one));
        assert!(!(one < one));

        let p1 = Dec64::new(1, -1);
        let p2 = Dec64::new(2, -1);
        assert!(p1 < p2);

        let v1 = Dec64::new(1, 1);
        let v2 = Dec64::new(100, -1);
        assert!(!(v1 < v2));
        assert!(v1 <= v2);

        assert!(Dec64::ZERO < one);
        assert!(Dec64::ZERO > neg_one);
    }

    #[test]
    fn test_display() {
        let n = Dec64::new(123, -2);
        assert_eq!(format!("{}", n), "1.23");
        let z = Dec64::ZERO;
        assert_eq!(format!("{}", z), "0");
        let nan = Dec64::NAN;
        assert_eq!(format!("{}", nan), "NaN");

        let sci = Dec64::new(123, 10);
        assert_eq!(format!("{}", sci), "1230000000000");

        let big = Dec64::new(1, 25);
        assert_eq!(format!("{}", big), "1e25");
    }

    #[test]
    fn test_random() {
        let mut rng = Dec64Rng::default();
        let r1 = rng.next();
        let r2 = rng.next();

        assert!(r1 >= Dec64::ZERO && r1 < Dec64::ONE);
        assert!(r2 >= Dec64::ZERO && r2 < Dec64::ONE);
        assert!(r1 != r2);
    }

    #[test]
    fn test_math() {
        fn is_close(a: Dec64, b: Dec64) -> bool {
            if a.is_nan() && b.is_nan() {
                return true;
            }
            if a.is_nan() || b.is_nan() {
                return false;
            }
            let diff = (a - b).abs();
            diff < Dec64::new(1, -14)
        }

        assert_eq!(Dec64::new(4, 0).sqrt(), Dec64::TWO);

        assert_eq!(Dec64::ZERO.sin(), Dec64::ZERO);
        assert!(is_close(Dec64::HALF_PI.sin(), Dec64::ONE));

        assert_eq!(Dec64::ZERO.cos(), Dec64::ONE);
        assert!(is_close(Dec64::PI.cos(), Dec64::NEGATIVE_ONE));

        assert_eq!(Dec64::ZERO.tan(), Dec64::ZERO);

        assert_eq!(Dec64::ZERO.exp(), Dec64::ONE);
        assert!(is_close(Dec64::ONE.exp(), Dec64::E));

        assert_eq!(Dec64::ONE.log(), Dec64::ZERO);
        assert!(is_close(Dec64::E.log(), Dec64::ONE));

        // asin(1) = pi/2
        assert_eq!(Dec64::ONE.asin(), Dec64::HALF_PI);

        // acos(1) = 0
        assert_eq!(Dec64::ONE.acos(), Dec64::ZERO);

        // atan(0) = 0
        assert_eq!(Dec64::ZERO.atan(), Dec64::ZERO);

        // 2^3 = 8
        let two = Dec64::TWO;
        let three = Dec64::new(3, 0);
        assert_eq!(two.raise(three), Dec64::new(8, 0));

        assert_eq!(Dec64::new(5, 0).factorial(), Dec64::new(120, 0));
    }

    #[test]
    fn test_from_str() {
        use std::str::FromStr;

        let n = Dec64::from_str("123").unwrap();
        assert_eq!(n, Dec64::new(123, 0));

        let n = Dec64::from_str("12.3").unwrap();
        assert_eq!(n, Dec64::new(123, -1));

        let n = Dec64::from_str("1e2").unwrap();
        assert_eq!(n, Dec64::new(1, 2));

        let n = Dec64::from_str("-0.01").unwrap();
        assert_eq!(n, Dec64::new(-1, -2));

        // 123e-2 * 10^-1 = 123e-3.
        let n = Dec64::from_str("1.23e-1").unwrap();
        assert_eq!(n, Dec64::new(123, -3));

        assert!(Dec64::from_str("nan").unwrap().is_nan());
        assert!(Dec64::from_str("invalid").is_err());
    }

    #[test]
    fn test_unary_ops() {
        let one = Dec64::ONE;
        let neg_one = Dec64::NEGATIVE_ONE;
        let zero = Dec64::ZERO;

        assert_eq!(-one, neg_one);
        assert_eq!(-neg_one, one);
        assert_eq!(-zero, zero);

        assert_eq!(neg_one.abs(), one);
        assert_eq!(one.abs(), one);
        assert_eq!(zero.abs(), zero);

        assert_eq!(one.signum(), one);
        assert_eq!(neg_one.signum(), neg_one);
        assert_eq!(zero.signum(), zero);

        assert_eq!(zero.inc(), one);
        assert_eq!(one.dec(), zero);
        assert_eq!(neg_one.inc(), zero);
        assert_eq!(zero.dec(), neg_one);

        let min = Dec64::new(Dec64::MIN_COEFF, 0);
        let neg_min = -min;
        assert_eq!(neg_min.exponent(), 1);
        assert!(neg_min.coefficient() > 0);
    }

    #[test]
    fn test_normal() {
        let v1 = Dec64::new(1, 1);
        assert_eq!(v1.normal(), Dec64::new(10, 0));

        let v2 = Dec64::new(10, -1);
        assert_eq!(v2.normal(), Dec64::new(1, 0));

        let v3 = Dec64::new(12300, -4);
        assert_eq!(v3.normal(), Dec64::new(123, -2));

        let v4 = Dec64::new(123, -2);
        assert_eq!(v4.normal(), v4);

        let max = Dec64::new(Dec64::MAX_COEFF, 1);
        assert_eq!(max.normal(), max);
    }

    #[test]
    fn test_floor_ceiling() {
        let one = Dec64::ONE;
        assert_eq!(one.floor(), one);
        assert_eq!(one.ceiling(), one);

        // 1.5 -> floor 1, ceil 2
        let one_half = Dec64::new(15, -1);
        assert_eq!(one_half.floor(), one);
        assert_eq!(one_half.ceiling(), Dec64::TWO);

        // -1.5 -> floor -2, ceil -1
        let neg_one_half = Dec64::new(-15, -1);
        assert_eq!(neg_one_half.floor(), Dec64::new(-2, 0));
        assert_eq!(neg_one_half.ceiling(), Dec64::NEGATIVE_ONE);

        // Small numbers
        let small = Dec64::new(1, -100); // 1e-100
        assert_eq!(small.floor(), Dec64::ZERO);
        assert_eq!(small.ceiling(), Dec64::ONE);

        let neg_small = Dec64::new(-1, -100);
        assert_eq!(neg_small.floor(), Dec64::NEGATIVE_ONE);
        assert_eq!(neg_small.ceiling(), Dec64::ZERO);

        // exact boundary logic
        // 1.0 (10e-1) -> 1
        let one_alias = Dec64::new(10, -1);
        assert_eq!(one_alias.floor(), Dec64::new(1, 0));
        assert_eq!(one_alias.ceiling(), Dec64::new(1, 0));
    }

    #[test]
    fn test_int_div_mod() {
        // 5 % 3 = 2
        let five = Dec64::new(5, 0);
        let three = Dec64::new(3, 0);
        let two = Dec64::new(2, 0);

        assert_eq!(five % three, two);

        // -5 % 3 = 1
        let neg_five = Dec64::new(-5, 0);
        let one = Dec64::ONE;
        assert_eq!(neg_five % three, one);

        // 5 % -3 = -1
        let neg_three = Dec64::new(-3, 0);
        let neg_one = Dec64::NEGATIVE_ONE;
        assert_eq!(five % neg_three, neg_one);
    }

    #[test]
    fn test_round() {
        // round(pi, -2) -> 3.14
        let pi_approx = Dec64::new(314159, -5); // 3.14159
        let place = Dec64::new(-2, 0);

        let res = pi_approx.round(&place);
        assert_eq!(res, Dec64::new(314, -2));

        // round(pi, 0) -> 3
        let place_zero = Dec64::ZERO;
        let res_int = pi_approx.round(&place_zero);
        assert_eq!(res_int, Dec64::new(3, 0));

        // round(3.5, 0) -> 4
        let three_half = Dec64::new(35, -1);
        assert_eq!(three_half.round(&place_zero), Dec64::new(4, 0));

        // round(2.5, 0) -> 3 (Away from zero)
        let two_half = Dec64::new(25, -1);
        assert_eq!(two_half.round(&place_zero), Dec64::new(3, 0));
    }

    #[test]
    fn test_formatter() {
        let f = Dec64Formatter::new()
            .mode(Mode::Scientific)
            .decimal_point(',');

        let n = Dec64::new(123, -2);
        assert_eq!(f.format(n), "1,23");

        let f2 = Dec64Formatter::new().mode(Mode::Engineering);
        let n2 = Dec64::new(123, 4);
        // 123e4 = 1.23e6.
        assert_eq!(f2.format(n2), "1.23e6");

        let f3 = Dec64Formatter::new()
            .mode(Mode::Standard)
            .places(4)
            .separator(Some('_'))
            .separation(3);
        let n3 = Dec64::new(1234567, -2); // 12345.67
        // Standard: 12_345.6700
        assert_eq!(f3.format(n3), "12_345.6700");
    }

    #[test]
    fn test_traits() {
        // From integer
        let d = Dec64::from(123);
        assert_eq!(d, Dec64::new(123, 0));

        // TryFrom float
        let f = Dec64::try_from(1.5).unwrap();
        assert_eq!(f, Dec64::new(15, -1));

        // TryFrom invalid float
        let invalid_float = Dec64::try_from(f64::NAN);
        assert!(invalid_float.is_err());

        // Into float
        let f64_val: f64 = d.into();
        assert_eq!(f64_val, 123.0);

        // TryInto i64
        let i: i64 = d.try_into().unwrap();
        assert_eq!(i, 123);

        let d_float = Dec64::new(123, -1); // 12.3
        let i_trunc: i64 = d_float.try_into().unwrap();
        assert_eq!(i_trunc, 12);

        // AddAssign
        let mut a = Dec64::from(10);
        a += Dec64::from(5);
        assert_eq!(a, Dec64::from(15));

        let arr = [Dec64::ONE, Dec64::ONE, Dec64::TWO];
        let sum: Dec64 = arr.iter().cloned().sum();
        assert_eq!(sum, Dec64::new(4, 0));

        let rem = Dec64::from(10) % Dec64::from(3);
        assert_eq!(rem, Dec64::ONE);
        assert_eq!(-Dec64::ONE, Dec64::NEGATIVE_ONE);
    }

    #[test]
    fn test_ord() {
        let mut arr = [Dec64::NAN, Dec64::ONE, Dec64::ZERO, Dec64::NEGATIVE_ONE];
        arr.sort();
        assert_eq!(arr[0], Dec64::NEGATIVE_ONE);
        assert_eq!(arr[1], Dec64::ZERO);
        assert_eq!(arr[2], Dec64::ONE);
        assert!(arr[3].is_nan());
    }

    #[test]
    fn test_hash() {
        use std::collections::HashSet;

        let mut set = HashSet::new();
        set.insert(Dec64::ONE);
        set.insert(Dec64::new(10, -1)); // 1.0, should be same hash as ONE
        assert_eq!(set.len(), 1);

        set.insert(Dec64::ZERO);
        set.insert(Dec64::new(0, 5)); // 0e5, same as 0

        assert_eq!(set.len(), 2);
    }
}
