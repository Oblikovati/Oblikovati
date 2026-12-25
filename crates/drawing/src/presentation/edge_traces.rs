// SPDX-License-Identifier: GPL-2.0-only
//! The model edge under a curve that a view shows, for clients that name edges by their key (#4399).

use super::{ModelEdges, model_edges::ANCHOR_REACH_MM};
use crate::DISPLAY_MESH;
use oblikovati_foundation::PlanarCurve;

/// One model edge as a line on the sheet.
struct EdgeTrace<'a> {
    key: &'a str,
    points: Vec<[f64; 2]>,
    low: [f64; 2],
    high: [f64; 2],
}

/// All model edges of a view as lines on the sheet, the edge nearest to the viewer first.
pub(crate) struct EdgeTraces<'a>(Vec<EdgeTrace<'a>>);

impl<'a> EdgeTraces<'a> {
    pub(crate) fn of(edges: &'a ModelEdges<'_>) -> Self {
        let deflection = DISPLAY_MESH.chord_error / edges.scale() / 10.0;
        let trace = |(key, curve): (&'a str, &PlanarCurve)| {
            let points = curve.display_points(deflection).into_iter();
            EdgeTrace::new(key, points.filter_map(|point| edges.place(point)).collect())
        };
        Self(edges.named().map(trace).collect())
    }

    /// The key of the first edge that has all these points; `None` for hatching, outlines, and
    /// silhouettes, which are not edges of the model.
    pub(crate) fn key_under(&self, points: &[[f64; 2]]) -> Option<&'a str> {
        let has_all = |trace: &&EdgeTrace<'a>| points.iter().all(|point| trace.has(*point));
        self.0.iter().find(has_all).map(|trace| trace.key)
    }
}

impl<'a> EdgeTrace<'a> {
    fn new(key: &'a str, points: Vec<[f64; 2]>) -> Self {
        let bound = |start: f64, pick: fn(f64, f64) -> f64| {
            [0, 1].map(|k| points.iter().map(|point| point[k]).fold(start, pick))
        };
        let (low, high) = (
            bound(f64::INFINITY, f64::min),
            bound(f64::NEG_INFINITY, f64::max),
        );
        Self {
            key,
            points,
            low,
            high,
        }
    }

    fn has(&self, point: [f64; 2]) -> bool {
        // Both lines can be a chord of the same arc.
        let reach = ANCHOR_REACH_MM + DISPLAY_MESH.chord_error;
        let is_near = |k: usize| (self.low[k] - reach..=self.high[k] + reach).contains(&point[k]);
        is_near(0)
            && is_near(1)
            && self
                .points
                .windows(2)
                .any(|side| gap(point, [side[0], side[1]]) <= reach)
    }
}

fn gap(point: [f64; 2], [start, end]: [[f64; 2]; 2]) -> f64 {
    let along = [end[0] - start[0], end[1] - start[1]];
    let from = [point[0] - start[0], point[1] - start[1]];
    let length = along[0].hypot(along[1]);
    let place = match length > crate::tolerances::GEOM_EPS {
        true => ((from[0] * along[0] + from[1] * along[1]) / (length * length)).clamp(0.0, 1.0),
        false => 0.0,
    };
    (from[0] - place * along[0]).hypot(from[1] - place * along[1])
}
