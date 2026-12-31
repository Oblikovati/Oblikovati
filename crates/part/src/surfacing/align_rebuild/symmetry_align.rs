// SPDX-License-Identifier: GPL-2.0-only
//! Align one side of a surface to the mirror image of the same surface (#4405).
//!
//! A surface and its image join at the plane with continuous derivatives when each odd derivative
//! across the side is normal to the plane, and each even one is in it. The condition is linear,
//! thus each CV column across the side has an exact solution of its own.
use super::{
    align_locks::require_unit_weights,
    surface_align::{SurfaceEdgeContinuityReport, measure_surface_edge_continuity},
    surface_align_helpers::{
        boundary_derivative_matrix, continuity_rank, edge_layout, read_boundary_row,
        write_boundary_row,
    },
};
use crate::{
    surfacing::{
        primary_surfaces::NurbsSurfacePatch,
        symmetry::{SurfaceBoundaryEdge, SymmetryPlane, mirror_brep_body_across_plane},
        tool_contract::ContinuityOrder,
    },
    tolerances::DIRECTION_TOL,
    vec3,
};
use serde::{Deserialize, Serialize};

const EDGES: [SurfaceBoundaryEdge; 4] = [
    SurfaceBoundaryEdge::UMin,
    SurfaceBoundaryEdge::UMax,
    SurfaceBoundaryEdge::VMin,
    SurfaceBoundaryEdge::VMax,
];

/// What a surface must have at the symmetry plane.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SymmetryAlign {
    pub plane: SymmetryPlane,
    /// The side to align. Without a value it is the side that is nearest to the plane.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub edge: Option<SurfaceBoundaryEdge>,
    pub continuity: ContinuityOrder,
    /// Move the side to the plane. If not, a gap stays.
    pub project_position: bool,
    pub tangent_scale: f64,
}

impl SymmetryAlign {
    /// The side of `surface` that this alignment changes.
    ///
    /// # Example
    /// `let side = align.side_of(&surface);`
    pub fn side_of(&self, surface: &NurbsSurfacePatch) -> SurfaceBoundaryEdge {
        self.edge.unwrap_or_else(|| self.nearest_side(surface))
    }

    /// The side with the smallest mean distance of its CVs.
    fn nearest_side(&self, surface: &NurbsSurfacePatch) -> SurfaceBoundaryEdge {
        let gap = |edge: SurfaceBoundaryEdge| {
            let row = read_boundary_row(&surface.cv_grid, edge, 0);
            let sum: f64 = row.iter().map(|at| self.height(*at).abs()).sum();
            sum / row.len() as f64
        };
        let nearest = EDGES.into_iter().min_by(|a, b| gap(*a).total_cmp(&gap(*b)));
        nearest.unwrap_or(EDGES[0])
    }

    fn height(&self, at: [f64; 3]) -> f64 {
        vec3::dot(vec3::sub(at, self.plane.origin), self.plane.normal)
    }

    /// The part of the derivative number `order` that the image has too.
    fn symmetric_part(&self, order: usize, value: [f64; 3]) -> [f64; 3] {
        let normal = self.plane.normal;
        let across = vec3::scale(normal, vec3::dot(value, normal));
        match order {
            0 if self.project_position => vec3::sub(value, vec3::scale(normal, self.height(value))),
            0 => value,
            1 => vec3::scale(across, self.tangent_scale),
            _ if order % 2 == 1 => across,
            _ => vec3::sub(value, across),
        }
    }

    /// The new CVs of one column across the side, from its CVs that are nearest to the side.
    fn solve_column(
        &self,
        column: &[[f64; 3]],
        basis: &[Vec<f64>],
    ) -> Result<Vec<[f64; 3]>, String> {
        let mut solved: Vec<[f64; 3]> = Vec::with_capacity(column.len());
        for (order, parts) in basis.iter().enumerate() {
            let value = combine(&parts[..=order], column);
            let wanted = self.symmetric_part(order, value);
            if order == 1 {
                require_crossing(column[0], value, wanted)?;
            }
            let known = combine(&parts[..order], &solved);
            solved.push(vec3::scale(vec3::sub(wanted, known), 1.0 / parts[order]));
        }
        Ok(solved)
    }
}

/// A side whose tangent is in the plane has no direction in which the image can continue.
fn require_crossing(at: [f64; 3], tangent: [f64; 3], wanted: [f64; 3]) -> Result<(), String> {
    if vec3::norm(wanted) > DIRECTION_TOL * vec3::norm(tangent) {
        return Ok(());
    }
    Err(format!(
        "the surface is parallel to the symmetry plane at {at:?} cm: expected a side that goes to \
         the plane"
    ))
}

fn combine(parts: &[f64], points: &[[f64; 3]]) -> [f64; 3] {
    let terms = parts.iter().zip(points);
    terms.fold([0.0; 3], |sum, (part, at)| {
        vec3::add(sum, vec3::scale(*at, *part))
    })
}

/// Align the side of `surface` to its image in the plane.
///
/// # Example
/// `let aligned = align_to_mirror(&half_hood, &align)?;`
pub fn align_to_mirror(
    surface: &NurbsSurfacePatch,
    align: &SymmetryAlign,
) -> Result<NurbsSurfacePatch, String> {
    let Some(rank) = continuity_rank(align.continuity) else {
        return Ok(surface.clone());
    };
    let edge = align.side_of(surface);
    require_rows(surface, edge, rank)?;
    let (degree, knots, count, ..) = edge_layout(surface, edge);
    let basis = boundary_derivative_matrix(degree, knots, count, edge, rank)?;
    with_solved_rows(
        surface,
        edge,
        |column| align.solve_column(column, &basis),
        rank,
    )
}

fn require_rows(
    surface: &NurbsSurfacePatch,
    edge: SurfaceBoundaryEdge,
    rank: usize,
) -> Result<(), String> {
    let (degree, _, count, ..) = edge_layout(surface, edge);
    if degree >= rank && count > rank {
        return Ok(());
    }
    Err(format!(
        "insufficient free CV rows: {} for the continuity, the surface has {count} with degree \
         {degree}",
        rank + 1
    ))
}

fn with_solved_rows(
    surface: &NurbsSurfacePatch,
    edge: SurfaceBoundaryEdge,
    solve: impl Fn(&[[f64; 3]]) -> Result<Vec<[f64; 3]>, String>,
    rank: usize,
) -> Result<NurbsSurfacePatch, String> {
    (0..=rank).try_for_each(|depth| require_unit_weights(surface, edge, depth))?;
    let rows: Vec<_> = (0..=rank)
        .map(|depth| read_boundary_row(&surface.cv_grid, edge, depth))
        .collect();
    let column = |index: usize| rows.iter().map(|row| row[index]).collect::<Vec<_>>();
    let columns = (0..rows[0].len()).map(|index| solve(&column(index)));
    let columns = columns.collect::<Result<Vec<_>, _>>()?;
    let mut result = surface.clone();
    for depth in 0..=rank {
        let row: Vec<_> = columns.iter().map(|column| column[depth]).collect();
        write_boundary_row(&mut result.cv_grid, None, edge, depth, &row);
    }
    Ok(result)
}

/// Measure the joint between `surface` and its image along `edge`.
///
/// # Example
/// `let joint = measure_mirror_joint(&surface, &plane, SurfaceBoundaryEdge::UMin, 17)?;`
pub fn measure_mirror_joint(
    surface: &NurbsSurfacePatch,
    plane: &SymmetryPlane,
    edge: SurfaceBoundaryEdge,
    samples: usize,
) -> Result<SurfaceEdgeContinuityReport, String> {
    let image = mirror_brep_body_across_plane(&surface.to_brep_body_model(), plane)?;
    let image = image.faces[0].surface.bspline.as_ref();
    let image = image.ok_or("the image of a NURBS surface: expected a NURBS surface")?;
    let image = NurbsSurfacePatch::from_bspline_surface_model(image).map_err(|e| e.to_string())?;
    // A mirror reverses the direction U.
    let side = match edge {
        SurfaceBoundaryEdge::UMin => SurfaceBoundaryEdge::UMax,
        SurfaceBoundaryEdge::UMax => SurfaceBoundaryEdge::UMin,
        same => same,
    };
    measure_surface_edge_continuity(&image, side, surface, edge, samples)
}

#[cfg(test)]
#[path = "symmetry_align_tests.rs"]
mod tests;
