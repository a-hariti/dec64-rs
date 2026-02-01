use dec64_rs::Dec64;
mod common;
use common::*;

#[test]
fn test_all_abs() {
    assert_eq!(NAN.abs(), NAN);
    assert_eq!(NONNAN.abs(), NAN);
    assert_eq!(ZERO.abs(), ZERO);
    assert_eq!(ZIP.abs(), ZERO);
    assert_eq!(Dec64::new(100, -128).abs(), NAN);
    assert_eq!(ONE.abs(), ONE);
    assert_eq!(NEGATIVE_ONE.abs(), ONE);
    assert_eq!(ALMOST_NEGATIVE_ONE.abs(), ALMOST_ONE);
    assert_eq!(NEGATIVE_MAXINT.abs(), MAXINT_PLUS);
    assert!(NEGATIVE_MAXNUM.abs().is_nan());
    assert_eq!(MAXNUM.abs(), MAXNUM);
}

#[test]
fn test_all_add() {
    assert!((NAN + ZERO).is_nan());
    assert!((NAN + NAN).is_nan());
    assert!((NONNAN + ONE).is_nan());
    assert!((NONNAN + NONNAN).is_nan());
    assert!((ZERO + NONNAN).is_nan());
    assert_eq!(ZERO + ZIP, ZERO);
    assert_eq!(ZIP + ZERO, ZERO);
    assert_eq!(ZIP + ZIP, ZERO);
    assert_eq!(ALMOST_ONE + EPSILON, ONE);
    assert_eq!(ALMOST_ONE + NINE, TEN);
    assert!((ONE + NAN).is_nan());
    assert_eq!(ONE + ONE, TWO);
    assert_eq!(ONE + CENT, Dec64::new(101, -2));
    assert_eq!(ONE + EPSILON, Dec64::new(10000000000000001, -16));
    assert_eq!(THREE + FOUR, SEVEN);
    assert_eq!(FOUR + EPSILON, Dec64::new(4000000000000000, -15));
    assert_eq!(Dec64::new(1, 2) + Dec64::new(-1, -2), Dec64::new(9999, -2));
    assert_eq!(Dec64::new(10, 10) + Dec64::new(20, 10), Dec64::new(30, 10));
    assert_eq!(
        Dec64::new(199, -2) + Dec64::new(299, -2),
        Dec64::new(498, -2)
    );
    assert_eq!(
        Dec64::new(36028797018963967, 126) + Dec64::new(36028797018963967, 126),
        Dec64::new(7205759403792793, 127)
    );
    assert_eq!(
        Dec64::new(9999999999999999, 0) + ONE,
        Dec64::new(10000000000000000, 0)
    );
    assert_eq!(NEGATIVE_ONE + EPSILON, ALMOST_NEGATIVE_ONE);
    assert_eq!(NEGATIVE_PI + PI, ZERO);
    assert_eq!(MAXINT + ONE, MAXINT_PLUS);
    assert_eq!(MAXINT + HALF, MAXINT_PLUS);
    assert_eq!(MAXINT + CENT, MAXINT);
    assert_eq!(MAXINT + Dec64::new(4999999999, -11), MAXINT);
    assert_eq!(MAXINT + MAXINT, Dec64::new(7205759403792793, 1));
    assert_eq!(MAXINT + Dec64::new(111, -2), MAXINT_PLUS);
    assert_eq!(MAXINT + Dec64::new(36028797018963967, -20), MAXINT);
    assert_eq!(MAXINT + Dec64::new(30000000000000000, -16), MAXINT_PLUS);
    assert_eq!(MAXINT + NEGATIVE_MAXINT, Dec64::new(-1, 0));
    assert_eq!(MAXNUM + Dec64::new(1, -127), MAXNUM);
    assert_eq!(MAXNUM + ONE, MAXNUM);
    assert_eq!(MAXNUM + MAXINT, MAXNUM);
    assert!((MAXNUM + Dec64::new(1, 127)).is_nan());
    assert!((MAXNUM + MAXNUM).is_nan());
    assert_eq!(MAXNUM + Dec64::new(-36028797018963967, 127), ZERO);
    assert_eq!(ALMOST_NEGATIVE_ONE + ONE, EPSILON);
    assert_eq!(ALMOST_NEGATIVE_ONE + ALMOST_ONE, ZERO);
    assert_eq!(
        Dec64::new(1, -1) + Dec64::new(1, -17),
        Dec64::new(10000000000000001, -17)
    );
    assert_eq!(Dec64::new(1, -1) + Dec64::new(2, -1), Dec64::new(3, -1));
}

#[test]
fn test_all_ceiling() {
    assert!(NAN.ceiling().is_nan());
    assert!(NONNAN.ceiling().is_nan());
    assert_eq!(ZERO.ceiling(), ZERO);
    assert_eq!(ZIP.ceiling(), ZERO);
    assert_eq!(MINNUM.ceiling(), ONE);
    assert_eq!(EPSILON.ceiling(), ONE);
    assert_eq!(NEGATIVE_EPSILON.ceiling(), ZERO);
    assert_eq!(CENT.ceiling(), ONE);
    assert_eq!(HALF.ceiling(), ONE);
    assert_eq!(ONE.ceiling(), ONE);
    assert_eq!(NEGATIVE_ONE.ceiling(), NEGATIVE_ONE);
    assert_eq!(Dec64::new(10000000000000001, -16).ceiling(), TWO);
    assert_eq!(Dec64::new(-10000000000000001, -16).ceiling(), NEGATIVE_ONE);
    assert_eq!(E.ceiling(), THREE);
    assert_eq!(PI.ceiling(), FOUR);
    assert_eq!(NEGATIVE_PI.ceiling(), NEGATIVE_THREE);
    assert_eq!(MAXINT.ceiling(), MAXINT);
    assert_eq!(MAXNUM.ceiling(), MAXNUM);
    assert_eq!(NEGATIVE_MAXINT.ceiling(), NEGATIVE_MAXINT);
    assert_eq!(Dec64::new(449, -2).ceiling(), FIVE);
    assert_eq!(Dec64::new(-449, -2).ceiling(), NEGATIVE_FOUR);
}

#[test]
fn test_all_dec() {
    assert!(NAN.dec().is_nan());
    assert!(NONNAN.dec().is_nan());
    assert_eq!(ZERO.dec(), NEGATIVE_ONE);
    assert_eq!(ZIP.dec(), NEGATIVE_ONE);
    assert_eq!(ONE.dec(), ZERO);
    assert_eq!(THREE.dec(), TWO);
    assert_eq!(TEN.dec(), NINE);
    assert_eq!(NEGATIVE_ONE.dec(), NEGATIVE_TWO);
    assert_eq!(NEGATIVE_MAXINT.dec(), NEGATIVE_MAXINT_MINUS);
}

#[test]
fn test_all_divide() {
    assert_eq!(SIX / THREE, Dec64::new(20000000000000000, -16));
    assert!((NAN / TWO).is_nan());
    assert_eq!(ZERO / TWO, ZERO);
    assert_eq!(ONE / TWO, HALF);
    assert_eq!(TWO / TWO, ONE);
    assert_eq!(FOUR / TWO, TWO);
    assert_eq!(TEN / TWO, FIVE);
    assert_eq!(MINNUM / TWO, MINNUM);
    assert_eq!(NEGATIVE_TWO / TWO, NEGATIVE_ONE);
    assert_eq!(NEGATIVE_ONE / TWO, Dec64::new(-5, -1));
    assert!((ONE / ZERO).is_nan());
    assert_eq!(ONE / NEGATIVE_ONE, Dec64::new(-10000000000000000, -16));
    assert_eq!(ONE / THREE, Dec64::new(33333333333333333, -17));
    assert_eq!(TWO / THREE, Dec64::new(6666666666666667, -16));
    assert_eq!(PI / NEGATIVE_PI, Dec64::new(-10000000000000000, -16));
    assert_eq!(MAXINT / EPSILON, Dec64::new(36028797018963967, 16));
    assert_eq!(ONE / MAXINT, ONE_OVER_MAXINT);
    assert_eq!(MAXNUM / MAXNUM, Dec64::new(10000000000000000, -16));
}

#[test]
fn test_all_floor() {
    assert!(NAN.floor().is_nan());
    assert_eq!(ZERO.floor(), ZERO);
    assert_eq!(MINNUM.floor(), ZERO);
    assert_eq!(EPSILON.floor(), ZERO);
    assert_eq!(NEGATIVE_EPSILON.floor(), NEGATIVE_ONE);
    assert_eq!(CENT.floor(), ZERO);
    assert_eq!(HALF.floor(), ZERO);
    assert_eq!(ONE.floor(), ONE);
    assert_eq!(NEGATIVE_ONE.floor(), NEGATIVE_ONE);
    assert_eq!(Dec64::new(10000000000000001, -16).floor(), ONE);
    assert_eq!(
        Dec64::new(-10000000000000001, -16).floor(),
        Dec64::new(-2, 0)
    );
    assert_eq!(E.floor(), TWO);
    assert_eq!(PI.floor(), THREE);
    assert_eq!(NEGATIVE_PI.floor(), NEGATIVE_FOUR);
    assert_eq!(MAXINT.floor(), MAXINT);
    assert_eq!(MAXNUM.floor(), MAXNUM);
    assert_eq!(Dec64::new(449, -2).floor(), FOUR);
    assert_eq!(Dec64::new(-449, -2).floor(), NEGATIVE_FIVE);
    assert_eq!(ALMOST_ONE.floor(), ZERO);
    assert_eq!(ALMOST_NEGATIVE_ONE.floor(), NEGATIVE_ONE);
}

#[test]
fn test_all_inc() {
    assert!(NAN.inc().is_nan());
    assert_eq!(NEGATIVE_ONE.inc(), ZERO);
    assert_eq!(ZERO.inc(), ONE);
    assert_eq!(ONE.inc(), TWO);
    assert_eq!(THREE.inc(), FOUR);
    assert_eq!(CENT.inc(), Dec64::new(101, -2));
    assert_eq!(EPSILON.inc(), Dec64::new(10000000000000001, -16));
    assert_eq!(MAXINT.inc(), MAXINT_PLUS);
}

#[test]
fn test_all_integer_divide() {
    assert!(NAN.integer_divide(&THREE).is_nan());
    assert_eq!(SIX.integer_divide(&THREE), TWO);
    assert_eq!(ONE.integer_divide(&TWO), ZERO);
    assert_eq!(FIVE.integer_divide(&THREE), ONE);
    assert_eq!(FIVE.integer_divide(&NEGATIVE_THREE), Dec64::new(-2, 0));
    assert_eq!(NEGATIVE_FIVE.integer_divide(&THREE), Dec64::new(-2, 0));
    assert_eq!(NEGATIVE_FIVE.integer_divide(&NEGATIVE_THREE), ONE);
    assert_eq!(MAXNUM.integer_divide(&MAXNUM), ONE);
}

#[test]
fn test_all_is_equal() {
    assert!(NAN.is_equal(&NAN));
    assert!(!NAN.is_equal(&ZERO));
    assert!(ZERO.is_equal(&ZIP));
    assert!(!ZERO.is_equal(&MINNUM));
    assert!(ONE.is_equal(&ONE));
    assert!(!ONE.is_equal(&NEGATIVE_ONE));
    assert!(TWO.is_equal(&TWO));
    assert!(!TWO.is_equal(&Dec64::new(2, -16)));
    assert!(TWO_55.is_equal(&MAXINT_PLUS));
}

#[test]
fn test_all_is_false() {
    assert!(Dec64::FALSE.is_false());
    assert!(!Dec64::TRUE.is_false());
    assert!(!NAN.is_false());
    assert!(!ZIP.is_false());
    assert!(!TWO.is_false());
}

#[test]
fn test_all_is_integer() {
    assert!(!NAN.is_integer());
    assert!(ZERO.is_integer());
    assert!(ZIP.is_integer());
    assert!(!MINNUM.is_integer());
    assert!(ONE.is_integer());
    assert!(NEGATIVE_ONE.is_integer());
    assert!(MAXINT.is_integer());
    assert!(MAXNUM.is_integer());
    assert!(Dec64::new(10000000000000000, -16).is_integer());
}

#[test]
fn test_all_is_less() {
    assert!(!NAN.is_less(&NAN));
    assert!(!NAN.is_less(&ZERO));
    assert!(ZERO.is_less(&NAN));
    assert!(ZERO.is_less(&ONE));
    assert!(!ONE.is_less(&NEGATIVE_ONE));
    assert!(NEGATIVE_NINE.is_less(&NINE));
    assert!(THREE.is_less(&PI));
    assert!(!FOUR.is_less(&PI));
    assert!(MAXINT.is_less(&MAXNUM));
    assert!(MAXNUM.is_less(&NAN));
    assert!(ALMOST_ONE.is_less(&ONE));
    assert!(NEGATIVE_PI.is_less(&PI));
}

#[test]
fn test_all_is_nan() {
    assert!(NAN.is_nan());
    assert!(NONNAN.is_nan());
    assert!(Dec64::TRUE.is_nan());
    assert!(Dec64::FALSE.is_nan());
    assert!(!ZERO.is_nan());
    assert!(!ONE.is_nan());
}

#[test]
fn test_all_is_zero() {
    assert!(!NAN.is_zero());
    assert!(ZERO.is_zero());
    assert!(ZIP.is_zero());
    assert!(!ONE.is_zero());
    assert!(!CENT.is_zero());
}

#[test]
fn test_all_modulo() {
    assert!((NAN % NAN).is_nan());
    assert_eq!(ZERO % ONE, ZERO);
    assert_eq!(ONE % ONE, ZERO);
    assert_eq!(ONE % TWO, ONE);
    assert_eq!(FIVE % THREE, TWO);
    assert_eq!(FIVE % NEGATIVE_THREE, NEGATIVE_ONE);
    assert_eq!(NEGATIVE_FIVE % THREE, ONE);
    assert_eq!(NEGATIVE_FIVE % NEGATIVE_THREE, NEGATIVE_TWO);
    assert_eq!(PI % PI, ZERO);
    assert_eq!(MAXINT % EPSILON, ZERO);
    assert_eq!(MAXNUM % MAXNUM, ZERO);
}

#[test]
fn test_all_multiply() {
    assert_eq!(TWO * FIVE, TEN);
    assert_eq!(NEGATIVE_ONE * ONE, NEGATIVE_ONE);
    assert_eq!(NEGATIVE_ONE * NEGATIVE_ONE, ONE);
    assert_eq!(MAXINT * ZERO, ZERO);
    assert_eq!(MAXINT * EPSILON, Dec64::new(36028797018963967, -16));
    assert_eq!(MAXINT * ONE_OVER_MAXINT, ONE);
    assert!((MAXNUM * MAXNUM).is_nan());
}

#[test]
fn test_all_neg() {
    assert_eq!(-NAN, NAN);
    assert_eq!(-ZERO, ZERO);
    assert_eq!(-ONE, NEGATIVE_ONE);
    assert_eq!(-NEGATIVE_ONE, ONE);
    assert_eq!(-MAXINT, Dec64::new(-36028797018963967, 0));
    assert_eq!(-NEGATIVE_MAXINT, MAXINT_PLUS);
}

#[test]
fn test_all_normal() {
    assert_eq!(NAN.normal(), NAN);
    assert_eq!(ZERO.normal(), ZERO);
    assert_eq!(ZIP.normal(), ZERO);
    assert_eq!(EPSILON.normal(), EPSILON);
    assert_eq!(TEN.normal(), TEN);
    assert_eq!(Dec64::new(-10000000000000000, -16).normal(), NEGATIVE_ONE);
    assert_eq!(Dec64::new(10, -1).normal(), ONE);
}

#[test]
fn test_all_round() {
    assert!(NAN.round(&NAN).is_nan());
    assert_eq!(PI.round(&Dec64::new(-2, 0)), Dec64::new(314, -2));
    assert_eq!(PI.round(&ZERO), THREE);
    assert_eq!(NEGATIVE_PI.round(&ZERO), NEGATIVE_THREE);
    assert_eq!(Dec64::new(449, -2).round(&ZERO), FOUR);
    assert_eq!(Dec64::new(450, -2).round(&ZERO), FIVE);
    assert_eq!(MAXINT.round(&ZERO), MAXINT);
}

#[test]
fn test_all_signum() {
    assert!(NAN.signum().is_nan());
    assert_eq!(ZERO.signum(), ZERO);
    assert_eq!(MINNUM.signum(), ONE);
    assert_eq!(ONE.signum(), ONE);
    assert_eq!(NEGATIVE_ONE.signum(), NEGATIVE_ONE);
    assert_eq!(NEGATIVE_MAXINT.signum(), NEGATIVE_ONE);
}

#[test]
fn test_all_subtract() {
    assert!((NAN - THREE).is_nan());
    assert_eq!(ZERO - PI, NEGATIVE_PI);
    assert_eq!(ZERO - NEGATIVE_PI, PI);
    assert_eq!(ONE - EPSILON, ALMOST_ONE);
    assert_eq!(ONE - ALMOST_ONE, EPSILON);
    assert_eq!(TEN - SIX, FOUR);
    assert_eq!(MAXINT - MAXINT_PLUS, NEGATIVE_THREE);
    assert_eq!(MAXNUM - MAXNUM, ZERO);
}

#[test]
fn test_all_new() {
    assert_eq!(Dec64::new(0, 0), ZERO);
    assert_eq!(Dec64::new(1, 0), ONE);
    assert_eq!(Dec64::new(-1, 127), Dec64::new(-1, 127));
    assert_eq!(Dec64::new(1, -128), NAN);
}
