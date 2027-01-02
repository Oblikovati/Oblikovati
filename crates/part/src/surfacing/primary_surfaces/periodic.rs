// SPDX-License-Identifier: GPL-2.0-only
//! Surfaces without a start in one direction (#4405).
//!
//! A patch always has a first and a last row. A full turn has the same place in both, thus the
//! surface without the last row, and with one period of knots, has the same shape.
use super::{NurbsSurfacePatch, PrimarySurfaceError};
use crate::feature::non_parametric_base::{BrepBodyModel, BsplineSurfaceModel};

impl NurbsSurfacePatch {
    /// The sheet of a patch whose arcs make a full turn in U, as a surface that is periodic in U.
    ///
    /// Example: `let body = turned.to_periodic_body_model();`
    pub(crate) fn to_periodic_body_model(&self) -> BrepBodyModel {
        let mut body = self.to_brep_body_model();
        let surfaces = body.faces.iter_mut();
        for surface in surfaces.filter_map(|face| face.surface.bspline.as_mut()) {
            close_u(surface);
        }
        body
    }
}

fn close_u(surface: &mut BsplineSurfaceModel) {
    let row = surface.poles_v.unsigned_abs() as usize;
    surface.poles.truncate(surface.poles.len() - row);
    if let Some(weights) = surface.weights.as_mut() {
        weights.truncate(weights.len() - row);
    }
    surface.knots_u.pop();
    surface.knots_u.remove(0);
    surface.poles_u -= 1;
    surface.periodic_u = true;
}

impl BsplineSurfaceModel {
    /// The number of knots before the domain in U and in V. A period starts at its first knot.
    ///
    /// Example: a surface of degree 2 and 3 without a period gives `[2, 3]`.
    pub(crate) fn outer_knots(&self) -> [usize; 2] {
        [
            (self.periodic_u, self.degree_u),
            (self.periodic_v, self.degree_v),
        ]
        .map(|(is_periodic, degree)| match is_periodic {
            true => 0,
            false => degree.unsigned_abs() as usize,
        })
    }

    /// The same shape with a first and a last row in U, as each patch has them.
    ///
    /// Example: `let clamped = model.opened_u()?;`
    pub(crate) fn opened_u(&self) -> Result<Self, PrimarySurfaceError> {
        let row = self.poles_v.unsigned_abs() as usize;
        let [first, last] = self.period_u(row)?;
        let mut open = self.clone();
        open.poles.extend_from_slice(&self.poles[..row]);
        if let Some(weights) = open.weights.as_mut() {
            weights.extend_from_within(..row);
        }
        open.knots_u.insert(0, first);
        open.knots_u.push(last);
        (open.poles_u, open.periodic_u) = (self.poles_u + 1, false);
        Ok(open)
    }

    /// The first and the last knot of the period in U. Only a knot with the multiplicity of the
    /// degree gives a first row that is a row of poles.
    fn period_u(&self, row: usize) -> Result<[f64; 2], PrimarySurfaceError> {
        let (count, degree) = (self.poles.len(), self.degree_u);
        let ends = self.knots_u.first().zip(self.knots_u.last());
        let Some((first, last)) = ends.filter(|_| count >= row) else {
            let expected = format!("{count} poles: expected rows of {row} and knots");
            return Err(refuse(expected));
        };
        let repeats = self.knots_u.iter().filter(|knot| *knot == first).count();
        if repeats != degree.unsigned_abs() as usize {
            let expected = format!("{repeats} first knots: expected {degree}, as the degree");
            return Err(refuse(expected));
        }
        Ok([*first, *last])
    }
}

fn refuse(reason: String) -> PrimarySurfaceError {
    PrimarySurfaceError::InvalidInput(format!("periodic surface with {reason}"))
}

#[cfg(test)]
#[path = "periodic_tests.rs"]
mod tests;
