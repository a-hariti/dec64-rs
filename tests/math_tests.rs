use dec64_rs::Dec64;
mod common;
use common::*;

fn is_close(a: Dec64, b: Dec64) -> bool {
    if a.is_nan() && b.is_nan() {
        return true;
    }
    if a.is_nan() || b.is_nan() {
        return false;
    }
    let diff = (a - b).abs();
    diff < Dec64::new(1, -11)
}

#[test]
fn test_all_acos() {
    assert!(is_close(NEGATIVE_ONE.acos(), PI));
    assert!(is_close(ZERO.acos(), HALF_PI));
    assert!(is_close(ONE.acos(), ZERO));
    assert!(is_close(EPSILON.acos(), Dec64::new(15707963267948965, -16)));
}

#[test]
fn test_all_asin() {
    assert!(is_close(NEGATIVE_ONE.asin(), NEGATIVE_PI / TWO));
    assert!(is_close(ZERO.asin(), ZERO));
    assert!(is_close(ONE.asin(), HALF_PI));
    assert!(is_close(HALF.asin(), Dec64::new(5235987755982989, -16)));
}

#[test]
fn test_all_atan() {
    assert!(is_close(
        NEGATIVE_ONE.atan(),
        Dec64::new(-7853981633974483, -16)
    ));
    assert!(is_close(ZERO.atan(), ZERO));
    assert!(is_close(ONE.atan(), Dec64::new(7853981633974483, -16)));
    assert!(is_close(TEN.atan(), Dec64::new(14711276743037346, -16)));
}

#[test]
fn test_all_cos() {
    assert!(is_close(ZERO.cos(), ONE));
    assert!(is_close(PI.cos(), NEGATIVE_ONE));
    assert!(is_close(HALF_PI.cos(), ZERO));
    assert!(is_close(TEN.cos(), Dec64::new(-8390715290764525, -16)));
}

#[test]
fn test_all_exp() {
    assert!(is_close(ZERO.exp(), ONE));
    assert!(is_close(ONE.exp(), E));
    assert!(is_close(HALF.exp(), Dec64::new(16487212707001281, -16)));
    assert!(is_close(TEN.exp(), Dec64::new(22026465794806717, -12)));
}

#[test]
fn test_all_factorial() {
    assert_eq!(ZERO.factorial(), ONE);
    assert_eq!(ONE.factorial(), ONE);
    assert_eq!(
        Dec64::new(18, 0).factorial(),
        Dec64::new(6402373705728000, 0)
    );
    assert_eq!(
        Dec64::new(19, 0).factorial(),
        Dec64::new(121645100408832000, 0)
    );
    assert_eq!(
        Dec64::new(20, 0).factorial(),
        Dec64::new(2432902008176640000, 0)
    );
    assert_eq!(
        Dec64::new(21, 0).factorial(),
        "5.109094217170944e19".parse().unwrap()
    );
    assert_eq!(
        Dec64::new(22, 0).factorial(),
        "1.1240007277776077e21".parse().unwrap()
    );
    assert!(Dec64::new(93, 0).factorial().is_nan());
}

#[test]
fn test_all_log() {
    assert!(ZERO.log().is_nan());
    assert!(is_close(ONE.log(), ZERO));
    assert!(is_close(E.log(), ONE));
    assert!(is_close(TWO.log(), Dec64::new(6931471805599453, -16)));
    assert!(is_close(TEN.log(), Dec64::new(23025850929940457, -16)));
}

#[test]
fn test_all_raise() {
    assert!(is_close(E.raise(ZERO), ONE));
    assert!(is_close(E.raise(ONE), E));
    assert!(is_close(FOUR.raise(HALF), TWO));
    assert_eq!(TWO.raise(TEN), Dec64::new(1024, 0));
}

#[test]
fn test_all_root() {
    assert_eq!(ZERO.root(TWO), ZERO);
    assert_eq!(ZERO.root(THREE), ZERO);
    assert!(is_close(Dec64::new(27, 0).root(THREE), THREE));
    assert!(is_close(Dec64::new(-27, 0).root(THREE), NEGATIVE_THREE));
    assert!(Dec64::new(-27, 0).root(FOUR).is_nan());
}

#[test]
fn test_all_sin() {
    assert!(is_close(ZERO.sin(), ZERO));
    assert!(is_close(HALF_PI.sin(), ONE));
    assert!(is_close(PI.sin(), ZERO));
    assert!(is_close(TEN.sin(), Dec64::new(-5440211108893698, -16)));
}

#[test]
fn test_all_sqrt() {
    assert_eq!(ZERO.sqrt(), ZERO);
    assert_eq!(ONE.sqrt(), ONE);
    assert_eq!(FOUR.sqrt(), TWO);
    assert!(is_close(TWO.sqrt(), Dec64::new(14142135623730950, -16)));
}

#[test]
fn test_all_tan() {
    assert!(is_close(ZERO.tan(), ZERO));
    assert!(is_close(PI.tan(), ZERO));
    assert!(is_close(ONE.tan(), Dec64::new(15574077246549022, -16)));
}
