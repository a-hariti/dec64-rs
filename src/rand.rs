//! Random number utilities for `Dec64`.
//!
//! The generator is deterministic and intended for simulations/tests, not
//! cryptographic use.
//!
//! ```rust
//! use dec64_rs::{Dec64, Dec64Rng};
//!
//! let mut rng = Dec64Rng::default();
//! for _ in 0..3 {
//!     let n: Dec64 = rng.next();
//!     assert!(n >= Dec64::ZERO && n <= Dec64::ONE);
//! }
//! ```

use crate::Dec64;

/// A random number generator for `Dec64`.
pub struct Dec64Rng {
    seed_0: u64,
    seed_1: u64,
}

impl Dec64Rng {
    /// Creates a new random number generator with the given seed.
    ///
    /// The seed must contain at least one 1 bit (handled internally if 0).
    pub fn new(seed_0: u64, seed_1: u64) -> Self {
        let mut rng = Self { seed_0, seed_1 };
        if rng.seed_0 | rng.seed_1 == 0 {
            rng.seed_1 = 1;
        }
        rng
    }

    /// Creates a new random number generator with a default seed.
    pub fn default() -> Self {
        // Defaults from dec64_math.c
        // D_E and D_2PI.
        Self::new(0x6092A113D8D574F0, 0x165286144ADA42F1)
    }

    /// Returns the next random `Dec64` number between 0 and 1.
    pub fn next(&mut self) -> Dec64 {
        loop {
            let mut s1 = self.seed_0;
            let s0 = self.seed_1;
            s1 ^= s1 << 23;
            s1 ^= s0 ^ (s0 >> 5) ^ (s1 >> 18);
            self.seed_0 = s0;
            self.seed_1 = s1;

            let mantissa = (s1.wrapping_add(s0)) >> 10;

            // Check if <= 9999999999999999
            if mantissa <= 9999999999999999 {
                return Dec64::new(mantissa as i64, -16);
            }
        }
    }
}
