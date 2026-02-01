//! String formatting utilities for `Dec64`.
//!
//! This module provides the `Mode` enum and `Dec64Formatter` for formatting
//! DEC64 values in standard, scientific, or engineering notation.
//!
//! ```rust
//! use dec64_rs::{Dec64, Dec64Formatter, Mode};
//!
//! let n = Dec64::new(12345, -2); // 123.45
//!
//! let standard = Dec64Formatter::new().mode(Mode::Standard).format(n);
//! let scientific = Dec64Formatter::new().mode(Mode::Scientific).format(n);
//! let engineering = Dec64Formatter::new().mode(Mode::Engineering).format(n);
//!
//! assert_eq!(standard, "123.45");
//! assert_eq!(scientific, "1.2345e2");
//! assert_eq!(engineering, "123.45");
//! ```

use crate::Dec64;
use std::fmt::Write;

/// Formatting mode for `Dec64`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    /// Standard formatting (e.g., 123.45). Swaps to scientific if too long.
    Standard,
    /// Scientific notation (e.g., 1.23e2).
    Scientific,
    /// Engineering notation (exponent is multiple of 3, e.g., 12.3e3).
    Engineering,
}

/// A configurable formatter for `Dec64` values.
///
/// The formatter is builder-style and defaults to standard formatting with
/// no grouping separators and `.` as the decimal point.
pub struct Dec64Formatter {
    decimal_point: char,
    mode: Mode,
    places: usize,
    separation: usize,
    separator: Option<char>,
}

impl Default for Dec64Formatter {
    fn default() -> Self {
        Self {
            decimal_point: '.',
            mode: Mode::Standard,
            places: 0,
            separation: 3,
            separator: None,
        }
    }
}

impl Dec64Formatter {
    /// Creates a new formatter with default settings.
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets the formatting mode.
    pub fn mode(mut self, mode: Mode) -> Self {
        self.mode = mode;
        self
    }

    /// Sets the minimum number of decimal places (for Standard mode).
    pub fn places(mut self, places: usize) -> Self {
        self.places = places;
        self
    }

    /// Sets the number of digits between separators (for Standard mode).
    pub fn separation(mut self, separation: usize) -> Self {
        if separation < 2 {
            self.separation = 0;
        } else {
            self.separation = separation;
        }
        self
    }

    /// Sets the separator character (e.g., ',').
    pub fn separator(mut self, separator: Option<char>) -> Self {
        self.separator = separator;
        self
    }

    /// Sets the decimal point character.
    pub fn decimal_point(mut self, decimal_point: char) -> Self {
        self.decimal_point = decimal_point;
        self
    }

    /// Formats a `Dec64` number into a string according to current settings.
    ///
    /// Note: Unlike the C reference `dec64_string`, this formatter follows
    /// Rust float conventions and formats NaN as `"NaN"`.
    pub fn format(&self, number: Dec64) -> String {
        let mut s = String::new();
        let _ = self.format_to(&mut s, number);
        s
    }

    /// Formats a `Dec64` number into a writer.
    pub fn format_to<W: Write>(&self, w: &mut W, number: Dec64) -> std::fmt::Result {
        if number.is_nan() {
            return write!(w, "NaN");
        }

        if number.is_zero() {
            return write!(w, "0");
        }

        let mut coeff = number.coefficient();
        let sign = if coeff < 0 {
            coeff = -coeff;
            true
        } else {
            false
        };

        let s_coeff = coeff.to_string();
        let digits: Vec<char> = s_coeff.chars().collect();

        let mut nr_zeros = 0;
        for c in digits.iter().rev() {
            if *c == '0' {
                nr_zeros += 1;
            } else {
                break;
            }
        }

        if sign {
            w.write_char('-')?;
        }

        match self.mode {
            Mode::Engineering => self.emit_engineering(w, &digits, nr_zeros, number.exponent()),
            Mode::Scientific => self.emit_scientific(w, &digits, nr_zeros, number.exponent()),
            Mode::Standard => self.emit_standard(w, &digits, nr_zeros, number.exponent()),
        }
    }

    fn emit_digits_separated<W: Write>(
        &self,
        w: &mut W,
        digits: &[char],
        from: usize,
        to: usize,
    ) -> std::fmt::Result {
        if self.separation == 0 || self.separator.is_none() {
            for i in from..to {
                if i < digits.len() {
                    w.write_char(digits[i])?;
                } else {
                    w.write_char('0')?;
                }
            }
            return Ok(());
        }

        let sep_char = self.separator.unwrap();

        let mut sep = to as i32 % self.separation as i32;
        if sep <= 0 {
            sep = self.separation as i32;
        }

        let mut sep_idx = sep;
        while sep_idx <= from as i32 {
            sep_idx += self.separation as i32;
        }

        let mut curr = from;
        loop {
            let next = std::cmp::min(sep_idx as usize, to);
            for i in curr..next {
                if i < digits.len() {
                    w.write_char(digits[i])?;
                } else {
                    w.write_char('0')?;
                }
            }
            curr = next;
            if curr >= to {
                break;
            }
            w.write_char(sep_char)?;
            sep_idx += self.separation as i32;
        }
        Ok(())
    }

    fn emit_engineering<W: Write>(
        &self,
        w: &mut W,
        digits: &[char],
        nr_zeros: usize,
        exponent: i8,
    ) -> std::fmt::Result {
        let len = digits.len() as i64;
        let adj_exp = (exponent as i64) + len;
        let to = len - (nr_zeros as i64);

        let mut trine = adj_exp % 3;
        if trine <= 0 {
            trine += 3;
        }

        self.emit_digits(w, digits, 0, trine)?;

        if trine < to {
            w.write_char(self.decimal_point)?;
            self.emit_digits(w, digits, trine, to)?;
        }

        self.emit_exponent(w, adj_exp - trine)
    }

    fn emit_scientific<W: Write>(
        &self,
        w: &mut W,
        digits: &[char],
        nr_zeros: usize,
        exponent: i8,
    ) -> std::fmt::Result {
        let len = digits.len() as i64;
        let adj_exp = (exponent as i64) + len;
        let nr_digits_effective = len - (nr_zeros as i64);

        self.emit_at(w, digits, 0)?;
        if 1 < nr_digits_effective {
            w.write_char(self.decimal_point)?;
            self.emit_digits(w, digits, 1, nr_digits_effective)?;
        }

        self.emit_exponent(w, adj_exp - 1)
    }

    fn emit_standard<W: Write>(
        &self,
        w: &mut W,
        digits: &[char],
        nr_zeros: usize,
        exponent: i8,
    ) -> std::fmt::Result {
        let len = digits.len() as i64;

        if exponent >= 0 {
            let to = len + (exponent as i64);
            if to + (self.places as i64) > 20 {
                return self.emit_scientific(w, digits, nr_zeros, exponent);
            }

            self.emit_digits_separated(w, digits, 0, to as usize)?;

            if self.places > 0 {
                w.write_char(self.decimal_point)?;
                self.emit_digits(w, digits, to, to + (self.places as i64))?;
            }
        } else {
            let from = (exponent as i64) + len;
            let to = len - (nr_zeros as i64);

            if from <= 0 {
                let places_needed = to - from;
                if places_needed > 18 {
                    return self.emit_scientific(w, digits, nr_zeros, exponent);
                }
                w.write_char('0')?;
                w.write_char(self.decimal_point)?;

                let mut end = to;
                if places_needed < (self.places as i64) {
                    end = (self.places as i64) + from;
                }

                self.emit_digits(w, digits, from, end)?;
            } else {
                self.emit_digits_separated(w, digits, 0, from as usize)?;
                w.write_char(self.decimal_point)?;

                let mut end = to;
                if (to - from) < (self.places as i64) {
                    end = (self.places as i64) + from;
                }
                self.emit_digits(w, digits, from, end)?;
            }
        }
        Ok(())
    }

    fn emit_digits<W: Write>(
        &self,
        w: &mut W,
        digits: &[char],
        from: i64,
        to: i64,
    ) -> std::fmt::Result {
        for i in from..to {
            self.emit_at(w, digits, i)?;
        }
        Ok(())
    }

    fn emit_at<W: Write>(&self, w: &mut W, digits: &[char], at: i64) -> std::fmt::Result {
        if at < 0 || at >= (digits.len() as i64) {
            w.write_char('0')
        } else {
            w.write_char(digits[at as usize])
        }
    }

    fn emit_exponent<W: Write>(&self, w: &mut W, mut exponent: i64) -> std::fmt::Result {
        if exponent != 0 {
            w.write_char('e')?;
            if exponent < 0 {
                exponent = -exponent;
                w.write_char('-')?;
            }
            write!(w, "{}", exponent)?;
        }
        Ok(())
    }
}
