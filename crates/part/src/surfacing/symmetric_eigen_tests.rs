// SPDX-License-Identifier: GPL-2.0-only
//! Eigenvalues of matrices with known values.
use super::*;

/// The largest difference between `matrix` times a column and the column times its eigenvalue.
fn error<const N: usize>(matrix: [[f64; N]; N]) -> f64 {
    let (sizes, columns) = symmetric_eigen(matrix, 20 * N * N);
    let gaps = (0..N).flat_map(|at| {
        (0..N).map(move |row| {
            let product: f64 = (0..N).map(|it| matrix[row][it] * columns[it][at]).sum();
            (product - sizes[at] * columns[row][at]).abs()
        })
    });
    gaps.fold(0.0, f64::max)
}

#[test]
fn each_column_keeps_its_direction() {
    assert!(error([[2.0, 1.0], [1.0, 2.0]]) < 1e-14);
    assert!(error([[4.0, 1.0, 0.5], [1.0, 3.0, -2.0], [0.5, -2.0, 1.0]]) < 1e-13);
    let row = |row: usize| {
        std::array::from_fn(|column| {
            1.0 / (1 + row + column) as f64 + f64::from(u8::from(row == column))
        })
    };
    let hilbert: [[f64; 6]; 6] = std::array::from_fn(row);
    assert!(error(hilbert) < 1e-13);
}

#[test]
fn the_values_of_two_by_two_are_one_and_three() {
    let (mut sizes, _) = symmetric_eigen([[2.0, 1.0], [1.0, 2.0]], 8);
    sizes.sort_by(f64::total_cmp);
    assert!(
        (sizes[0] - 1.0).abs() < 1e-15 && (sizes[1] - 3.0).abs() < 1e-15,
        "{sizes:?}"
    );
}
