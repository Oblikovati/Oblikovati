// SPDX-License-Identifier: GPL-2.0-only
//! The sketch shape of one exact curve of a silhouette (#4397). A line stays a line and a circle
//! stays a circle. The command and the update after a model change both read it (#4405).

use super::{
    projected_shape::{ProjectedShape, ProjectedSpline, line_or_point},
    solid_projection_refresh::{PROJ_COLLINEAR_TOL_CM, distance},
};
use crate::sketch::SketchSplineKind;
use oblikovati_api::types::SPLINE_FIT_SMOOTH;
use oblikovati_foundation::{PlanarArc, PlanarCurve};

// tol:geometric — chord error (cm) of the points that a spline interpolates on an elliptic arc.
const ELLIPSE_ARC_CHORD_CM: f64 = 1.0e-3;

impl ProjectedShape {
    pub(crate) fn of_outline(curve: &PlanarCurve) -> Self {
        match curve {
            PlanarCurve::Segment { start, end } => line_or_point([*start, *end]),
            PlanarCurve::Arc(arc) => conic(arc),
            PlanarCurve::Path(points) => fit(points),
        }
    }
}

fn conic(arc: &PlanarArc) -> ProjectedShape {
    match (arc.is_circular(), arc.is_closed()) {
        (true, true) => ProjectedShape::Circle {
            center: arc.center,
            radius: arc.radii[0],
        },
        (true, false) => {
            let places = [arc.center, arc.point_at(arc.start), arc.point_at(arc.end())];
            ProjectedShape::Arc(places, arc.sweep > 0.0)
        }
        (false, true) => ProjectedShape::Ellipse(arc.center, arc.axis, arc.radii),
        // A sketch has no elliptic arc, thus a spline goes through exact points of the arc.
        (false, false) => fit(&PlanarCurve::Arc(*arc).display_points(ELLIPSE_ARC_CHORD_CM)),
    }
}

fn fit(points: &[[f64; 2]]) -> ProjectedShape {
    let open = match points {
        [first, open @ .., last]
            if open.len() >= 2 && distance(*first, *last) < PROJ_COLLINEAR_TOL_CM =>
        {
            &points[..points.len() - 1]
        }
        _ => points,
    };
    ProjectedShape::Spline(ProjectedSpline {
        places: open.to_vec(),
        closed: open.len() < points.len(),
        kind: SketchSplineKind::Fit {
            method: SPLINE_FIT_SMOOTH,
        },
        tension: 0,
    })
}
