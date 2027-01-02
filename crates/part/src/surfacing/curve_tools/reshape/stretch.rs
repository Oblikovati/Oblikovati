// SPDX-License-Identifier: GPL-2.0-only
//! Stretch: one end goes to a new place, and the curve keeps its form about the other end (#4405).
use super::{
    open_ends,
    similarity::{Similarity, turn_between},
    with_moved_points,
};
use crate::{surfacing::curves::NurbsCurve3D, tolerances::CONFUSION_TOL, vec3};

/// Move the end, or the start, of `curve` to `position`. A floating curve also gets a parameter
/// range that follows its new length; else the knots stay.
///
/// # Example
/// `let longer = stretch_curve(&line, false, [2.0, 0.0, 0.0], false)?;`
pub(crate) fn stretch_curve(
    curve: &NurbsCurve3D,
    moves_start: bool,
    position: [f64; 3],
    is_floating: bool,
) -> Result<NurbsCurve3D, String> {
    let [start, end] = open_ends(curve)?;
    let (moved, fixed) = if moves_start {
        (start, end)
    } else {
        (end, start)
    };
    let change = stretch_about(fixed, moved, position)?;
    let mut stretched = with_moved_points(curve, |point| change.place(point));
    if is_floating {
        scale_knots(&mut stretched.knots, change.scale);
    }
    Ok(stretched)
}

/// The change that keeps `fixed` and moves `moved` to `position`.
fn stretch_about(
    fixed: [f64; 3],
    moved: [f64; 3],
    position: [f64; 3],
) -> Result<Similarity, String> {
    let (before, after) = (vec3::sub(moved, fixed), vec3::sub(position, fixed));
    let length = vec3::norm(after);
    if !length.is_finite() || length <= CONFUSION_TOL {
        return Err(format!(
            "stretch to {position:?}: expected a place away from the other end {fixed:?}"
        ));
    }
    Ok(Similarity {
        from: fixed,
        to: fixed,
        turn: turn_between(before, after),
        scale: length / vec3::norm(before),
    })
}

/// One factor on all steps of the knots does not change the form of the curve.
fn scale_knots(knots: &mut [f64], factor: f64) {
    let first = knots[0];
    for knot in knots {
        *knot = first + (*knot - first) * factor;
    }
}

#[cfg(test)]
#[path = "stretch_tests.rs"]
mod tests;
