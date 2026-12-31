// SPDX-License-Identifier: GPL-2.0-only
//! The two ends of a curve, with its direction and its curvature there (#4405).

use super::differential::{curve_curvature_and_normal, edge_curve_and_range};
use crate::{
    tolerances::SINGULARITY_TOL,
    vec3::{normalize, scale},
};
use martensite_tkbrep::topods::Shape;
use martensite_tkg3d::adaptor3d::Adaptor3dCurve;

type Vec3 = [f64; 3];

/// One end of a curve.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct CurveEnd {
    pub(crate) at: Vec3,
    /// The unit direction in which the curve would go on after this end.
    pub(crate) outward: Vec3,
    /// The curvature (1/cm) in the direction to the center of the curvature.
    pub(crate) curvature: Vec3,
}

/// The start and the end of an edge.
pub(crate) fn curve_ends(edge: &Shape) -> Result<[CurveEnd; 2], String> {
    let (curve, start, end) = edge_curve_and_range(edge)?;
    let read = |parameter: f64, sign: f64| {
        let (at, d1, d2) = curve.d2(parameter).map_err(|cause| cause.to_string())?;
        let [d1, d2] = [d1, d2].map(|it| [it.x(), it.y(), it.z()]);
        let along = normalize(d1, SINGULARITY_TOL);
        let along = along.ok_or("the end of the curve has no direction")?;
        let (curvature, toward) = curve_curvature_and_normal(d1, d2);
        Ok::<_, String>(CurveEnd {
            at: [at.x(), at.y(), at.z()],
            outward: scale(along, sign),
            curvature: scale(toward, curvature),
        })
    };
    Ok([read(start, -1.0)?, read(end, 1.0)?])
}
