use crate::{Dec64, Dec64Error};

impl Dec64 {
    fn from_f64_or_nan(value: f64) -> Self {
        Dec64::try_from(value).unwrap_or(Dec64::NAN)
    }

    /// Returns the arc cosine of the number.
    ///
    /// Returns NaN when `|x| > 1`.
    pub fn acos(&self) -> Self {
        if self.is_nan() {
            return Self::NAN;
        }
        if Self::ONE < self.abs() {
            return Self::NAN;
        }
        Self::from_f64_or_nan(f64::from(*self).acos())
    }

    /// Returns the arc sine of the number.
    ///
    /// Returns NaN when `|x| > 1`.
    pub fn asin(&self) -> Self {
        if self.is_nan() {
            return Self::NAN;
        }
        if Self::ONE.is_less(&self.abs()) {
            return Self::NAN;
        }
        Self::from_f64_or_nan(f64::from(*self).asin())
    }

    /// Returns the arc tangent of the number.
    pub fn atan(&self) -> Self {
        if self.is_nan() {
            return Self::NAN;
        }
        Self::from_f64_or_nan(f64::from(*self).atan())
    }

    /// Returns the arc tangent of y/x (signs determine quadrant).
    ///
    /// Returns NaN when both inputs are zero.
    pub fn atan2(y: Self, x: Self) -> Self {
        if y.is_nan() || x.is_nan() {
            return Self::NAN;
        }
        if y.is_zero() && x.is_zero() {
            return Self::NAN;
        }
        Self::from_f64_or_nan(f64::from(y).atan2(f64::from(x)))
    }

    /// Returns the cosine of the number (radians).
    pub fn cos(&self) -> Self {
        if self.is_nan() {
            return Self::NAN;
        }
        Self::from_f64_or_nan(f64::from(*self).cos())
    }

    /// Returns e raised to the power of the number.
    pub fn exp(&self) -> Self {
        if self.is_nan() {
            return Self::NAN;
        }
        Self::from_f64_or_nan(f64::from(*self).exp())
    }

    /// Raises the number to the power of another number.
    pub fn raise(&self, power: Self) -> Self {
        if self.is_nan() || power.is_nan() {
            return Self::NAN;
        }
        Self::from_f64_or_nan(f64::from(*self).powf(f64::from(power)))
    }

    /// Returns the factorial of the number.
    pub fn factorial(&self) -> Self {
        let n = self.normal();
        if n.exponent() == 0 {
            let c = n.coefficient();
            if c >= 0 && c < 93 {
                return FACTORIALS[c as usize];
            }
        }
        Self::NAN
    }

    /// Returns the natural logarithm of the number.
    ///
    /// Returns NaN when `x <= 0`.
    pub fn log(&self) -> Self {
        if self.is_nan() {
            return Self::NAN;
        }
        if self.is_zero() || self.is_less(&Self::ZERO) {
            return Self::NAN;
        }
        Self::from_f64_or_nan(f64::from(*self).ln())
    }

    /// Returns the sine of the number (radians).
    pub fn sin(&self) -> Self {
        if self.is_nan() {
            return Self::NAN;
        }
        Self::from_f64_or_nan(f64::from(*self).sin())
    }

    /// Returns the tangent of the number (radians).
    pub fn tan(&self) -> Self {
        if self.is_nan() {
            return Self::NAN;
        }
        Self::from_f64_or_nan(f64::from(*self).tan())
    }

    /// Returns the square root of the number.
    ///
    /// Returns NaN when `x < 0`.
    pub fn sqrt(&self) -> Self {
        if self.is_nan() {
            return Self::NAN;
        }
        if self.is_less(&Self::ZERO) {
            return Self::NAN;
        }
        Self::from_f64_or_nan(f64::from(*self).sqrt())
    }

    /// Returns the Nth root of the number.
    ///
    /// The index must be a positive integer. Negative radicands are only
    /// allowed for odd indices; otherwise this returns NaN.
    pub fn root(&self, index: Self) -> Self {
        let norm_index = index.normal();
        if index.is_nan()
            || self.is_nan()
            || norm_index.is_zero()
            || norm_index.is_less(&Self::ZERO)
            || norm_index.exponent() != 0
        {
            return Self::NAN;
        }
        if self.is_less(&Self::ZERO) && (norm_index.coefficient() & 1) == 0 {
            return Self::NAN;
        }
        if self.is_zero() {
            return Self::ZERO;
        }
        if norm_index == Self::ONE {
            return *self;
        }
        if norm_index == Self::TWO {
            return self.sqrt();
        }

        let n = f64::from(norm_index);
        let x = f64::from(*self);
        if x < 0.0 {
            return -Self::from_f64_or_nan((-x).powf(1.0 / n));
        }
        Self::from_f64_or_nan(x.powf(1.0 / n))
    }

    /// Checked acos. Returns an error instead of NaN.
    pub fn checked_acos(&self) -> Result<Self, Dec64Error> {
        if self.is_nan() {
            return Err(Dec64Error::NaN);
        }
        if Self::ONE.is_less(&self.abs()) {
            return Err(Dec64Error::Domain);
        }
        Ok(self.acos())
    }

    /// Checked asin. Returns an error instead of NaN.
    pub fn checked_asin(&self) -> Result<Self, Dec64Error> {
        if self.is_nan() {
            return Err(Dec64Error::NaN);
        }
        if Self::ONE.is_less(&self.abs()) {
            return Err(Dec64Error::Domain);
        }
        Ok(self.asin())
    }

    /// Checked atan. Returns an error instead of NaN.
    pub fn checked_atan(&self) -> Result<Self, Dec64Error> {
        if self.is_nan() {
            return Err(Dec64Error::NaN);
        }
        Ok(self.atan())
    }

    /// Checked atan2. Returns an error instead of NaN.
    pub fn checked_atan2(y: Self, x: Self) -> Result<Self, Dec64Error> {
        if y.is_nan() || x.is_nan() {
            return Err(Dec64Error::NaN);
        }
        if y.is_zero() && x.is_zero() {
            return Err(Dec64Error::Domain);
        }
        Ok(Self::atan2(y, x))
    }

    /// Checked cos. Returns an error instead of NaN.
    pub fn checked_cos(&self) -> Result<Self, Dec64Error> {
        if self.is_nan() {
            return Err(Dec64Error::NaN);
        }
        Ok(self.cos())
    }

    /// Checked exp. Returns an error instead of NaN.
    pub fn checked_exp(&self) -> Result<Self, Dec64Error> {
        if self.is_nan() {
            return Err(Dec64Error::NaN);
        }
        self.exp().not_nan_or(Dec64Error::OutOfRange)
    }

    /// Checked raise. Returns an error instead of NaN.
    pub fn checked_raise(&self, power: Self) -> Result<Self, Dec64Error> {
        if self.is_nan() || power.is_nan() {
            return Err(Dec64Error::NaN);
        }
        self.raise(power).not_nan_or(Dec64Error::OutOfRange)
    }

    /// Checked factorial. Returns an error instead of NaN.
    pub fn checked_factorial(&self) -> Result<Self, Dec64Error> {
        if self.is_nan() {
            return Err(Dec64Error::NaN);
        }
        self.factorial().not_nan_or(Dec64Error::OutOfRange)
    }

    /// Checked log. Returns an error instead of NaN.
    pub fn checked_log(&self) -> Result<Self, Dec64Error> {
        if self.is_nan() {
            return Err(Dec64Error::NaN);
        }
        if self.is_zero() || self.is_less(&Self::ZERO) {
            return Err(Dec64Error::Domain);
        }
        Ok(self.log())
    }

    /// Checked sin. Returns an error instead of NaN.
    pub fn checked_sin(&self) -> Result<Self, Dec64Error> {
        if self.is_nan() {
            return Err(Dec64Error::NaN);
        }
        Ok(self.sin())
    }

    /// Checked tan. Returns an error instead of NaN.
    pub fn checked_tan(&self) -> Result<Self, Dec64Error> {
        if self.is_nan() {
            return Err(Dec64Error::NaN);
        }
        Ok(self.tan())
    }

    /// Checked sqrt. Returns an error instead of NaN.
    pub fn checked_sqrt(&self) -> Result<Self, Dec64Error> {
        if self.is_nan() {
            return Err(Dec64Error::NaN);
        }
        if self.is_less(&Self::ZERO) {
            return Err(Dec64Error::Domain);
        }
        Ok(self.sqrt())
    }

    /// Checked root. Returns an error instead of NaN.
    pub fn checked_root(&self, index: Self) -> Result<Self, Dec64Error> {
        if self.is_nan() || index.is_nan() {
            return Err(Dec64Error::NaN);
        }
        let norm_index = index.normal();
        if norm_index.is_zero() || norm_index.is_less(&Self::ZERO) {
            return Err(Dec64Error::Domain);
        }
        if norm_index.exponent() != 0 {
            return Err(Dec64Error::NonIntegerIndex);
        }
        if self.is_less(&Self::ZERO) && (norm_index.coefficient() & 1) == 0 {
            return Err(Dec64Error::EvenRootOfNegative);
        }
        Ok(self.root(index))
    }
}

const FACTORIALS: [Dec64; 93] = [
    Dec64((1 << 8) + 0),
    Dec64((1 << 8) + 0),
    Dec64((2 << 8) + 0),
    Dec64((6 << 8) + 0),
    Dec64((24 << 8) + 0),
    Dec64((120 << 8) + 0),
    Dec64((720 << 8) + 0),
    Dec64((5040 << 8) + 0),
    Dec64((40320 << 8) + 0),
    Dec64((362880 << 8) + 0),
    Dec64((3628800 << 8) + 0),
    Dec64((39916800 << 8) + 0),
    Dec64((479001600 << 8) + 0),
    Dec64((6227020800 << 8) + 0),
    Dec64((87178291200 << 8) + 0),
    Dec64((1307674368000 << 8) + 0),
    Dec64((20922789888000 << 8) + 0),
    Dec64((355687428096000 << 8) + 0),
    Dec64((6402373705728000 << 8) + 0),
    Dec64((12164510040883200 << 8) + 1),
    Dec64((24329020081766400 << 8) + 2),
    Dec64((5109094217170944 << 8) + 4),
    Dec64((11240007277776077 << 8) + 5),
    Dec64((25852016738884977 << 8) + 6),
    Dec64((6204484017332394 << 8) + 8),
    Dec64((15511210043330986 << 8) + 9),
    Dec64((4032914611266056 << 8) + 11),
    Dec64((10888869450418352 << 8) + 12),
    Dec64((30488834461171386 << 8) + 13),
    Dec64((8841761993739702 << 8) + 15),
    Dec64((26525285981219106 << 8) + 16),
    Dec64((8222838654177923 << 8) + 18),
    Dec64((26313083693369353 << 8) + 19),
    Dec64((8683317618811886 << 8) + 21),
    Dec64((29523279903960414 << 8) + 22),
    Dec64((10333147966386145 << 8) + 24),
    Dec64((3719933267899012 << 8) + 26),
    Dec64((13763753091226345 << 8) + 27),
    Dec64((5230226174666011 << 8) + 29),
    Dec64((20397882081197443 << 8) + 30),
    Dec64((8159152832478977 << 8) + 32),
    Dec64((33452526613163807 << 8) + 33),
    Dec64((14050061177528799 << 8) + 35),
    Dec64((6041526306337384 << 8) + 37),
    Dec64((26582715747884488 << 8) + 38),
    Dec64((11962222086548019 << 8) + 40),
    Dec64((5502622159812089 << 8) + 42),
    Dec64((25862324151116818 << 8) + 43),
    Dec64((12413915592536073 << 8) + 45),
    Dec64((6082818640342676 << 8) + 47),
    Dec64((30414093201713378 << 8) + 48),
    Dec64((15511187532873823 << 8) + 50),
    Dec64((8065817517094388 << 8) + 52),
    Dec64((4274883284060026 << 8) + 54),
    Dec64((23084369733924138 << 8) + 55),
    Dec64((12696403353658276 << 8) + 57),
    Dec64((7109985878048635 << 8) + 59),
    Dec64((4052691950487722 << 8) + 61),
    Dec64((23505613312828786 << 8) + 62),
    Dec64((13868311854568984 << 8) + 64),
    Dec64((8320987112741390 << 8) + 66),
    Dec64((5075802138772248 << 8) + 68),
    Dec64((31469973260387938 << 8) + 69),
    Dec64((19826083154044401 << 8) + 71),
    Dec64((12688693218588416 << 8) + 73),
    Dec64((8247650592082471 << 8) + 75),
    Dec64((5443449390774431 << 8) + 77),
    Dec64((3647111091818869 << 8) + 79),
    Dec64((24800355424368306 << 8) + 80),
    Dec64((17112245242814131 << 8) + 82),
    Dec64((11978571669969892 << 8) + 84),
    Dec64((8504785885678623 << 8) + 86),
    Dec64((6123445837688609 << 8) + 88),
    Dec64((4470115461512684 << 8) + 90),
    Dec64((33078854415193864 << 8) + 91),
    Dec64((24809140811395398 << 8) + 93),
    Dec64((18854947016660503 << 8) + 95),
    Dec64((14518309202828587 << 8) + 97),
    Dec64((11324281178206298 << 8) + 99),
    Dec64((8946182130782975 << 8) + 101),
    Dec64((7156945704626380 << 8) + 103),
    Dec64((5797126020747368 << 8) + 105),
    Dec64((4753643337012842 << 8) + 107),
    Dec64((3945523969720659 << 8) + 109),
    Dec64((33142401345653533 << 8) + 110),
    Dec64((28171041143805503 << 8) + 112),
    Dec64((24227095383672732 << 8) + 114),
    Dec64((21077572983795277 << 8) + 116),
    Dec64((18548264225739844 << 8) + 118),
    Dec64((16507955160908461 << 8) + 120),
    Dec64((14857159644817615 << 8) + 122),
    Dec64((1352001527678403 << 8) + 124),
    Dec64((12438414054641307 << 8) + 126),
];
