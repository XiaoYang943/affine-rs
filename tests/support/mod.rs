#![allow(dead_code)]

use affine_rs::{Affine, DEFAULT_EPSILON};

pub fn assert_affine_close(actual: Affine, expected: Affine) {
    assert!(
        actual.approx_eq(expected, DEFAULT_EPSILON),
        "actual: {actual:?}, expected: {expected:?}"
    );
}
