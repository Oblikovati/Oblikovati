// SPDX-License-Identifier: GPL-2.0-only
//! Eigenvalues and eigenvectors of a symmetric matrix by Jacobi rotations.
use crate::tolerances::MACHINE_GUARD_TOL;

type Square<const N: usize> = [[f64; N]; N];

/// The eigenvalues of `matrix`, and their directions as the columns of the second value. The search
/// ends after `rotations`, or when only the diagonal is not zero.
///
/// Example: `let (sizes, columns) = symmetric_eigen([[2.0, 0.0], [0.0, 1.0]], 8);`
pub(crate) fn symmetric_eigen<const N: usize>(
    mut matrix: Square<N>,
    rotations: usize,
) -> ([f64; N], Square<N>) {
    let unit = |row: usize| std::array::from_fn(|column| f64::from(u8::from(row == column)));
    let mut columns: Square<N> = std::array::from_fn(unit);
    for _ in 0..rotations {
        let (p, q, most) = largest_outside(&matrix);
        if most <= MACHINE_GUARD_TOL {
            break;
        }
        rotate(&mut matrix, &mut columns, [p, q]);
    }
    (std::array::from_fn(|at| matrix[at][at]), columns)
}

/// The place and the size of the largest value that is not on the diagonal.
fn largest_outside<const N: usize>(matrix: &Square<N>) -> (usize, usize, f64) {
    let places = (0..N).flat_map(|row| (row + 1..N).map(move |column| (row, column)));
    places.fold((0, 1, 0.0), |largest, (row, column)| {
        let size = matrix[row][column].abs();
        match size > largest.2 {
            true => (row, column, size),
            false => largest,
        }
    })
}

/// Make the value at the row `p` and the column `q` zero.
fn rotate<const N: usize>(a: &mut Square<N>, columns: &mut Square<N>, [p, q]: [usize; 2]) {
    let (app, aqq, apq) = (a[p][p], a[q][q], a[p][q]);
    let tau = (aqq - app) / (2.0 * apq);
    let t = tau.signum() / (tau.abs() + (1.0 + tau * tau).sqrt());
    let (c, s) = (1.0 / (1.0 + t * t).sqrt(), t / (1.0 + t * t).sqrt());
    (a[p][p], a[q][q], a[p][q], a[q][p]) = (app - t * apq, aqq + t * apq, 0.0, 0.0);
    for r in (0..N).filter(|r| *r != p && *r != q) {
        let (arp, arq) = (a[r][p], a[r][q]);
        (a[r][p], a[p][r]) = (c * arp - s * arq, c * arp - s * arq);
        (a[r][q], a[q][r]) = (s * arp + c * arq, s * arp + c * arq);
    }
    for row in columns {
        let (vp, vq) = (row[p], row[q]);
        (row[p], row[q]) = (c * vp - s * vq, s * vp + c * vq);
    }
}

#[cfg(test)]
#[path = "symmetric_eigen_tests.rs"]
mod tests;
