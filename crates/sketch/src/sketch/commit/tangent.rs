// SPDX-License-Identifier: GPL-2.0-only
//! Curves that are tangent to geometry of the sketch: an arc that continues a curve, and the
//! circle that touches three lines.
use super::{append_primitive, definition, relation_id};
use crate::{
    sketch::{Sketch2D, SketchEntityId, SketchError, SketchPointInput, SketchPrimitiveCreation},
    tolerances::{DIRECTION_TOL, GEOMETRIC_COINCIDENCE_TOL},
};
use oblikovati_foundation::RecipeIdAllocator;

/// An arc that starts at the end of a line or an arc, in the direction of that curve.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct SketchTangentArc {
    /// The end point of the curve that the arc continues.
    pub start: SketchEntityId,
    pub end: SketchPointInput,
    pub construction: bool,
}

/// A circle that touches three lines, near the positions that the user selected.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct SketchTangentCircle {
    pub lines: [SketchEntityId; 3],
    pub near: [[f64; 2]; 3],
    pub construction: bool,
}

impl SketchTangentArc {
    /// Add the arc and its tangent relation to the curve that it continues.
    pub(crate) fn commit(
        &self,
        sketch: &mut Sketch2D,
        ids: &mut RecipeIdAllocator,
    ) -> Result<SketchEntityId, SketchError> {
        let mut candidate = sketch.clone();
        let (source, start_id) = curve_that_ends_at(&candidate, self.start)?;
        let start = candidate.point(start_id)?.position;
        let end = resolve_point_input(&candidate, self.end)?;
        let along = leaving_direction(&candidate, source, start_id)?;
        let (center, counter_clockwise) = tangent_circle(start, along, end)?;
        let arc =
            self.append_tangent_arc(&mut candidate, start_id, center, counter_clockwise, ids)?;
        attach_tangent_relation(&mut candidate, source, arc, ids)?;
        *sketch = candidate;
        Ok(arc)
    }

    fn append_tangent_arc(
        &self,
        candidate: &mut Sketch2D,
        start_id: SketchEntityId,
        center: [f64; 2],
        counter_clockwise: bool,
        ids: &mut RecipeIdAllocator,
    ) -> Result<SketchEntityId, SketchError> {
        let arc = SketchPrimitiveCreation::Arc {
            center: SketchPointInput::New(center),
            endpoints: [SketchPointInput::Owned(start_id), self.end],
            counter_clockwise,
            construction: self.construction,
        };
        append_primitive(candidate, &arc, ids)
    }
}

/// True when `point` is (or coincides with) an endpoint of a line or arc in `sketch`.
pub(crate) fn has_tangent_arc_start(sketch: &Sketch2D, point: SketchEntityId) -> bool {
    curve_that_ends_at(sketch, point).is_ok()
}

/// True when `start` and `end` define a non-degenerate tangent arc continuing a curve in `sketch`.
pub(crate) fn can_commit_tangent_arc(
    sketch: &Sketch2D,
    start: SketchEntityId,
    end: SketchPointInput,
) -> bool {
    let Ok((source, start_id)) = curve_that_ends_at(sketch, start) else {
        return false;
    };
    let Ok(start_pos) = sketch.point(start_id).map(|p| p.position) else {
        return false;
    };
    let Ok(end_pos) = resolve_point_input(sketch, end) else {
        return false;
    };
    let Ok(along) = leaving_direction(sketch, source, start_id) else {
        return false;
    };
    tangent_circle(start_pos, along, end_pos).is_ok()
}

fn resolve_point_input(
    sketch: &Sketch2D,
    input: SketchPointInput,
) -> Result<[f64; 2], SketchError> {
    match input {
        SketchPointInput::New(position) => Ok(position),
        SketchPointInput::Owned(id) => Ok(sketch.point(id)?.position),
    }
}

fn attach_tangent_relation(
    candidate: &mut Sketch2D,
    source: SketchEntityId,
    arc: SketchEntityId,
    ids: &mut RecipeIdAllocator,
) -> Result<(), SketchError> {
    let relation = relation_id(ids)?;
    if candidate.line(source).is_ok() {
        candidate.add_line_tangent(relation, source, arc)
    } else {
        candidate.add_circular_tangent(relation, [source, arc])
    }
}

fn curve_that_ends_at(
    sketch: &Sketch2D,
    point: SketchEntityId,
) -> Result<(SketchEntityId, SketchEntityId), SketchError> {
    direct_curve_endpoint(sketch, point)
        .or_else(|| coincident_curve_endpoint(sketch, point))
        .ok_or_else(|| {
            SketchError::Definition(format!(
                "tangent arc from point {point:?}: expected the end of a line or an arc"
            ))
        })
}

fn direct_curve_endpoint(
    sketch: &Sketch2D,
    point: SketchEntityId,
) -> Option<(SketchEntityId, SketchEntityId)> {
    let line = sketch
        .lines()
        .iter()
        .find(|line| line.endpoints.contains(&point))
        .map(|line| (line.id, point));
    line.or_else(|| {
        sketch
            .arcs()
            .iter()
            .find(|arc| arc.start == point || arc.end == point)
            .map(|arc| (arc.id, point))
    })
}

fn coincident_curve_endpoint(
    sketch: &Sketch2D,
    point: SketchEntityId,
) -> Option<(SketchEntityId, SketchEntityId)> {
    let picked = sketch.point(point).ok()?.position;
    sketch
        .lines()
        .iter()
        .find_map(|line| close_endpoint(sketch, line.id, line.endpoints, picked))
        .or_else(|| {
            sketch
                .arcs()
                .iter()
                .find_map(|arc| close_endpoint(sketch, arc.id, [arc.start, arc.end], picked))
        })
}

fn close_endpoint(
    sketch: &Sketch2D,
    curve: SketchEntityId,
    endpoints: [SketchEntityId; 2],
    picked: [f64; 2],
) -> Option<(SketchEntityId, SketchEntityId)> {
    endpoints
        .into_iter()
        .find(|&ep| {
            sketch.point(ep).ok().is_some_and(|p| {
                (p.position[0] - picked[0]).hypot(p.position[1] - picked[1])
                    <= GEOMETRIC_COINCIDENCE_TOL
            })
        })
        .map(|ep| (curve, ep))
}

/// The direction in which `curve` leaves the sketch point `end`.
fn leaving_direction(
    sketch: &Sketch2D,
    curve: SketchEntityId,
    end: SketchEntityId,
) -> Result<[f64; 2], SketchError> {
    let at = sketch.point(end)?.position;
    if let Ok(line) = sketch.line(curve) {
        let [first, last] = line.endpoints;
        let other = sketch
            .point(if first == end { last } else { first })?
            .position;
        return Ok([at[0] - other[0], at[1] - other[1]]);
    }
    arc_leaving_direction(sketch, curve, end, at)
}

fn arc_leaving_direction(
    sketch: &Sketch2D,
    curve: SketchEntityId,
    end: SketchEntityId,
    at: [f64; 2],
) -> Result<[f64; 2], SketchError> {
    let arc = sketch.arc(curve)?;
    let center = sketch.point(arc.center)?.position;
    let radial = [at[0] - center[0], at[1] - center[1]];
    let ccw = (arc.end == end) == arc.counter_clockwise;
    Ok(if ccw {
        [-radial[1], radial[0]]
    } else {
        [radial[1], -radial[0]]
    })
}

/// The center, and the counter-clockwise direction, of the arc that leaves `start` along `along`.
pub(crate) fn tangent_circle(
    start: [f64; 2],
    along: [f64; 2],
    end: [f64; 2],
) -> Result<([f64; 2], bool), SketchError> {
    let length = along[0].hypot(along[1]);
    let chord = [end[0] - start[0], end[1] - start[1]];
    let height = (along[0] * chord[1] - along[1] * chord[0]) / length;
    if length <= DIRECTION_TOL || height.abs() <= DIRECTION_TOL {
        return Err(SketchError::Definition(format!(
            "tangent arc from {start:?} to {end:?}: expected an end that is not in line with the curve"
        )));
    }
    let radius = (chord[0] * chord[0] + chord[1] * chord[1]) / (2.0 * height);
    let normal = [-along[1] / length, along[0] / length];
    let center = [start[0] + normal[0] * radius, start[1] + normal[1] * radius];
    Ok((center, radius > 0.0))
}

/// A line as `normal . point = offset`, with a unit normal.
#[derive(Clone, Copy)]
struct LineFrame {
    normal: [f64; 2],
    offset: f64,
}

#[derive(Clone, Copy)]
struct TouchingCircle {
    center: [f64; 2],
    radius: f64,
    contacts: [[f64; 2]; 3],
}

impl SketchTangentCircle {
    /// Add the circle and its three tangent relations.
    pub(crate) fn commit(
        &self,
        sketch: &mut Sketch2D,
        ids: &mut RecipeIdAllocator,
    ) -> Result<SketchEntityId, SketchError> {
        let mut candidate = sketch.clone();
        let circle = self.solve(&candidate)?;
        let input = SketchPrimitiveCreation::Circle {
            center: SketchPointInput::New(circle.center),
            radius: circle.radius,
            construction: self.construction,
        };
        let id = append_primitive(&mut candidate, &input, ids)?;
        for line in self.lines {
            candidate.add_line_tangent(relation_id(ids)?, line, id)?;
        }
        *sketch = candidate;
        Ok(id)
    }

    /// Three lines have up to four tangent circles; the picks select one of them.
    fn solve(&self, sketch: &Sketch2D) -> Result<TouchingCircle, SketchError> {
        let frames = [
            line_frame(sketch, self.lines[0])?,
            line_frame(sketch, self.lines[1])?,
            line_frame(sketch, self.lines[2])?,
        ];
        let sides = [[1.0, 1.0], [1.0, -1.0], [-1.0, 1.0], [-1.0, -1.0]];
        sides
            .into_iter()
            .filter_map(|[b, c]| touching_circle(frames, [1.0, b, c]))
            .min_by(|a, b| self.pick_distance(a).total_cmp(&self.pick_distance(b)))
            .ok_or_else(|| {
                definition(format!(
                    "tangent circle of lines {:?}: expected three lines that are not all parallel and do not meet at one point",
                    self.lines
                ))
            })
    }

    fn pick_distance(&self, circle: &TouchingCircle) -> f64 {
        circle
            .contacts
            .iter()
            .zip(&self.near)
            .map(|(a, b)| (a[0] - b[0]).hypot(a[1] - b[1]))
            .sum()
    }
}

fn line_frame(sketch: &Sketch2D, id: SketchEntityId) -> Result<LineFrame, SketchError> {
    let ends = sketch.line(id)?.endpoints;
    let [a, b] = [
        sketch.point(ends[0])?.position,
        sketch.point(ends[1])?.position,
    ];
    let length = (b[0] - a[0]).hypot(b[1] - a[1]);
    if length <= DIRECTION_TOL {
        return Err(definition(format!(
            "tangent circle line {id:?}, length {length}: expected a longer line"
        )));
    }
    let normal = [(a[1] - b[1]) / length, (b[0] - a[0]) / length];
    Ok(LineFrame {
        normal,
        offset: normal[0] * a[0] + normal[1] * a[1],
    })
}

/// Solve `normal_i . center - side_i * radius = offset_i` for the center and the radius.
fn touching_circle(lines: [LineFrame; 3], sides: [f64; 3]) -> Option<TouchingCircle> {
    let rows = [0, 1, 2].map(|i| [lines[i].normal[0], lines[i].normal[1], -sides[i]]);
    let offsets = lines.map(|line| line.offset);
    let det = determinant(rows);
    (det.abs() > DIRECTION_TOL).then_some(())?;
    let center = [
        cramer_solve(rows, offsets, det, 0),
        cramer_solve(rows, offsets, det, 1),
    ];
    let signed = cramer_solve(rows, offsets, det, 2);
    (signed.abs() > DIRECTION_TOL).then_some(())?;
    let contacts = touching_contacts(lines, sides, center, signed);
    Some(TouchingCircle {
        center,
        radius: signed.abs(),
        contacts,
    })
}

fn cramer_solve(rows: [[f64; 3]; 3], offsets: [f64; 3], det: f64, column: usize) -> f64 {
    let mut replaced = rows;
    for (row, offset) in replaced.iter_mut().zip(offsets) {
        row[column] = offset;
    }
    determinant(replaced) / det
}

fn touching_contacts(
    lines: [LineFrame; 3],
    sides: [f64; 3],
    center: [f64; 2],
    signed: f64,
) -> [[f64; 2]; 3] {
    [0, 1, 2].map(|i| {
        let reach = sides[i] * signed;
        [
            center[0] - lines[i].normal[0] * reach,
            center[1] - lines[i].normal[1] * reach,
        ]
    })
}

fn determinant([a, b, c]: [[f64; 3]; 3]) -> f64 {
    a[0] * (b[1] * c[2] - b[2] * c[1]) - a[1] * (b[0] * c[2] - b[2] * c[0])
        + a[2] * (b[0] * c[1] - b[1] * c[0])
}
