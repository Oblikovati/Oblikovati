// SPDX-License-Identifier: GPL-2.0-only
//! A border of a cage that continues a surface (#4405).
//!
//! The border of this type of surface has no second derivative across it. Thus the curvature of the
//! target is that of the smooth surface one face away from the border, and not at the border.
use super::{
    AlignedPart, SubdCage, SubdError,
    chains::{Chain, Edge, refused},
};
use crate::{
    surfacing::{
        primary_surfaces::NurbsSurfacePatch,
        surface_jet::{SurfaceJet, section_curvature},
    },
    tolerances::{FINE_NUMERIC_TOL, GEOMETRIC_COINCIDENCE_TOL, SQUARED_LENGTH_TOL},
    vec3,
};
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

type Point = [f64; 3];

/// More passes than a row with 4/6 of its own share needs to reach the rounding.
const TANGENT_PASSES: usize = 100;

/// The direction in which a vertex goes to its surface.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum SurfaceProjection {
    Closest,
    X,
    Y,
    Z,
}

/// The rows of a border that go to a surface.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum SurfaceContact {
    /// The border, and the first row beside it in the tangent planes of the surface.
    Tangent,
    /// Also the second row, which gives the curvature of the surface.
    Curvature,
}

/// How a border goes to a surface.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct SurfaceAlignment {
    pub part: AlignedPart,
    pub projection: SurfaceProjection,
    pub contact: SurfaceContact,
}

/// A place on the target with its unit normal and its parameters.
struct Foot {
    at: Point,
    normal: Point,
    uv: [f64; 2],
}

impl SubdCage {
    /// Put a row of border vertices on `patch`, and continue the patch with the rows beside it.
    ///
    /// Example: `let made = cage.aligned_to_surface(&[0, 1, 2], &patch, alignment)?;`
    pub(crate) fn aligned_to_surface(
        &self,
        vertices: &[usize],
        patch: &NurbsSurfacePatch,
        alignment: SurfaceAlignment,
    ) -> Result<SubdCage, SubdError> {
        let row = self.border_row_of(vertices)?;
        let feet = self.feet(&row, patch, alignment.projection)?;
        let rows = self.rows_beside(&row, alignment.contact)?;
        let mut made = self.clone();
        let places = feet.iter().map(|foot| foot.at);
        let targets: Vec<(usize, Point)> = row.vertices.iter().copied().zip(places).collect();
        made.put_on(&targets, alignment.part)?;
        let steps = self.steps_into(&made, &row, (&rows[0], &feet), alignment.part)?;
        made.continue_surface((&row, &rows), &steps, (patch, &feet))?;
        made.validate()?;
        Ok(made)
    }

    /// Put the rows beside the border at their steps from it.
    fn continue_surface(
        &mut self,
        (row, rows): (&Chain, &[Vec<usize>]),
        steps: &[Point],
        (patch, feet): (&NurbsSurfacePatch, &[Foot]),
    ) -> Result<(), SubdError> {
        for (position, step) in steps.iter().enumerate() {
            let start = self.vertices[row.vertices[position]];
            self.vertices[rows[0][position]] = vec3::add(start, *step);
            if let Some(second) = rows.get(1) {
                let bend = bend_at(patch, &feet[position], *step)?;
                let along = vec3::add(start, vec3::scale(*step, 2.0));
                self.vertices[second[position]] = vec3::add(along, bend);
            }
        }
        Ok(())
    }

    fn feet(
        &self,
        row: &Chain,
        patch: &NurbsSurfacePatch,
        projection: SurfaceProjection,
    ) -> Result<Vec<Foot>, SubdError> {
        let foot = |vertex: &usize| foot_of(patch, self.vertices[*vertex], projection);
        let feet: Vec<Option<Foot>> = row.vertices.iter().map(foot).collect();
        let found = row.vertices.iter().zip(&feet);
        let missed = found.filter_map(|(vertex, foot)| foot.is_none().then_some(*vertex));
        let missed: Vec<usize> = missed.collect();
        if missed.is_empty() {
            return Ok(feet.into_iter().flatten().collect());
        }
        let way = format!("miss the surface in the direction {projection:?}");
        let expected = "expected a surface beside the complete row";
        Err(refused(format!(
            "the vertices {missed:?} {way}, {expected}"
        )))
    }

    /// The one or two rows beside a border row, each in the order of the border row.
    fn rows_beside(
        &self,
        row: &Chain,
        contact: SurfaceContact,
    ) -> Result<Vec<Vec<usize>>, SubdError> {
        let (beside, border) = (self.vertices_beside(), self.border());
        let mut rows = vec![Vec::new(), Vec::new()];
        for (position, vertex) in row.vertices.iter().copied().enumerate() {
            let next = inner_neighbor(row, position, &beside[vertex], &border);
            let next = next.ok_or_else(|| irregular(vertex, contact))?;
            rows[0].push(next);
            if contact == SurfaceContact::Curvature {
                let after = self.edge_after([vertex, next], &beside, &border);
                rows[1].push(after.ok_or_else(|| irregular(vertex, contact))?[1]);
            }
        }
        rows.retain(|row| !row.is_empty());
        require_separate(row, &rows)?;
        Ok(rows)
    }

    /// From each vertex of the border to that of the next row: in the tangent plane, and as long
    /// as the edges of the border. The handle of the surface is then a third of such an edge.
    fn steps_into(
        &self,
        moved: &SubdCage,
        row: &Chain,
        (inner, feet): (&[usize], &[Foot]),
        part: AlignedPart,
    ) -> Result<Vec<Point>, SubdError> {
        let step = |position: usize| {
            let ends = [row.vertices[position], inner[position]];
            let direction = self.direction_beside(ends, feet[position].normal)?;
            Ok(vec3::scale(direction, moved.edge_length_at(row, position)))
        };
        let steps = (0..feet.len()).map(step);
        let steps = steps.collect::<Result<Vec<Point>, SubdError>>()?;
        Ok(match part {
            AlignedPart::ControlCage => steps,
            AlignedPart::LimitSurface => surface_tangents(row, steps, feet),
        })
    }

    /// The direction of an edge in the plane of the surface.
    fn direction_beside(&self, [start, end]: Edge, normal: Point) -> Result<Point, SubdError> {
        let edge = vec3::sub(self.vertices[end], self.vertices[start]);
        let level = vec3::normalize(without_part_along(edge, normal), SQUARED_LENGTH_TOL);
        level.ok_or_else(|| {
            refused(format!(
                "the face at vertex {start} is square to the surface, expected it beside the surface"
            ))
        })
    }

    /// The mean length of the edges of the row at one of its vertices.
    fn edge_length_at(&self, row: &Chain, position: usize) -> f64 {
        let place = |position: usize| self.vertices[row.vertices[position]];
        let sides = row.beside(position);
        let lengths = sides
            .iter()
            .map(|side| vec3::dist(place(position), place(*side)));
        lengths.sum::<f64>() / sides.len() as f64
    }
}

/// The vertex of the next row: the only neighbor in the inside, or at a corner of the cage the
/// neighbor on the other side of the corner.
fn inner_neighbor(
    row: &Chain,
    position: usize,
    beside: &BTreeSet<usize>,
    border: &BTreeSet<Edge>,
) -> Option<usize> {
    let vertex = row.vertices[position];
    let on_border = |to: usize| border.contains(&[vertex, to]) || border.contains(&[to, vertex]);
    let mut inside = beside.iter().copied().filter(|to| !on_border(*to));
    match (inside.next(), inside.next()) {
        (Some(only), None) => Some(only),
        (None, _) => {
            let own = row.beside(position);
            let is_own = |to: &usize| own.iter().any(|at| row.vertices[*at] == *to);
            beside.iter().copied().find(|to| !is_own(to))
        }
        _ => None,
    }
}

fn irregular(vertex: usize, contact: SurfaceContact) -> SubdError {
    refused(format!(
        "vertex {vertex} has no regular rows of faces beside it, expected them for a {contact:?} \
         contact"
    ))
}

/// The surface mixes the step at a vertex with the two beside it. Change the steps until the mixed
/// step is in the tangent plane of the target.
fn surface_tangents(row: &Chain, mut steps: Vec<Point>, feet: &[Foot]) -> Vec<Point> {
    for _ in 0..TANGENT_PASSES {
        let mut largest: f64 = 0.0;
        for (position, foot) in feet.iter().enumerate() {
            let off = off_plane(row, &steps, position, foot.normal);
            let normal = vec3::scale(foot.normal, off);
            steps[position] = vec3::sub(steps[position], normal);
            largest = largest.max(off.abs());
        }
        if largest <= FINE_NUMERIC_TOL {
            break;
        }
    }
    steps
}

/// How far the step at a position must move. The corner of a border has only its own step.
fn off_plane(row: &Chain, steps: &[Point], position: usize, normal: Point) -> f64 {
    let [before, after] = row.beside(position)[..] else {
        return vec3::dot(steps[position], normal);
    };
    let sides = vec3::add(steps[before], steps[after]);
    vec3::dot(steps[position], normal) + vec3::dot(sides, normal) / 4.0
}

/// The second row leaves the tangent plane by this step.
fn bend_at(patch: &NurbsSurfacePatch, foot: &Foot, step: Point) -> Result<Point, SubdError> {
    let jet = SurfaceJet::of_patch(patch, foot.uv);
    let direction = vec3::normalize(step, SQUARED_LENGTH_TOL);
    let curvature = direction.and_then(|it| section_curvature(&jet, foot.normal, it));
    let reason = || refused(format!("the surface has no curvature at {:?}", foot.at));
    let height = curvature.ok_or_else(reason)? * vec3::norm_sq(step);
    Ok(vec3::scale(foot.normal, height))
}

fn without_part_along(v: Point, normal: Point) -> Point {
    vec3::sub(v, vec3::scale(normal, vec3::dot(v, normal)))
}

/// The place on the surface for a vertex, or nothing when its line misses the surface.
fn foot_of(patch: &NurbsSurfacePatch, from: Point, projection: SurfaceProjection) -> Option<Foot> {
    let uv = match projection {
        SurfaceProjection::Closest => patch.closest_point_uv(from).0,
        SurfaceProjection::X => foot_along(patch, from, [1.0, 0.0, 0.0])?,
        SurfaceProjection::Y => foot_along(patch, from, [0.0, 1.0, 0.0])?,
        SurfaceProjection::Z => foot_along(patch, from, [0.0, 0.0, 1.0])?,
    };
    let at = patch.eval(uv[0], uv[1]);
    let normal = SurfaceJet::of_patch(patch, uv).normal()?;
    Some(Foot { at, normal, uv })
}

/// The line through a point meets the surface where the two have the same shadow along it.
fn foot_along(patch: &NurbsSurfacePatch, from: Point, axis: Point) -> Option<[f64; 2]> {
    let mut shadow = patch.clone();
    let places = shadow.cv_grid.iter_mut().flatten();
    places.for_each(|at| *at = without_part_along(*at, axis));
    let (uv, _, gap) = shadow.closest_point_uv(without_part_along(from, axis));
    (gap <= GEOMETRIC_COINCIDENCE_TOL).then_some(uv)
}

/// A narrow body has one vertex in two rows, which cannot have two places.
fn require_separate(row: &Chain, rows: &[Vec<usize>]) -> Result<(), SubdError> {
    let mut known = BTreeSet::new();
    let mut all = row.vertices.iter().chain(rows.iter().flatten());
    match all.find(|vertex| !known.insert(**vertex)) {
        None => Ok(()),
        Some(vertex) => Err(refused(format!(
            "vertex {vertex} is in two rows beside the border, expected {} separate rows of faces",
            rows.len()
        ))),
    }
}

#[cfg(test)]
#[path = "align_surface_tests.rs"]
mod tests;
