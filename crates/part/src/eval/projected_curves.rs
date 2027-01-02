// SPDX-License-Identifier: GPL-2.0-only
//! The edges of the bodies as flat cubic Bézier curves, for a vector drawing (#4405).

use super::evaluated::{EvaluatedPart, eval_err};
use crate::{
    compat_math::dot,
    kernel::{NamedSolid, body_queries::collect_unique_shapes},
};
use martensite_tkbrep::{
    brep::BRepTool,
    brep_adaptor::BRepAdaptorCurve,
    topods::{self, Shape},
};
use martensite_tkg3d::{adaptor3d::Adaptor3dCurve, top_abs::ShapeEnum};
use oblikovati_foundation::DomainError;

type Flat = [f64; 2];
/// The four poles of one cubic Bézier curve, in mm.
pub(crate) type CubicSegment = [Flat; 4];

/// The places of one segment where the fit must be near the curve.
const CHECKS: usize = 16;
/// A corner inside an edge needs many divisions; more than this gives no visible change.
const MOST_DIVISIONS: usize = 24;
const MM_PER_CM: f64 = 10.0;

/// An edge as the drawing sees it: its curve and the two directions of the drawing.
struct DrawnEdge<'a> {
    curve: BRepAdaptorCurve,
    axes: &'a [[f64; 3]; 2],
    tolerance_mm: f64,
}

/// A parameter with the point and the change of the point there.
#[derive(Clone, Copy)]
struct Station {
    at: f64,
    point: Flat,
    change: Flat,
}

fn text(cause: impl std::fmt::Display) -> String {
    cause.to_string()
}

fn between(poles: &CubicSegment, part: f64) -> Flat {
    let rest = 1.0 - part;
    let weights = [
        rest * rest * rest,
        3.0 * rest * rest * part,
        3.0 * rest * part * part,
        part * part * part,
    ];
    [0, 1].map(|axis| {
        weights
            .iter()
            .zip(poles)
            .map(|(w, pole)| w * pole[axis])
            .sum()
    })
}

/// The cubic curve with the points and the directions of both ends.
fn hermite(start: &Station, end: &Station) -> CubicSegment {
    let third = (end.at - start.at) / 3.0;
    let after = [0, 1].map(|axis| start.point[axis] + third * start.change[axis]);
    let before = [0, 1].map(|axis| end.point[axis] - third * end.change[axis]);
    [start.point, after, before, end.point]
}

impl DrawnEdge<'_> {
    fn flat(&self, [x, y, z]: [f64; 3]) -> Flat {
        self.axes.map(|axis| MM_PER_CM * dot([x, y, z], axis))
    }

    fn station(&self, at: f64) -> Result<Station, String> {
        let (place, change) = self.curve.d1(at).map_err(text)?;
        Ok(Station {
            at,
            point: self.flat([place.x(), place.y(), place.z()]),
            change: self.flat([change.x(), change.y(), change.z()]),
        })
    }

    fn segments(&self) -> Result<Vec<CubicSegment>, String> {
        let first = self.curve.first_parameter().map_err(text)?;
        let last = self.curve.last_parameter().map_err(text)?;
        let mut waiting = vec![(self.station(first)?, self.station(last)?, 0)];
        let mut found = Vec::new();
        while let Some((start, end, divisions)) = waiting.pop() {
            let segment = hermite(&start, &end);
            if divisions == MOST_DIVISIONS || self.is_near(&segment, [start.at, end.at])? {
                found.push(segment);
                continue;
            }
            let middle = self.station((start.at + end.at) / 2.0)?;
            waiting.push((middle, end, divisions + 1));
            waiting.push((start, middle, divisions + 1));
        }
        Ok(found)
    }

    /// The distance at equal parameters is never less than the distance of the curves.
    fn is_near(&self, segment: &CubicSegment, [start, end]: [f64; 2]) -> Result<bool, String> {
        for check in 1..CHECKS {
            let part = check as f64 / CHECKS as f64;
            let place = self
                .curve
                .value(start + part * (end - start))
                .map_err(text)?;
            let [x, y] = self.flat([place.x(), place.y(), place.z()]);
            let [fit_x, fit_y] = between(segment, part);
            if (x - fit_x).hypot(y - fit_y) > self.tolerance_mm {
                return Ok(false);
            }
        }
        Ok(true)
    }
}

fn drawn_edge(
    edge: &Shape,
    axes: &[[f64; 3]; 2],
    tolerance_mm: f64,
) -> Result<Vec<CubicSegment>, String> {
    let edge = topods::edge(edge).map_err(text)?;
    let drawn = DrawnEdge {
        curve: BRepAdaptorCurve::with_edge(&edge).map_err(text)?,
        axes,
        tolerance_mm,
    };
    drawn.segments()
}

/// An edge that the drawing sees as a point has no curve.
fn has_length(segments: &[CubicSegment], tolerance_mm: f64) -> bool {
    let Some([[x, y], ..]) = segments.first() else {
        return false;
    };
    let mut poles = segments.iter().flatten();
    poles.any(|pole| (pole[0] - x).hypot(pole[1] - y) > tolerance_mm)
}

fn is_point(edge: &Shape) -> Result<bool, String> {
    BRepTool::degenerated(&topods::edge(edge).map_err(text)?).map_err(text)
}

impl EvaluatedPart {
    /// Project the edges of the bodies `body_keys` along the normal of `axes`, the directions to
    /// the right and up in the drawing. The curves are at most `tolerance_mm` from the edges. No
    /// key stands for all bodies. An edge that becomes a point stays away.
    ///
    /// # Example
    /// ```no_run
    /// # fn f(part: &oblikovati_part::EvaluatedPart) {
    /// let top = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0]];
    /// let curves = part.projected_edges(&[], &top, 0.005).unwrap();
    /// # }
    /// ```
    pub fn projected_edges(
        &self,
        body_keys: &[String],
        axes: &[[f64; 3]; 2],
        tolerance_mm: f64,
    ) -> Result<Vec<Vec<[[f64; 2]; 4]>>, DomainError> {
        let mut curves = Vec::new();
        for body in self.bodies_with_keys(body_keys)? {
            let edges = self.edges_to_draw(body);
            for edge in edges.map_err(|cause| eval_err("edges of a body", cause))? {
                let segments = drawn_edge(&edge, axes, tolerance_mm);
                curves.push(segments.map_err(|cause| eval_err("drawn edge", cause))?);
            }
        }
        curves.retain(|segments| has_length(segments, tolerance_mm));
        Ok(curves)
    }

    fn edges_to_draw(&self, body: &NamedSolid) -> Result<Vec<Shape>, String> {
        let shape = body.native_shape(self.scope(), self.document_guid())?;
        let mut drawn = Vec::new();
        for edge in collect_unique_shapes(shape, ShapeEnum::Edge, ShapeEnum::Shape)? {
            if !is_point(&edge)? {
                drawn.push(edge);
            }
        }
        Ok(drawn)
    }
}

#[cfg(test)]
#[path = "projected_curves_tests.rs"]
mod tests;
