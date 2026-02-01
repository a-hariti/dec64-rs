use dec64_rs::{Dec64, Dec64Error};

#[test]
fn test_checked_arithmetic() {
    assert_eq!(
        Dec64::ONE.checked_divide(&Dec64::ZERO),
        Err(Dec64Error::DivideByZero)
    );
    assert_eq!(Dec64::NAN.checked_add(&Dec64::ONE), Err(Dec64Error::NaN));
    let maxnum = Dec64::new(Dec64::MAX_COEFF, 127);
    assert_eq!(maxnum.checked_add(&maxnum), Err(Dec64Error::OutOfRange));
    assert_eq!(
        Dec64::new(3, 0).checked_modulo(&Dec64::new(2, 0)).unwrap(),
        Dec64::new(1, 0)
    );
}

#[test]
fn test_checked_math_domains() {
    assert_eq!(Dec64::NEGATIVE_ONE.checked_sqrt(), Err(Dec64Error::Domain));
    assert_eq!(Dec64::new(2, 0).checked_acos(), Err(Dec64Error::Domain));
    assert_eq!(Dec64::ZERO.checked_log(), Err(Dec64Error::Domain));
    assert_eq!(
        Dec64::new(-27, 0).checked_root(Dec64::new(4, 0)),
        Err(Dec64Error::EvenRootOfNegative)
    );
}

#[test]
fn test_try_from_f64() {
    assert_eq!(Dec64::try_from(f64::NAN), Err(Dec64Error::NonFiniteFloat));
    assert_eq!(
        Dec64::try_from(f64::INFINITY),
        Err(Dec64Error::NonFiniteFloat)
    );
    assert_eq!(
        Dec64::try_from(f64::NEG_INFINITY),
        Err(Dec64Error::NonFiniteFloat)
    );
    assert_eq!(Dec64::try_from(1.0e300), Err(Dec64Error::OutOfRange));
    assert_eq!(Dec64::try_from(1.5).unwrap(), Dec64::new(15, -1));
}
