// SPDX-License-Identifier: GPL-2.0-only
use super::*;
#[test]
fn anchor_equation_contains_input_uncertainty_and_identity_jacobian() {
    let row = anchor_equation([-0.2, 0.4], [-0.1, 0.3], 1, 3).unwrap();
    let q = |value| num_rational::BigRational::from_float(value).unwrap();
    assert!(q(row.value[0]) <= q(-0.2) - q(0.3));
    assert!(q(row.value[1]) >= q(0.4) - q(-0.1));
    assert_eq!(row.jacobian, [[0., 0.], [1., 1.], [0., 0.]]);
}
