// SPDX-License-Identifier: GPL-2.0-only
use super::*;

/// `u` and `v` with a degree of 2.
fn coordinates() -> [Net; 2] {
    let u = Net::new(vec![vec![0.0, 1.0], vec![0.0, 1.0]]);
    let v = Net::new(vec![vec![0.0, 0.0], vec![1.0, 1.0]]);
    [u, v].map(Net::with_second_degree)
}

#[test]
fn a_product_has_the_values_of_its_factors() {
    let [u, v] = coordinates();
    let product = u.times(&u).times(&v);
    assert_eq!(product.degrees(), [6, 6]);
    let [low, high] = product.split(Along::U);
    assert_eq!(
        low.corners().map(|it| (it * 1e9).round() / 1e9),
        [0.0, 0.0, 0.0, 0.25]
    );
    assert!((high.corners()[3] - 1.0).abs() < 1e-12);
}

#[test]
fn a_derivative_is_the_slope() {
    let [u, v] = coordinates();
    let slope = u.times(&v).derivative(Along::V);
    assert!((slope.corners()[1] - 1.0).abs() < 1e-12);
    assert!(slope.corners()[0].abs() < 1e-12);
}

#[test]
fn the_coefficients_limit_the_values_of_each_half() {
    let [u, v] = coordinates();
    let wave = u.times(&u).plus(-1.0, &u.times(&v));
    let [low, high] = wave.limits();
    for half in [Along::U, Along::V]
        .iter()
        .flat_map(|along| wave.split(*along))
    {
        let [least, most] = half.limits();
        assert!(low <= least && most <= high);
    }
}
