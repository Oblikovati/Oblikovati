// SPDX-License-Identifier: GPL-2.0-only
//! Strokes of one 3D sketch (#4308).

use super::types::{
    SketchLineStyle, SketchOverlayPalette, SketchPointStyle, SketchRenderBatch,
    SketchRenderDecline, SketchRenderItem, SketchRenderPrimitive,
};
use crate::sketch::SketchEntityId;
use crate::spatial_sketch::SpatialSketch;

/// Segments of a curve that has no chord-based sampler of its own.
const FREEFORM_SEGMENTS: usize = 64;
const TURN_SEGMENTS: usize = 48;
/// The finest and coarsest division of a full circle.
const CIRCLE_SEGMENTS: std::ops::RangeInclusive<usize> = 24..=512;

/// The strokes of a captured 3D sketch. Only round curves depend on the zoom.
#[derive(Debug)]
pub(super) struct SpatialStrokes(SpatialSketch);

type Stroke = Result<Vec<[f64; 3]>, String>;

impl SpatialStrokes {
    pub(super) fn capture(sketch: &SpatialSketch) -> Self {
        Self(sketch.clone())
    }

    pub(super) fn append(
        &self,
        deflection: f64,
        palette: &SketchOverlayPalette,
        batch: &mut SketchRenderBatch,
    ) {
        let sketch = self.0.id().0;
        for (entity, stroke) in self.strokes(deflection) {
            match stroke {
                Ok(points) => batch.items.push(SketchRenderItem {
                    entity_key: Some((sketch, entity.0)),
                    is_text: false,
                    primitive: path(points, palette),
                }),
                Err(cause) => batch.declines.push(SketchRenderDecline {
                    sketch,
                    entity: entity.0,
                    cause,
                }),
            }
        }
        let points = self.0.points().iter();
        batch.items.extend(points.map(|point| SketchRenderItem {
            entity_key: Some((sketch, point.id.0)),
            is_text: false,
            primitive: SketchRenderPrimitive::Point3D {
                position: point.position,
                style: SketchPointStyle::Dot,
                color: palette.geometry.clone(),
                transient: false,
            },
        }));
    }

    pub(super) fn strokes(&self, deflection: f64) -> Vec<(SketchEntityId, Stroke)> {
        let mut strokes = self.straight_and_round(deflection);
        strokes.extend(self.freeform());
        strokes.extend(self.derived());
        strokes
    }

    fn straight_and_round(&self, deflection: f64) -> Vec<(SketchEntityId, Stroke)> {
        let sketch = &self.0;
        let lines = sketch.lines().iter().map(|line| {
            let ends = sketch.line_endpoints(line).map(|(a, b)| vec![a, b]);
            (line.id, ends.ok_or_else(missing_points))
        });
        let arcs = sketch.arcs().iter().map(|arc| {
            let fraction = arc.sweep_radians.abs() / std::f64::consts::TAU;
            let full = circle_segments(arc.radius, deflection) as f64;
            let segments = (full * fraction).ceil() as usize;
            let points = sketch.arc_points(arc);
            let points =
                points.map(|(center, start, _)| arc.sample_points(center, start, segments));
            (arc.id, points.ok_or_else(missing_points))
        });
        let circles = sketch.circles().iter().map(|circle| {
            let segments = circle_segments(circle.radius, deflection);
            (circle.id, Ok(circle.sample_points(segments)))
        });
        lines.chain(arcs).chain(circles).collect()
    }

    fn freeform(&self) -> Vec<(SketchEntityId, Stroke)> {
        let sketch = &self.0;
        let splines = sketch.splines().iter().map(|spline| {
            let vertices = sketch.spline_control_positions(spline);
            let points = vertices.map(|points| spline.sample_points(&points, FREEFORM_SEGMENTS));
            (spline.id, points.ok_or_else(missing_points))
        });
        let helices = sketch.helices().iter();
        let helices = helices.map(|helix| (helix.id, helix.sample_points(TURN_SEGMENTS)));
        let equations = sketch.equation_curves().iter();
        let equations = equations.map(|curve| (curve.id, curve.sample_points(FREEFORM_SEGMENTS)));
        splines.chain(helices).chain(equations).collect()
    }

    fn derived(&self) -> Vec<(SketchEntityId, Stroke)> {
        let sketch = &self.0;
        let through = |ids: &[SketchEntityId]| {
            let points = ids.iter().map(|id| Some(sketch.point(*id)?.position));
            points
                .collect::<Option<Vec<_>>>()
                .ok_or_else(missing_points)
        };
        let intersections = sketch.intersection_curves().iter();
        let intersections = intersections.map(|curve| (curve.id, through(&curve.endpoints)));
        let on_faces = sketch.curves_on_face().iter();
        let on_faces = on_faces.map(|curve| {
            let points = sketch.curve_on_face_samples(curve);
            (curve.id, points.ok_or_else(missing_points))
        });
        let projected = sketch.projected_curves().iter();
        let projected = projected.map(|curve| (curve.id, Ok(curve.projected_points.clone())));
        let included = sketch.included_curves().iter().map(|curve| {
            let points = sketch.included_curve_samples(curve);
            (curve.id, points.ok_or_else(missing_points))
        });
        let silhouettes = sketch.silhouette_curves().iter().flat_map(|curve| {
            let segments = curve.segments.iter();
            segments.map(|segment| (curve.id, Ok(segment.to_vec())))
        });
        let on_surfaces = intersections.chain(on_faces).chain(projected);
        on_surfaces.chain(included).chain(silhouettes).collect()
    }
}

fn path(points: Vec<[f64; 3]>, palette: &SketchOverlayPalette) -> SketchRenderPrimitive {
    SketchRenderPrimitive::Paths3D {
        paths: vec![points],
        color: palette.geometry.clone(),
        line_style: SketchLineStyle::Solid,
        width: 1.0,
        transient: false,
    }
}

fn missing_points() -> String {
    "3D curve: expected all of its points in the sketch".into()
}

/// The number of chords that keeps the distance to a full circle below `deflection`.
fn circle_segments(radius: f64, deflection: f64) -> usize {
    let half_angle = (1.0 - (deflection / radius).clamp(0.0, 1.0)).acos();
    let chords = (std::f64::consts::PI / half_angle).ceil();
    // A zero deflection gives infinity, which the cast turns into the upper limit.
    (chords as usize).clamp(*CIRCLE_SEGMENTS.start(), *CIRCLE_SEGMENTS.end())
}
