// SPDX-License-Identifier: GPL-2.0-only
//! The sizes of the spans of a surface or of a curve, for the check before a data transfer (#4405).

use super::{
    bezier_pieces::face_pieces, differential::edge_curve_and_range, edge_length::length_to,
    locator_geometry::edge_place, nurbs_extract::edge_to_bspline_model,
};
use crate::{
    feature::non_parametric_base::BsplineCurveModel,
    surfacing::{primary_surfaces::NurbsSurfacePatch, surface_jet::SurfaceJet},
    vec3::{cross, norm},
};
use martensite_tkbrep::topods::{self, Shape};

type Vec3 = [f64; 3];

/// The equal parts of a span for an integral. Each part has three places.
const PARTS: usize = 6;

/// One span of a surface between its knots.
pub(crate) struct SpanSize {
    /// The lengths in cm of its middle lines along `u` and `v`.
    pub(crate) lengths: [f64; 2],
    /// The area in cm².
    pub(crate) area: f64,
    pub(crate) at: Vec3,
}

/// The integral of `value` from 0 to 1 with the quadrature of Gauss.
fn integral(value: impl Fn(f64) -> f64) -> f64 {
    let far = 0.6_f64.sqrt();
    let places = [(-far, 5.0), (0.0, 8.0), (far, 5.0)];
    let step = 1.0 / PARTS as f64;
    let part = |index: usize| {
        let middle = (index as f64 + 0.5) * step;
        let sum = places.map(|(at, weight)| weight * value(middle + at * step / 2.0));
        sum.iter().sum::<f64>() * step / 18.0
    };
    (0..PARTS).map(part).sum()
}

fn size_of(patch: &NurbsSurfacePatch) -> SpanSize {
    let along = |uv: [f64; 2]| SurfaceJet::of_patch(patch, uv).first;
    let area = |u: f64, v: f64| {
        let [along_u, along_v] = along([u, v]);
        norm(cross(along_u, along_v))
    };
    SpanSize {
        lengths: [
            integral(|u| norm(along([u, 0.5])[0])),
            integral(|v| norm(along([0.5, v])[1])),
        ],
        area: integral(|u| integral(|v| area(u, v))),
        at: patch.eval(0.5, 0.5),
    }
}

/// The spans of the full surface of a face, as its file has them.
pub(crate) fn surface_spans(face: &Shape) -> Result<Vec<SpanSize>, String> {
    let pieces = face_pieces(face)?;
    Ok(pieces.iter().map(|piece| size_of(&piece.patch())).collect())
}

/// The spline that a data transfer writes for an edge.
pub(crate) fn curve_form(edge: &Shape) -> Result<BsplineCurveModel, String> {
    let (curve, start, end) = edge_curve_and_range(edge)?;
    let edge = topods::edge(edge).map_err(|cause| cause.to_string())?;
    edge_to_bspline_model(&edge, &curve, start, end)
}

/// The length in cm and the middle of each span of an edge between the `inner` knots, which are parts
/// (0 to 1) of its range.
pub(crate) fn curve_spans(
    edge: &Shape,
    inner: impl Iterator<Item = f64>,
) -> Result<Vec<(f64, Vec3)>, String> {
    let ends: Vec<f64> = [0.0].into_iter().chain(inner).chain([1.0]).collect();
    let span = |[from, to]: &[f64; 2]| {
        let length = length_to(edge, *to)? - length_to(edge, *from)?;
        Ok((length, edge_place(edge, (from + to) / 2.0)?))
    };
    ends.array_windows().map(span).collect()
}
