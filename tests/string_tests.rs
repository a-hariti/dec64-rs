use dec64_rs::{Dec64, Dec64Formatter, Mode};
mod common;
use common::*;

#[test]
fn test_to_standard() {
    let f = Dec64Formatter::new();
    assert_eq!(f.format(NAN), "NaN");
    assert_eq!(f.format(ZERO), "0");
    assert_eq!(f.format(ZIP), "0");
    assert_eq!(f.format(ONE), "1");
    assert_eq!(f.format(TEN), "10");
    assert_eq!(f.format(MAXINT), "36028797018963967");
    assert_eq!(f.format(MAXINT_PLUS), "36028797018963970");
    assert_eq!(f.format(MINNUM), "1e-127");
    assert_eq!(f.format(EPSILON), "0.0000000000000001");
    assert_eq!(f.format(PI), "3.1415926535897932");
}

#[test]
fn test_to_separated() {
    let f = Dec64Formatter::new().separator(Some(',')).separation(3);
    assert_eq!(f.format(MAXINT), "36,028,797,018,963,967");
    assert_eq!(f.format(ONE), "1");
    assert_eq!(f.format(TEN), "10");
    assert_eq!(f.format(Dec64::new(1, 6)), "1,000,000");
}

#[test]
fn test_to_place() {
    let f = Dec64Formatter::new()
        .places(2)
        .separator(Some(','))
        .separation(3);
    assert_eq!(f.format(ONE), "1.00");
    assert_eq!(f.format(TEN), "10.00");
    assert_eq!(f.format(HALF), "0.50");
    assert_eq!(f.format(MAXINT), "36,028,797,018,963,967.00");
}

#[test]
fn test_to_scientific() {
    let f = Dec64Formatter::new().mode(Mode::Scientific);
    assert_eq!(f.format(ONE), "1");
    assert_eq!(f.format(TEN), "1e1");
    assert_eq!(f.format(MAXINT), "3.6028797018963967e16");
    assert_eq!(f.format(EPSILON), "1e-16");
}

#[test]
fn test_to_engineering() {
    let f = Dec64Formatter::new().mode(Mode::Engineering);
    assert_eq!(f.format(ONE), "1");
    assert_eq!(f.format(TEN), "10");
    assert_eq!(f.format(MAXINT), "36.028797018963967e15");
    assert_eq!(f.format(MINNUM), "100e-129");
}

#[test]
fn test_all_from() {
    assert!("".parse::<Dec64>().is_err());
    assert!("nan".parse::<Dec64>().unwrap().is_nan());
    assert_eq!("0".parse::<Dec64>().unwrap(), ZERO);
    assert_eq!("1".parse::<Dec64>().unwrap(), ONE);
    assert_eq!("1.00".parse::<Dec64>().unwrap(), ONE);
    assert_eq!("1e1".parse::<Dec64>().unwrap(), TEN);
    assert_eq!(
        "36,028,797,018,963,967.00".parse::<Dec64>().unwrap(),
        MAXINT
    );
    assert_eq!("3.1415926535897932".parse::<Dec64>().unwrap(), PI);
}
