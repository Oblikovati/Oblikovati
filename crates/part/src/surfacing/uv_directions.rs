// SPDX-License-Identifier: GPL-2.0-only
//! A change of the U and V directions of a NURBS face that keeps its place in space (#4405).
//!
//! A trim, an earlier trim stage, and a curve on the surface are curves in U and V. They change in
//! the same function as the surface, thus no caller can leave one of them in its old place.
use crate::feature::non_parametric_base::{
    BrepBodyModel, BrepFaceModel, BrepLoopModel, BsplineCurve2dModel, BsplineSurfaceModel,
};
use serde::{Deserialize, Serialize};

/// Which direction changes. Each of the three turns the U x V normal to the other side.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum UvChange {
    ReverseU,
    ReverseV,
    SwapUv,
}

/// The number of natural sides of a patch.
const SIDES: usize = 4;

impl UvChange {
    /// The changed side that has the place of each side before the change. The kernel gives the
    /// sides of a full patch in the sequence U start, V start, U end, V end.
    const fn natural_sides(self) -> [usize; SIDES] {
        match self {
            Self::ReverseU => [2, 1, 0, 3],
            Self::ReverseV => [0, 3, 2, 1],
            Self::SwapUv => [1, 0, 3, 2],
        }
    }
}

/// Change the directions of each NURBS face of `body`. The shape and the trims keep their place.
/// Two equal changes give the control points of the source again without a difference.
///
/// # Example
/// `change_uv_directions(&mut body, UvChange::ReverseU)?;`
pub fn change_uv_directions(body: &mut BrepBodyModel, change: UvChange) -> Result<(), String> {
    let mut faces = body.faces.iter_mut();
    faces.try_for_each(|face| change_face_uv(face, change))
}

/// Change one face with its trims, its trim stages, and its curves on the surface.
pub(super) fn change_face_uv(face: &mut BrepFaceModel, change: UvChange) -> Result<(), String> {
    let kind = &face.surface.kind;
    let surface = face.surface.bspline.as_mut().ok_or_else(|| {
        format!("U and V of a face with surface kind {kind:?}: expected \"bspline\"")
    })?;
    let sums = change_surface_uv(surface, change)?;
    for trim in all_trim_loops(face) {
        // The area stays on the left side of a loop, thus its sequence turns with the normal.
        trim.uses.reverse();
        for side in &mut trim.uses {
            side.opposed = !side.opposed;
            side.pcurve
                .iter_mut()
                .for_each(|it| move_curve(it, sums, change));
        }
    }
    let on_surface = face.curves_on_surface.iter_mut();
    on_surface.for_each(|curve| move_curve(curve, sums, change));
    Ok(())
}

/// The loops of the face and of its trim stages: an untrim uses the stages on the same surface.
fn all_trim_loops(face: &mut BrepFaceModel) -> impl Iterator<Item = &mut BrepLoopModel> {
    let stages = face.trim_stages.iter_mut();
    let earlier = stages.flat_map(|stage| &mut stage.loops);
    face.loops.iter_mut().chain(earlier)
}

fn move_curve(curve: &mut BsplineCurve2dModel, [along, across]: [f64; 2], change: UvChange) {
    for pole in &mut curve.poles {
        match change {
            UvChange::ReverseU => pole.x = along - pole.x,
            UvChange::ReverseV => pole.y = across - pole.y,
            UvChange::SwapUv => std::mem::swap(&mut pole.x, &mut pole.y),
        }
    }
}

/// Change the surface only, and give for U and V the sum of the two ends of its knots.
pub(crate) fn change_surface_uv(
    surface: &mut BsplineSurfaceModel,
    change: UvChange,
) -> Result<[f64; 2], String> {
    let places = old_places(grid_size(surface)?, change);
    let sums = [knot_sum(&surface.knots_u)?, knot_sum(&surface.knots_v)?];
    surface.poles = places.iter().map(|at| surface.poles[*at]).collect();
    if let Some(weights) = &mut surface.weights {
        *weights = places.iter().map(|at| weights[*at]).collect();
    }
    change_knots(surface, sums, change);
    Ok(sums)
}

/// For each control point after `change`, its index before the change.
fn old_places([rows, columns]: [usize; 2], change: UvChange) -> Vec<usize> {
    let place = |row: usize, column: usize| match change {
        UvChange::ReverseU => (rows - 1 - row) * columns + column,
        UvChange::ReverseV => row * columns + columns - 1 - column,
        UvChange::SwapUv => column * columns + row,
    };
    let [new_rows, new_columns] = match change {
        UvChange::SwapUv => [columns, rows],
        _ => [rows, columns],
    };
    let places = (0..new_rows).flat_map(|row| (0..new_columns).map(move |column| (row, column)));
    places.map(|(row, column)| place(row, column)).collect()
}

fn change_knots(surface: &mut BsplineSurfaceModel, sums: [f64; 2], change: UvChange) {
    match change {
        UvChange::ReverseU => reverse_knots(&mut surface.knots_u, sums[0]),
        UvChange::ReverseV => reverse_knots(&mut surface.knots_v, sums[1]),
        UvChange::SwapUv => {
            std::mem::swap(&mut surface.knots_u, &mut surface.knots_v);
            std::mem::swap(&mut surface.degree_u, &mut surface.degree_v);
            std::mem::swap(&mut surface.poles_u, &mut surface.poles_v);
            std::mem::swap(&mut surface.periodic_u, &mut surface.periodic_v);
        }
    }
}

fn reverse_knots(knots: &mut [f64], sum: f64) {
    knots.reverse();
    knots.iter_mut().for_each(|knot| *knot = sum - *knot);
}

fn knot_sum(knots: &[f64]) -> Result<f64, String> {
    let ends = knots.first().zip(knots.last());
    let sum = ends.map(|(first, last)| first + last);
    sum.filter(|sum| sum.is_finite())
        .ok_or_else(|| format!("surface knots {knots:?}: expected finite ends"))
}

fn grid_size(surface: &BsplineSurfaceModel) -> Result<[usize; 2], String> {
    let (rows, columns) = (surface.poles_u, surface.poles_v);
    let [u, v] = [rows, columns].map(|count| usize::try_from(count).unwrap_or(0));
    let count = u.saturating_mul(v);
    let weights = surface.weights.as_ref().map_or(count, Vec::len);
    if u < 2 || v < 2 || surface.poles.len() != count || weights != count {
        let poles = surface.poles.len();
        return Err(format!(
            "surface with {rows} x {columns} CVs, {poles} poles, and {weights} weights: expected \
             2 x 2 or more CVs with one pole and one weight each"
        ));
    }
    Ok([u, v])
}

/// The number that each edge of the changed `body` had before `change`, in the sequence of its
/// edges. A name of an edge has this number, thus it stays on the same edge in space.
///
/// # Example
/// `let numbers = edge_numbers_before(&body, UvChange::SwapUv);`
pub(crate) fn edge_numbers_before(body: &BrepBodyModel, change: UvChange) -> Vec<usize> {
    let mut numbers = Vec::new();
    for face in &body.faces {
        if face.loops.is_empty() {
            let start = numbers.len();
            numbers.extend(change.natural_sides().map(|side| start + side));
        }
        for trim in &face.loops {
            let start = numbers.len();
            numbers.extend((start..start + trim.uses.len()).rev());
        }
    }
    numbers
}

#[cfg(test)]
#[path = "uv_directions_tests.rs"]
mod tests;
