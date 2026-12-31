// SPDX-License-Identifier: GPL-2.0-only
//! Explicit Control of Align Surface: the degree and the spans across the aligned edge (#4405).
use super::{surface_align_helpers::edge_layout, surface_align_refine::transform_surface_curves};
use crate::surfacing::{
    curves::NurbsCurve3D, curves_validate::MAX_DEGREE, fit_axis::FitAxis,
    primary_surfaces::NurbsSurfacePatch, symmetry::SurfaceBoundaryEdge,
};
use serde::{Deserialize, Serialize};

/// The largest number of spans that a user can set.
const MOST_SPANS: usize = 64;

/// The structure of the moved surface across the edge. `None` is automatic: the surface keeps its
/// value, and the alignment adds what the continuity needs.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AlignStructure {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub degree: Option<usize>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub spans: Option<usize>,
}

impl AlignStructure {
    /// True when the user gave no value.
    ///
    /// # Example
    /// `assert!(AlignStructure::default().is_automatic());`
    pub fn is_automatic(&self) -> bool {
        *self == Self::default()
    }

    /// The surface with this structure, and the rows that the alignment can solve on it.
    pub(super) fn applied(
        &self,
        moved: &NurbsSurfacePatch,
        edge: SurfaceBoundaryEdge,
        rank: usize,
    ) -> Result<(NurbsSurfacePatch, usize), String> {
        let shaped = self.shaped(moved, edge)?;
        let rank = self.solvable_rank(&shaped, edge, rank)?;
        Ok((shaped, rank))
    }

    /// The surface with this structure. It has the shape of `moved` where the structure permits it.
    fn shaped(
        &self,
        moved: &NurbsSurfacePatch,
        edge: SurfaceBoundaryEdge,
    ) -> Result<NurbsSurfacePatch, String> {
        let Some(axis) = self.axis(moved, edge)? else {
            return Ok(moved.clone());
        };
        let is_u = matches!(edge, SurfaceBoundaryEdge::UMin | SurfaceBoundaryEdge::UMax);
        let (u, v) = match is_u {
            true => (axis.degree, moved.v_degree),
            false => (moved.u_degree, axis.degree),
        };
        transform_surface_curves(moved, is_u, u, v, |curve| through_places(curve, &axis))
    }

    /// The degree and the knots across the edge, or `None` when the surface has them already.
    fn axis(
        &self,
        moved: &NurbsSurfacePatch,
        edge: SurfaceBoundaryEdge,
    ) -> Result<Option<FitAxis>, String> {
        let (old_degree, knots, rows, ..) = edge_layout(moved, edge);
        let (start, end) = (knots[old_degree], knots[rows]);
        let degree = self.degree.unwrap_or(old_degree);
        if self.spans.is_none() && degree == old_degree {
            return Ok(None);
        }
        let spans = self.spans.unwrap_or(rows - old_degree);
        check("degree", degree, MAX_DEGREE)?;
        check("spans", spans, MOST_SPANS)?;
        Ok(Some(uniform_axis(start, end, (degree, spans))))
    }

    /// The rows that the alignment can solve. The user decides the structure, thus a surface with
    /// too few rows is refused, and a low degree gives a lower continuity, which the report tells.
    fn solvable_rank(
        &self,
        moved: &NurbsSurfacePatch,
        edge: SurfaceBoundaryEdge,
        rank: usize,
    ) -> Result<usize, String> {
        let (degree, _, rows, ..) = edge_layout(moved, edge);
        if self.is_automatic() {
            return Ok(rank);
        }
        if rows <= rank {
            return Err(format!(
                "Not enough rows for the requested continuity: it needs {}, and the surface has \
                 {rows}. Increase the degree or the spans.",
                rank + 1
            ));
        }
        Ok(rank.min(degree))
    }
}

fn check(name: &str, value: usize, most: usize) -> Result<(), String> {
    match (1..=most).contains(&value) {
        true => Ok(()),
        false => Err(format!("align {name} {value}: expected 1 to {most}")),
    }
}

/// Equal spans on the present domain, thus the trims of the surface keep their places.
fn uniform_axis(start: f64, end: f64, (degree, spans): (usize, usize)) -> FitAxis {
    let unit = FitAxis::uniform(degree, spans);
    let knots: Vec<_> = unit
        .knots
        .iter()
        .map(|at| start + at * (end - start))
        .collect();
    FitAxis::new(degree, &knots)
}

/// The curve with the degree and the knots of `axis` that is equal to `curve` at its places.
pub(super) fn through_places(curve: &NurbsCurve3D, axis: &FitAxis) -> Result<NurbsCurve3D, String> {
    let row = axis
        .places()
        .into_iter()
        .map(|at| weighted_point(curve, at));
    let poles = axis.solve_rows(vec![row.collect()])?.remove(0);
    let points = poles.iter().map(|[x, y, z, w]| [x / w, y / w, z / w]);
    let weights = poles.iter().map(|pole| pole[3]).collect();
    let weights = curve.weights.is_some().then_some(weights);
    NurbsCurve3D::from_explicit(axis.degree, points.collect(), weights, axis.knots.clone())
}

/// The place on the curve in homogeneous coordinates. The weight is 1 for a curve without weights.
fn weighted_point(curve: &NurbsCurve3D, at: f64) -> [f64; 4] {
    let weights = curve.weights.as_ref().map(|weights| NurbsCurve3D {
        control_points: weights.iter().map(|weight| [*weight, 0.0, 0.0]).collect(),
        weights: None,
        ..curve.clone()
    });
    let weight = weights.map_or(1.0, |weights| weights.eval(at)[0]);
    let [x, y, z] = curve.eval(at).map(|part| part * weight);
    [x, y, z, weight]
}

#[cfg(test)]
#[path = "align_structure_tests.rs"]
mod tests;
