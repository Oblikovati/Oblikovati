// SPDX-License-Identifier: GPL-2.0-only
//! What Measure holds and how its selections read as result rows.
use crate::HeadSketchEdit;
use oblikovati_martensite::planar_curve::sketch::{
    SketchConicMeasure, SketchCurveMeasure, SketchDistanceRange, measure_sketch_curve,
    sketch_curve_distance_range, sketch_point_curve_distance_range,
};
use oblikovati_model::{
    quantity::{Dimension, Quantity},
    sketch::{Sketch2D, SketchEntityId, SketchPlane},
    units::UnitsOfMeasure,
};

/// One measured operand; a line's midpoint is a point of its own.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum MeasurePick {
    Curve(SketchEntityId),
    BlockCurve {
        instance: SketchEntityId,
        member: SketchEntityId,
    },
    Point([f64; 2]),
    /// A curve's own middle, which reads as a point and is named for what it is.
    Middle([f64; 2]),
}

/// The running Measure command on one sketch.
pub(crate) struct SketchMeasureState {
    pub edit: HeadSketchEdit,
    pub generation: u64,
    pub picks: Vec<MeasurePick>,
    pub rows: Vec<String>,
}
impl SketchMeasureState {
    /// A third selection starts over, so the panel always compares at most two operands.
    pub(crate) fn add_pick(&mut self, pick: MeasurePick) {
        if self.picks.contains(&pick) {
            return;
        }
        if self.picks.len() == 2 {
            self.picks.clear();
        }
        self.picks.push(pick);
    }
}
/// Everything that reads from the sketch and its document when rows are computed.
pub(crate) struct MeasureContext<'a> {
    pub sketch: &'a Sketch2D,
    pub plane: SketchPlane,
    pub units: &'a UnitsOfMeasure,
}
/// Seed Measure from up to two selected sketch entities.
#[cfg(any(target_os = "linux", target_os = "windows", target_arch = "wasm32"))]
pub(crate) fn picks_from_selection(
    sketch: &Sketch2D,
    selected: &[oblikovati_session::selection::SketchPick],
) -> Vec<MeasurePick> {
    let mut picks = Vec::new();
    for pick in selected.iter().take(2) {
        if let oblikovati_session::selection::SketchPickTarget::Entity(id) = pick.target() {
            let item = match sketch.point(id) {
                Ok(point) => MeasurePick::Point(point.position),
                Err(_) => MeasurePick::Curve(id),
            };
            if !picks.contains(&item) {
                picks.push(item);
            }
        }
    }
    picks
}
/// Rows for the current selections; example: a curve's length, then the pair's distances.
pub(crate) fn measure_rows(
    context: &MeasureContext<'_>,
    picks: &[MeasurePick],
) -> Result<Vec<String>, String> {
    let mut rows = Vec::new();
    for (index, pick) in picks.iter().enumerate() {
        pick_rows(context, index + 1, *pick, &mut rows)?;
    }
    if let [first, second] = picks {
        pair_rows(context, [*first, *second], &mut rows)?;
    }
    Ok(rows)
}
fn pick_rows(
    context: &MeasureContext<'_>,
    number: usize,
    pick: MeasurePick,
    rows: &mut Vec<String>,
) -> Result<(), String> {
    match pick {
        MeasurePick::Point(point) => {
            rows.push(format!("Selection {number}: Point"));
            rows.push(format!("Position {}", model_position(context, point)?));
        }
        MeasurePick::Middle(point) => {
            rows.push(format!("Selection {number}: Middle Point"));
            rows.push(format!("Position {}", model_position(context, point)?));
        }
        MeasurePick::Curve(curve) => {
            let measure =
                measure_sketch_curve(context.sketch, curve).map_err(|cause| cause.to_string())?;
            rows.push(format!(
                "Selection {number}: {}",
                selection_name(measure.conic)
            ));
            curve_rows(context, measure, rows)?;
        }
        MeasurePick::BlockCurve { instance, member } => {
            return Err(format!(
                "block measure {instance:?}/{member:?}: expected resolved placed geometry"
            ));
        }
    }
    Ok(())
}
fn selection_name(conic: Option<SketchConicMeasure>) -> &'static str {
    use oblikovati_api::types::{ELLIPSE_FULL_CURVE2D, ELLIPTICAL_ARC_CURVE2D};
    match conic.map(|conic| conic.curve_type) {
        Some(ELLIPSE_FULL_CURVE2D) => "Ellipse",
        Some(ELLIPTICAL_ARC_CURVE2D) => "Elliptical Arc",
        _ => "Curve",
    }
}
fn curve_rows(
    context: &MeasureContext<'_>,
    measure: SketchCurveMeasure,
    rows: &mut Vec<String>,
) -> Result<(), String> {
    if let Some(conic) = measure.conic {
        conic_size_rows(context, conic, rows)?;
    }
    rows.push(format!("Length {}", length(context, measure.length)?));
    if let Some(conic) = measure.conic {
        conic_tail_rows(context, conic, rows)?;
    }
    Ok(())
}
type ConicSizeLabel = (&'static str, usize, f64);
const CIRCULAR_SIZES: [ConicSizeLabel; 2] = [("Radius", 0, 1.), ("Diameter", 0, 2.)];
const ELLIPTICAL_SIZES: [ConicSizeLabel; 4] = [
    ("Major radius", 0, 1.),
    ("Minor radius", 1, 1.),
    ("Major diameter", 0, 2.),
    ("Minor diameter", 1, 2.),
];
fn conic_size_labels(
    kind: oblikovati_api::types::Curve2dType,
) -> Result<&'static [ConicSizeLabel], String> {
    use oblikovati_api::types::{
        CIRCLE_CURVE2D, CIRCULAR_ARC_CURVE2D, ELLIPSE_FULL_CURVE2D, ELLIPTICAL_ARC_CURVE2D,
    };
    match kind {
        CIRCLE_CURVE2D | CIRCULAR_ARC_CURVE2D => Ok(&CIRCULAR_SIZES),
        ELLIPSE_FULL_CURVE2D | ELLIPTICAL_ARC_CURVE2D => Ok(&ELLIPTICAL_SIZES),
        _ => Err(format!(
            "measured conic {kind:?}: expected a canonical circle or ellipse curve kind"
        )),
    }
}
fn conic_size_rows(
    context: &MeasureContext<'_>,
    conic: SketchConicMeasure,
    rows: &mut Vec<String>,
) -> Result<(), String> {
    for (label, axis, scale) in conic_size_labels(conic.curve_type)? {
        rows.push(format!(
            "{label} {}",
            length(context, conic.radii[*axis] * scale)?
        ));
    }
    Ok(())
}
fn conic_tail_rows(
    context: &MeasureContext<'_>,
    conic: SketchConicMeasure,
    rows: &mut Vec<String>,
) -> Result<(), String> {
    use oblikovati_api::types::{CIRCLE_CURVE2D, CIRCULAR_ARC_CURVE2D};
    let angle = match conic.curve_type {
        CIRCLE_CURVE2D => Some("Angle"),
        CIRCULAR_ARC_CURVE2D => Some("Sweep"),
        _ => None,
    };
    if let Some(label) = angle {
        rows.push(format!("{label} {:.2} deg", conic.sweep.abs().to_degrees()));
    }
    rows.push(format!("Center {}", model_position(context, conic.center)?));
    Ok(())
}
fn pair_rows(
    context: &MeasureContext<'_>,
    picks: [MeasurePick; 2],
    rows: &mut Vec<String>,
) -> Result<(), String> {
    if let Some(angle) = line_pair_angle(context.sketch, picks)? {
        rows.push(format!("Angle {:.2} deg", angle.to_degrees()));
    }
    if let Some(distance) = conic_pair_center_distance(context.sketch, picks)? {
        rows.push(format!("Center distance {}", length(context, distance)?));
    }
    let range = pair_range(context.sketch, picks)?;
    rows.push(format!(
        "Minimum distance {}",
        length(context, range.minimum.distance)?
    ));
    rows.push(format!(
        "Maximum distance {}",
        length(context, range.maximum.distance)?
    ));
    rows.push(format!(
        "Minimum delta {}",
        model_delta(context, range.minimum.points)?
    ));
    Ok(())
}
fn conic_pair_center_distance(
    sketch: &Sketch2D,
    picks: [MeasurePick; 2],
) -> Result<Option<f64>, String> {
    let [MeasurePick::Curve(first), MeasurePick::Curve(second)] = picks else {
        return Ok(None);
    };
    let a = measure_sketch_curve(sketch, first).map_err(|cause| cause.to_string())?;
    let b = measure_sketch_curve(sketch, second).map_err(|cause| cause.to_string())?;
    let (Some(ca), Some(cb)) = (a.conic, b.conic) else {
        return Ok(None);
    };
    Ok(Some(
        (ca.center[0] - cb.center[0]).hypot(ca.center[1] - cb.center[1]),
    ))
}
fn pair_range(sketch: &Sketch2D, picks: [MeasurePick; 2]) -> Result<SketchDistanceRange, String> {
    let range = match picks {
        [MeasurePick::Curve(first), MeasurePick::Curve(second)] => {
            sketch_curve_distance_range(sketch, [first, second])
        }
        [
            MeasurePick::Point(point) | MeasurePick::Middle(point),
            MeasurePick::Curve(curve),
        ]
        | [
            MeasurePick::Curve(curve),
            MeasurePick::Point(point) | MeasurePick::Middle(point),
        ] => {
            if let Some(line_range) = point_to_line_range(sketch, point, curve) {
                return Ok(line_range);
            }
            sketch_point_curve_distance_range(sketch, point, curve)
        }
        [
            MeasurePick::Point(first) | MeasurePick::Middle(first),
            MeasurePick::Point(second) | MeasurePick::Middle(second),
        ] => {
            let distance = (first[0] - second[0]).hypot(first[1] - second[1]);
            let witness = oblikovati_martensite::planar_curve::sketch::SketchDistanceWitness {
                distance,
                points: [first, second],
            };
            return Ok(SketchDistanceRange {
                minimum: witness,
                maximum: witness,
            });
        }
        _ => {
            return Err(format!(
                "measure operands {picks:?}: expected resolved placed geometry"
            ));
        }
    };
    range.map_err(|cause| cause.to_string())
}
fn point_to_line_range(
    sketch: &Sketch2D,
    point: [f64; 2],
    curve: SketchEntityId,
) -> Option<SketchDistanceRange> {
    let line = sketch.line(curve).ok()?;
    let a = sketch.point(line.endpoints[0]).ok()?.position;
    let b = sketch.point(line.endpoints[1]).ok()?.position;
    let dx = b[0] - a[0];
    let dy = b[1] - a[1];
    let len_sq = dx * dx + dy * dy;
    if len_sq <= f64::EPSILON {
        return None;
    }
    let t = ((point[0] - a[0]) * dx + (point[1] - a[1]) * dy) / len_sq;
    let foot = [a[0] + t * dx, a[1] + t * dy];
    let min_dist = (point[0] - foot[0]).hypot(point[1] - foot[1]);
    let da = (point[0] - a[0]).hypot(point[1] - a[1]);
    let db = (point[0] - b[0]).hypot(point[1] - b[1]);
    let (max_dist, far) = if da >= db { (da, a) } else { (db, b) };
    Some(SketchDistanceRange {
        minimum: oblikovati_martensite::planar_curve::sketch::SketchDistanceWitness {
            distance: min_dist,
            points: [point, foot],
        },
        maximum: oblikovati_martensite::planar_curve::sketch::SketchDistanceWitness {
            distance: max_dist,
            points: [point, far],
        },
    })
}
/// Interior angle when two lines share a corner endpoint; otherwise the acute angle between them.
fn line_pair_angle(sketch: &Sketch2D, picks: [MeasurePick; 2]) -> Result<Option<f64>, String> {
    let [MeasurePick::Curve(first), MeasurePick::Curve(second)] = picks else {
        return Ok(None);
    };
    if let Some(row) = sketch.constraints().iter().find(|row| {
        matches!(
            row.relation,
            oblikovati_model::sketch::PlanarConstraint::Angle { lines, .. }
                if lines == [first, second] || lines == [second, first]
        )
    }) && let Ok(measured) = sketch.measure_dimension(row.id)
    {
        return Ok(Some(measured.value));
    }
    if let Some([a, b]) = shared_vertex_rays(sketch, first, second) {
        let cross = a[0] * b[1] - a[1] * b[0];
        let dot = a[0] * b[0] + a[1] * b[1];
        if cross.abs() <= 1e-9 * dot.abs().max(1.0) {
            return Ok(Some(0.0));
        }
        return Ok(Some(cross.abs().atan2(dot)));
    }
    let directions = [first, second].map(|curve| line_direction(sketch, curve));
    let [Some(a), Some(b)] = directions else {
        return Ok(None);
    };
    let cross = a[0] * b[1] - a[1] * b[0];
    let dot = a[0] * b[0] + a[1] * b[1];
    Ok(Some(cross.abs().atan2(dot.abs())))
}
fn shared_vertex_rays(
    sketch: &Sketch2D,
    first: SketchEntityId,
    second: SketchEntityId,
) -> Option<[[f64; 2]; 2]> {
    let a = sketch.line(first).ok()?.endpoints;
    let b = sketch.line(second).ok()?.endpoints;
    for (i, pa) in a.into_iter().enumerate() {
        for (j, pb) in b.into_iter().enumerate() {
            if sketch.points_coincident(pa, pb).ok().unwrap_or(false) {
                let va = sketch.point(pa).ok()?.position;
                let fa = sketch.point(a[1 - i]).ok()?.position;
                let fb = sketch.point(b[1 - j]).ok()?.position;
                return Some([
                    [fa[0] - va[0], fa[1] - va[1]],
                    [fb[0] - va[0], fb[1] - va[1]],
                ]);
            }
        }
    }
    None
}
fn line_direction(sketch: &Sketch2D, curve: SketchEntityId) -> Option<[f64; 2]> {
    let measure = measure_sketch_curve(sketch, curve).ok()?;
    if measure.conic.is_some() {
        return None;
    }
    let [start, end] = measure.endpoints?;
    Some([end[0] - start[0], end[1] - start[1]])
}
fn length(context: &MeasureContext<'_>, value: f64) -> Result<String, String> {
    context
        .units
        .format_display(Quantity::new(value, Dimension::Length))
        .map_err(|cause| cause.to_string())
}
fn model_position(context: &MeasureContext<'_>, point: [f64; 2]) -> Result<String, String> {
    let model = context
        .plane
        .to_model(point)
        .map_err(|cause| cause.to_string())?;
    axis_triple(context, model)
}
fn model_delta(context: &MeasureContext<'_>, points: [[f64; 2]; 2]) -> Result<String, String> {
    let ends = points.map(|point| context.plane.to_model(point));
    let [first, second] = ends;
    let (first, second) = (
        first.map_err(|cause| cause.to_string())?,
        second.map_err(|cause| cause.to_string())?,
    );
    axis_triple(
        context,
        std::array::from_fn(|axis| (first[axis] - second[axis]).abs()),
    )
}
fn axis_triple(context: &MeasureContext<'_>, values: [f64; 3]) -> Result<String, String> {
    let [x, y, z] = values.map(|value| length(context, value));
    let (x, y, z) = (x?, y?, z?);
    let bare = |text: &str| {
        let number = text.split_whitespace().next().unwrap_or(text);
        // A value that rounds to zero reads as zero, never as "-0.000".
        number
            .strip_prefix('-')
            .filter(|rest| rest.chars().all(|c| c == '0' || c == '.'))
            .unwrap_or(number)
            .to_owned()
    };
    let unit = x.split_whitespace().nth(1).unwrap_or("");
    Ok(format!(
        "X {} Y {} Z {} {unit}",
        bare(&x),
        bare(&y),
        bare(&z)
    ))
}

#[cfg(test)]
#[path = "../../tests/sketch/measure_rows.rs"]
mod tests;
