// SPDX-License-Identifier: GPL-2.0-only
//! Strokes of one 3D sketch (#4308).

use super::spatial_style::{SpatialCurveLook, SpatialCurveLooks, free_or_fixed};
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
        (palette, formats_hidden): (&SketchOverlayPalette, bool),
        batch: &mut SketchRenderBatch,
    ) {
        let sketch = self.0.id().0;
        let looks = SpatialCurveLooks::read(&self.0, formats_hidden);
        for (entity, stroke) in self.strokes(deflection) {
            append_spatial_stroke(sketch, entity, stroke, looks.of(entity, palette), batch);
        }
        self.append_axes_and_points(sketch, palette, batch);
    }

    fn append_axes_and_points(
        &self,
        sketch: u64,
        palette: &SketchOverlayPalette,
        batch: &mut SketchRenderBatch,
    ) {
        for helix in self.0.helices() {
            batch.items.push(helix_axis_item(sketch, helix, palette));
        }
        super::spatial_spline_aids::append(&self.0, palette, batch);
        // A hidden polygon hides its vertices, and no click finds them.
        let points = self.0.points().iter();
        for point in points.filter(|it| !self.0.is_hidden_spline_interior_vertex(it.id)) {
            let color = free_or_fixed(&self.0, point.id, palette);
            batch.items.push(spatial_point_item(sketch, point, color));
        }
    }

    pub(super) fn strokes(&self, deflection: f64) -> Vec<(SketchEntityId, Stroke)> {
        let mut strokes = self.straight_and_round(deflection);
        strokes.extend(self.freeform());
        strokes.extend(self.surface_curves());
        strokes.extend(self.included_and_silhouettes());
        strokes
    }

    fn straight_and_round(&self, deflection: f64) -> Vec<(SketchEntityId, Stroke)> {
        let sketch = &self.0;
        let lines = sketch.lines().iter().map(|line| {
            let ends = sketch.line_endpoints(line).map(|(a, b)| vec![a, b]);
            (line.id, ends.ok_or_else(missing_points))
        });
        let arcs = sketch
            .arcs()
            .iter()
            .map(|arc| sample_spatial_arc(sketch, arc, deflection));
        let circles = sketch.circles().iter().map(|circle| {
            let segments = circle_segments(circle.radius, deflection);
            (circle.id, Ok(circle.sample_points(segments)))
        });
        lines.chain(arcs).chain(circles).collect()
    }

    fn freeform(&self) -> Vec<(SketchEntityId, Stroke)> {
        let sketch = &self.0;
        let splines = sketch.splines().iter().map(|spline| {
            let points = sketch.sample_spline_points(spline, FREEFORM_SEGMENTS);
            (spline.id, points.ok_or_else(missing_points))
        });
        let helices = sketch.helices().iter();
        let helices = helices.map(|helix| (helix.id, helix.sample_points(TURN_SEGMENTS)));
        let equations = sketch.equation_curves().iter();
        let equations = equations.map(|curve| (curve.id, curve.sample_points(FREEFORM_SEGMENTS)));
        splines.chain(helices).chain(equations).collect()
    }

    fn surface_curves(&self) -> Vec<(SketchEntityId, Stroke)> {
        let sketch = &self.0;
        let intersections = sketch
            .intersection_curves()
            .iter()
            .map(|c| (c.id, sketch.intersection_path(c).ok_or_else(missing_points)));
        let on_faces = sketch.curves_on_face().iter().map(|c| {
            (
                c.id,
                sketch.curve_on_face_samples(c).ok_or_else(missing_points),
            )
        });
        let projected = sketch
            .projected_curves()
            .iter()
            .map(|c| (c.id, Ok(c.projected_points.clone())));
        intersections.chain(on_faces).chain(projected).collect()
    }

    fn included_and_silhouettes(&self) -> Vec<(SketchEntityId, Stroke)> {
        let sketch = &self.0;
        let included = sketch.included_curves().iter().map(|c| {
            (
                c.id,
                sketch.included_curve_samples(c).ok_or_else(missing_points),
            )
        });
        let silhouettes = sketch
            .silhouette_curves()
            .iter()
            .flat_map(|c| c.paths().map(|path| (c.id, Ok(path))));
        included.chain(silhouettes).collect()
    }
}

fn append_spatial_stroke(
    sketch: u64,
    entity: SketchEntityId,
    stroke: Stroke,
    look: SpatialCurveLook,
    batch: &mut SketchRenderBatch,
) {
    match stroke {
        Ok(points) => batch.items.push(SketchRenderItem {
            entity_key: Some((sketch, entity.0)),
            is_text: false,
            primitive: path(points, look),
        }),
        Err(cause) => batch.declines.push(SketchRenderDecline {
            sketch,
            entity: entity.0,
            cause,
        }),
    }
}

fn helix_axis_item(
    sketch: u64,
    helix: &crate::spatial_sketch::SpatialSketchHelix,
    palette: &SketchOverlayPalette,
) -> SketchRenderItem {
    SketchRenderItem {
        entity_key: Some((sketch, helix.id.0)),
        is_text: false,
        primitive: SketchRenderPrimitive::Paths3D {
            paths: vec![vec![helix.axis_start, helix.axis_end]],
            color: palette.construction.clone(),
            line_style: SketchLineStyle::Dot,
            width: 1.0,
            transient: false,
        },
    }
}

fn spatial_point_item(
    sketch: u64,
    point: &crate::spatial_sketch::SpatialSketchPoint,
    color: &oblikovati_api::types::Rgba,
) -> SketchRenderItem {
    SketchRenderItem {
        entity_key: Some((sketch, point.id.0)),
        is_text: false,
        primitive: SketchRenderPrimitive::Point3D {
            position: point.position,
            style: SketchPointStyle::Dot,
            color: color.clone(),
            transient: false,
        },
    }
}

fn sample_spatial_arc(
    sketch: &SpatialSketch,
    arc: &crate::spatial_sketch::SpatialSketchArc,
    deflection: f64,
) -> (SketchEntityId, Stroke) {
    let fraction = arc.sweep_radians.abs() / std::f64::consts::TAU;
    let segments = (circle_segments(arc.radius, deflection) as f64 * fraction).ceil() as usize;
    let points = sketch
        .arc_points(arc)
        .map(|(center, start, _)| arc.sample_points(center, start, segments));
    (arc.id, points.ok_or_else(missing_points))
}

fn path(points: Vec<[f64; 3]>, look: SpatialCurveLook) -> SketchRenderPrimitive {
    SketchRenderPrimitive::Paths3D {
        paths: vec![points],
        color: look.color,
        line_style: look.line_style,
        width: look.width,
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
