#![allow(clippy::float_cmp)]

mod support;

use affine_rs::{Affine, AffineError};
use support::assert_affine_close;

#[test]
fn transforms_a_point() {
    let transform = Affine::translation(1.0, 5.0);
    assert_eq!(transform.transform_point([1.0, 1.0]), [2.0, 6.0]);
    assert_eq!(transform * [1.0, 1.0], [2.0, 6.0]);
}

#[test]
fn composition_applies_right_hand_side_first() {
    let transform = Affine::translation(10.0, 20.0).compose(Affine::uniform_scale(2.0));
    assert_eq!(transform.transform_point([3.0, 4.0]), [16.0, 28.0]);
    assert_eq!(
        (Affine::translation(10.0, 20.0) * Affine::uniform_scale(2.0)).transform_point([3.0, 4.0]),
        [16.0, 28.0]
    );
}

#[test]
fn transforms_points_in_place() {
    let mut points = [[0.0, 0.0], [1.0, 2.0]];
    Affine::translation(10.0, 20.0).transform_points_in_place(&mut points);
    assert_eq!(points, [[10.0, 20.0], [11.0, 22.0]]);
}

#[test]
fn inverse_round_trip() {
    let transform = Affine::translation(10.0, 20.0)
        .compose(Affine::rotation(37.0))
        .compose(Affine::scale(2.0, 3.0));
    let inverse = transform.inverse().expect("transform should be invertible");

    assert_affine_close(inverse.compose(transform), Affine::IDENTITY);
    assert_affine_close(transform.compose(inverse), Affine::IDENTITY);
}

#[test]
fn inverse_rejects_degenerate_transform() {
    assert_eq!(
        Affine::scale(0.0, 1.0).inverse(),
        Err(AffineError::NonInvertibleTransform)
    );
}

#[test]
fn inverse_rejects_non_finite_transform() {
    assert_eq!(
        Affine::new(f64::NAN, 0.0, 0.0, 0.0, 1.0, 0.0).inverse(),
        Err(AffineError::NonFiniteTransform)
    );
}
