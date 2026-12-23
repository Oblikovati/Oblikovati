// SPDX-License-Identifier: GPL-2.0-only
//! Values of the 3D vector operations.
use crate::Vec3;

const A: [f64; 3] = [3.0, 4.0, 0.0];
const B: [f64; 3] = [1.0, -2.0, 5.0];

#[test]
fn sums_products_and_interpolation_work_on_each_component() {
    assert_eq!(Vec3::add(A, B), [4.0, 2.0, 5.0]);
    assert_eq!(Vec3::sub(A, B), [2.0, 6.0, -5.0]);
    assert_eq!(Vec3::scale(B, -2.0), [-2.0, 4.0, -10.0]);
    assert_eq!(Vec3::lerp(A, B, 0.0), A);
    assert_eq!(Vec3::lerp(A, B, 0.5), [2.0, 1.0, 2.5]);
}

#[test]
fn a_cross_product_is_square_to_both_vectors_and_right_handed() {
    let cross = Vec3::cross(A, B);
    assert_eq!(cross, [20.0, -15.0, -10.0]);
    assert_eq!((Vec3::dot(cross, A), Vec3::dot(cross, B)), (0.0, 0.0));
    assert_eq!(Vec3::cross(B, A), Vec3::scale(cross, -1.0));
}

#[test]
fn lengths_and_distances_are_euclidean() {
    assert_eq!((Vec3::norm(A), Vec3::norm_sq(A)), (5.0, 25.0));
    let far = Vec3::add(B, A);
    assert_eq!((Vec3::dist(B, far), Vec3::dist_sq(B, far)), (5.0, 25.0));
}

#[test]
fn a_vector_without_a_length_has_no_direction() {
    let unit = Vec3::normalize(A, 1e-12).unwrap();
    assert!(Vec3::dist(unit, [0.6, 0.8, 0.0]) < 1e-15);
    assert_eq!(Vec3::normalize([0.0; 3], 1e-12), None);
    assert_eq!(Vec3::normalize([1e-3, 0.0, 0.0], 1e-3), None);
}
