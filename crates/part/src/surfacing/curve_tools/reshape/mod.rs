// SPDX-License-Identifier: GPL-2.0-only
//! Edit Curve operations that give a curve another length, place, or direction (#4405).
//!
//! Each of them keeps the degree and the weights of its source, and refuses a closed source, which
//! has no end to work on.
mod contact;
mod cut_places;
mod divide;
mod extend;
mod fit_chain;
mod project_tangent;
mod rails;
mod similarity;
mod stretch;

pub use cut_places::CutPlaces;
pub(crate) use cut_places::Cutters;
pub(crate) use divide::divide_curve;
pub use divide::{CurveDivision, CutOutput, KeptPieces};
pub(crate) use extend::extend_curve;
pub use fit_chain::ChainFit;
pub(crate) use fit_chain::fit_chain;
pub(crate) use project_tangent::{ContactTarget, project_tangent};
pub use project_tangent::{TangentAlign, TangentProjection};
pub use rails::RailTransform;
pub(crate) use rails::transform_to_rails;
pub(crate) use stretch::stretch_curve;

use crate::surfacing::curves::NurbsCurve3D;

/// The first and the last point of an open curve.
fn open_ends(curve: &NurbsCurve3D) -> Result<[[f64; 3]; 2], String> {
    if curve.meets_itself() {
        return Err("closed curve: expected an open curve, which has two ends".into());
    }
    let (start, end) = curve.domain();
    Ok([curve.eval(start), curve.eval(end)])
}

/// The same curve with each control point moved by `place`.
fn with_moved_points(curve: &NurbsCurve3D, place: impl Fn([f64; 3]) -> [f64; 3]) -> NurbsCurve3D {
    let mut moved = curve.clone();
    for point in &mut moved.control_points {
        *point = place(*point);
    }
    moved
}

#[cfg(test)]
#[path = "test_curves.rs"]
mod test_curves;
