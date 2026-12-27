// SPDX-License-Identifier: GPL-2.0-only
//! The matrix of a graphics node: 16 cells, row by row, with the translation in the last column.

/// The place of a node in the document.
pub(super) struct NodeMatrix(Option<[[f64; 4]; 3]>);

impl NodeMatrix {
    /// No cells mean that the node is not moved. The store accepts only 0 or 16 cells.
    pub(super) fn new(cells: &[f64]) -> Self {
        let rows =
            || std::array::from_fn(|row| std::array::from_fn(|column| cells[row * 4 + column]));
        Self((!cells.is_empty()).then(rows))
    }

    pub(super) fn point(&self, at: [f64; 3]) -> [f64; 3] {
        let Some(rows) = &self.0 else { return at };
        rows.map(|row| row[0] * at[0] + row[1] * at[1] + row[2] * at[2] + row[3])
    }

    /// A normal follows the cofactors of the matrix, so that it stays perpendicular to its surface
    /// when the scales of the axes are different. The sign keeps it outside of a mirrored surface.
    pub(super) fn normal(&self, normal: [f64; 3]) -> [f64; 3] {
        let Some(rows) = &self.0 else { return normal };
        let [a, b, c] = rows.map(|row| [row[0], row[1], row[2]]);
        let cofactors = [cross(b, c), cross(c, a), cross(a, b)];
        let side = dot(a, cofactors[0]).signum();
        cofactors.map(|row| side * dot(row, normal))
    }
}

fn cross(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

fn dot(a: [f64; 3], b: [f64; 3]) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
