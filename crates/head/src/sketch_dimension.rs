// SPDX-License-Identifier: GPL-2.0-only
use crate::sketch_operands as operands;
use crate::{
    HeadSketchEdit,
    sketch_operands::OperandCategory::{Circular, Elliptical, Line, Point},
};
use oblikovati_api::{
    types::{
        DIM_CONSTRAINT_ANGLE, DIM_CONSTRAINT_DIAMETER, DIM_CONSTRAINT_DISTANCE,
        DIM_CONSTRAINT_ELLIPSE_MINOR_RADIUS, DIM_CONSTRAINT_ELLIPSE_RADIUS, DIM_CONSTRAINT_OFFSET,
        DIM_CONSTRAINT_RADIUS, DimensionConstraintKind,
    },
    wire::AddDimensionArgs,
};
use oblikovati_model::sketch::{PlanarConstraint, Sketch2D, SketchEntityId};
use oblikovati_model::{
    sketch::{
        DistanceMeasure, MeasuredDimensionOperands, SeededDimensionOperands,
        SketchDimensionalConstraintCreation,
    },
    units::UnitsOfMeasure,
};
use oblikovati_session::selection::SketchPick;

pub(crate) struct SketchDimensionState {
    pub edit: HeadSketchEdit,
    pub generation: u64,
    pub serial: u64,
    pub placed: Option<[f64; 2]>,
    pub cursor: Option<[f64; 2]>,
    pub orientation_override: Option<DistanceMeasure>,
    pub hovered_midpoint: Option<[f64; 2]>,
    pub picked_midpoint: Option<[f64; 2]>,
    pub proposal: Option<AddDimensionArgs>,
    pub committed: Option<oblikovati_gui::GuiDimensionEdit>,
    pub refusal: Option<String>,
    pub choice_required: bool,
    pub duplicate_warning: bool,
    pub escape_once_after_accept: bool,
}
impl SketchDimensionState {
    /// Clear a completed draft for the next dimension; example: `state.reset_draft(serial, generation)`.
    pub(crate) fn reset_draft(&mut self, serial: u64, generation: u64) {
        self.serial = serial;
        self.generation = generation;
        self.placed = None;
        self.cursor = None;
        self.orientation_override = None;
        self.hovered_midpoint = None;
        self.picked_midpoint = None;
        self.proposal = None;
        self.committed = None;
        self.refusal = None;
        self.choice_required = false;
        self.duplicate_warning = false;
        self.escape_once_after_accept = false;
    }
    pub(crate) fn wants(
        &self,
        geometry: &Sketch2D,
        picks: &[SketchPick],
        entity: SketchEntityId,
    ) -> Result<bool, String> {
        let selected = operands::resolve(geometry, picks)?;
        if selected.iter().any(|operand| operand.id == entity) {
            return Ok(false);
        }
        let kind = geometry
            .entity_kind(entity)
            .map_err(|cause| cause.to_string())?;
        let Some(category) = operands::category(&kind) else {
            return Ok(false);
        };
        if matches!(category, Circular | Elliptical) && !selected.is_empty() {
            return Ok(false);
        }
        if !dimension_pick_set_ready(&selected) {
            return Ok(true);
        }
        // Go #2022: a first line stays open until placement, so a second line (angle/gap) or a
        // standalone point (point-to-line offset) can still be picked.
        if selected.len() == 1 && selected[0].category == Line {
            if category == Line {
                return Ok(true);
            }
            if category == Point {
                let endpoints = geometry
                    .line(selected[0].id)
                    .map_err(|cause| cause.to_string())?
                    .endpoints;
                return Ok(!endpoints.contains(&entity));
            }
        }
        Ok(false)
    }
    pub(crate) fn ready(&self, geometry: &Sketch2D, picks: &[SketchPick]) -> Result<bool, String> {
        Ok(dimension_pick_set_ready(&operands::resolve(
            geometry, picks,
        )?))
    }
    pub(crate) fn linear_orientation(
        &self,
        geometry: &Sketch2D,
        picks: &[SketchPick],
    ) -> Result<Option<String>, String> {
        let selected = operands::resolve(geometry, picks)?;
        if !dimension_pick_set_ready(&selected) {
            return Ok(None);
        }
        let at = self.cursor.unwrap_or([0., 0.]);
        let (kind, _, orientation) =
            dimension_selection_recipe(geometry, &selected, at, self.orientation_override)?;
        Ok((kind == DIM_CONSTRAINT_DISTANCE).then_some(orientation))
    }
    pub(crate) fn request_at(
        &self,
        geometry: &Sketch2D,
        picks: &[SketchPick],
        index: i64,
        units: &UnitsOfMeasure,
        position: [f64; 2],
    ) -> Result<AddDimensionArgs, String> {
        let selected = operands::resolve(geometry, picks)?;
        let (kind, entities, orientation) =
            dimension_selection_recipe(geometry, &selected, position, self.orientation_override)?;
        let input = dimension_measurement_input(kind.0.as_ref(), &entities, &orientation)?;
        let measured = geometry
            .measure_dimension_input(&input)
            .map_err(|cause| cause.to_string())?;
        let expression = units
            .measured_expression(measured)
            .map_err(|cause| cause.to_string())?;
        Ok(AddDimensionArgs {
            sketch_index: index,
            kind: kind.0.to_string(),
            entities: Some(entities),
            orientation,
            expression,
            text_point: Some(
                position
                    .map(|coordinate| coordinate * units.working_scale())
                    .to_vec(),
            ),
            ..Default::default()
        })
    }
}
fn dimension_pick_set_ready(selected: &[operands::SketchOperand]) -> bool {
    selected
        .iter()
        .any(|operand| matches!(operand.category, Line | Circular | Elliptical))
        || operands::ids(selected, Point).len() >= 2
}
fn dimension_selection_recipe(
    geometry: &Sketch2D,
    selected: &[operands::SketchOperand],
    at: [f64; 2],
    orientation_override: Option<DistanceMeasure>,
) -> Result<(DimensionConstraintKind, Vec<u64>, String), String> {
    if let [operand] = selected
        && matches!(operand.category, Circular | Elliptical)
    {
        let kind = curve_dimension_kind(geometry, *operand, at)?;
        return Ok((kind, vec![operand.id.0], String::new()));
    }
    let lines = operands::ids(selected, Line);
    if let [first, second, ..] = lines.as_slice() {
        if lines_parallel(geometry, *first, *second)? {
            let anchor = geometry
                .line(*first)
                .map_err(|cause| cause.to_string())?
                .endpoints[0];
            return Ok((
                DIM_CONSTRAINT_OFFSET,
                vec![anchor.0, second.0],
                String::new(),
            ));
        }
        return Ok((DIM_CONSTRAINT_ANGLE, vec![first.0, second.0], String::new()));
    }
    let points = operands::ids(selected, Point);
    if let ([point], [line]) = (points.as_slice(), lines.as_slice()) {
        let endpoints = geometry
            .line(*line)
            .map_err(|cause| cause.to_string())?
            .endpoints;
        if !endpoints.contains(point) {
            return Ok((DIM_CONSTRAINT_OFFSET, vec![point.0, line.0], String::new()));
        }
    }
    let points = dimension_point_pair(geometry, selected, &lines)?;
    let a = geometry
        .point(points[0])
        .map_err(|cause| cause.to_string())?
        .position;
    let b = geometry
        .point(points[1])
        .map_err(|cause| cause.to_string())?
        .position;
    let orientation = orientation_override
        .map(orientation_name)
        .unwrap_or_else(|| dimension_placement_orientation(a, b, at));
    Ok((
        DIM_CONSTRAINT_DISTANCE,
        points.map(|id| id.0).to_vec(),
        orientation.into(),
    ))
}
fn lines_parallel(
    geometry: &Sketch2D,
    first: SketchEntityId,
    second: SketchEntityId,
) -> Result<bool, String> {
    let dir = |id: SketchEntityId| -> Result<[f64; 2], String> {
        let [a, b] = geometry.line(id).map_err(|c| c.to_string())?.endpoints;
        let pa = geometry.point(a).map_err(|c| c.to_string())?.position;
        let pb = geometry.point(b).map_err(|c| c.to_string())?.position;
        Ok([pb[0] - pa[0], pb[1] - pa[1]])
    };
    let (u, v) = (dir(first)?, dir(second)?);
    let (lu, lv) = (u[0].hypot(u[1]), v[0].hypot(v[1]));
    if lu <= 1e-9 || lv <= 1e-9 {
        return Ok(false);
    }
    let cross = (u[0] * v[1] - u[1] * v[0]).abs() / (lu * lv);
    Ok(cross < 1e-4)
}
fn curve_dimension_kind(
    geometry: &Sketch2D,
    operand: operands::SketchOperand,
    at: [f64; 2],
) -> Result<DimensionConstraintKind, String> {
    match operand.category {
        Circular => Ok(if geometry.circle(operand.id).is_ok() {
            DIM_CONSTRAINT_DIAMETER
        } else {
            DIM_CONSTRAINT_RADIUS
        }),
        Elliptical => ellipse_dimension_kind(geometry, operand.id, at),
        _ => Err(format!(
            "dimension curve {operand:?}: expected a circular or elliptical curve"
        )),
    }
}
fn ellipse_dimension_kind(
    geometry: &Sketch2D,
    id: SketchEntityId,
    at: [f64; 2],
) -> Result<DimensionConstraintKind, String> {
    let ellipse = geometry.ellipse(id).map_err(|cause| cause.to_string())?;
    let center = geometry
        .point(ellipse.center())
        .map_err(|cause| cause.to_string())?
        .position;
    let [u, v] = ellipse.major_axis();
    let [x, y] = [at[0] - center[0], at[1] - center[1]];
    // Extend Go #2025's perpendicular label-drag choice in the ellipse's own frame.
    // A tie keeps the major axis, matching the existing aligned-first tie policy.
    Ok(if (u * x + v * y).abs() <= (-v * x + u * y).abs() {
        DIM_CONSTRAINT_ELLIPSE_RADIUS
    } else {
        DIM_CONSTRAINT_ELLIPSE_MINOR_RADIUS
    })
}
fn dimension_point_pair(
    geometry: &Sketch2D,
    selected: &[operands::SketchOperand],
    lines: &[SketchEntityId],
) -> Result<[SketchEntityId; 2], String> {
    let points = operands::ids(selected, Point);
    if let [first, second, ..] = points.as_slice() {
        return Ok([*first, *second]);
    }
    if let Some(line) = lines.first() {
        return geometry
            .line(*line)
            .map(|line| line.endpoints)
            .map_err(|cause| cause.to_string());
    }
    Err(format!(
        "dimension operands {selected:?}: expected two points, one line, a circular curve or two lines"
    ))
}
fn dimension_placement_orientation(a: [f64; 2], b: [f64; 2], at: [f64; 2]) -> &'static str {
    let delta = [b[0] - a[0], b[1] - a[1]];
    let length = delta[0].hypot(delta[1]);
    if length == 0. {
        return "aligned";
    }
    let drag = [at[0] - a[0].midpoint(b[0]), at[1] - a[1].midpoint(b[1])];
    let mut best = (
        "aligned",
        (delta[0] / length * drag[0] + delta[1] / length * drag[1]).abs(),
    );
    // Go #2025: ties keep aligned; each candidate compares its direction against the label drag.
    for candidate in [("horizontal", drag[0].abs()), ("vertical", drag[1].abs())] {
        if candidate.1 < best.1 {
            best = candidate;
        }
    }
    best.0
}

pub(crate) fn dimension_measurement_input(
    kind: &str,
    entities: &[u64],
    orientation: &str,
) -> Result<SketchDimensionalConstraintCreation, String> {
    let input = match entities {
        [curve] => curve_dimension_input(kind, SketchEntityId(*curve)),
        [first, second] => pair_dimension_input(kind, [*first, *second], orientation),
        _ => None,
    };
    input.ok_or_else(|| format!(
        "dimension {kind:?} operands {entities:?}: expected a distance, circular or elliptical radius, or angle recipe"
    ))
}
fn curve_dimension_input(
    kind: &str,
    curve: SketchEntityId,
) -> Option<SketchDimensionalConstraintCreation> {
    let measured = match kind {
        kind if kind == DIM_CONSTRAINT_RADIUS.0.as_ref() => {
            MeasuredDimensionOperands::Radius { curve }
        }
        kind if kind == DIM_CONSTRAINT_DIAMETER.0.as_ref() => {
            MeasuredDimensionOperands::Diameter { curve }
        }
        kind if kind == DIM_CONSTRAINT_ELLIPSE_RADIUS.0.as_ref() => {
            MeasuredDimensionOperands::EllipseRadius { ellipse: curve }
        }
        kind if kind == DIM_CONSTRAINT_ELLIPSE_MINOR_RADIUS.0.as_ref() => {
            MeasuredDimensionOperands::EllipseMinorRadius { ellipse: curve }
        }
        _ => return None,
    };
    Some(SketchDimensionalConstraintCreation::Measured(measured))
}
fn pair_dimension_input(
    kind: &str,
    entities: [u64; 2],
    orientation: &str,
) -> Option<SketchDimensionalConstraintCreation> {
    use SketchDimensionalConstraintCreation::{Measured, Seeded};
    let points = entities.map(SketchEntityId);
    Some(match kind {
        kind if kind == DIM_CONSTRAINT_ANGLE.0.as_ref() => {
            Seeded(SeededDimensionOperands::Angle(points))
        }
        kind if kind == DIM_CONSTRAINT_DISTANCE.0.as_ref() => {
            Measured(MeasuredDimensionOperands::Distance {
                points,
                measure: dimension_distance_measure(orientation),
            })
        }
        kind if kind == DIM_CONSTRAINT_OFFSET.0.as_ref() => {
            Seeded(SeededDimensionOperands::Offset {
                point_line: points,
                linear_diameter: false,
            })
        }
        _ => return None,
    })
}
pub(crate) fn duplicate_linear_dimension(geometry: &Sketch2D, request: &AddDimensionArgs) -> bool {
    let Some([first, second]) = request
        .entities
        .as_deref()
        .and_then(|ids| <[u64; 2]>::try_from(ids).ok())
    else {
        return false;
    };
    let (a, b) = (SketchEntityId(first), SketchEntityId(second));
    if request.kind == DIM_CONSTRAINT_DISTANCE.0.as_ref() {
        let wanted = dimension_distance_measure(&request.orientation);
        return geometry.constraints().iter().any(|row| {
            matches!(
                row.relation,
                PlanarConstraint::Distance { points, measure, .. }
                    if measure == wanted && (points == [a, b] || points == [b, a])
            )
        });
    }
    if request.kind == DIM_CONSTRAINT_OFFSET.0.as_ref() {
        return geometry.constraints().iter().any(|row| {
            matches!(
                row.relation,
                PlanarConstraint::Offset { point, line, .. } if point == a && line == b
            )
        });
    }
    false
}
pub(crate) fn orientation_name(measure: DistanceMeasure) -> &'static str {
    match measure {
        DistanceMeasure::Horizontal => "horizontal",
        DistanceMeasure::Vertical => "vertical",
        DistanceMeasure::Aligned => "aligned",
    }
}
pub(crate) fn parse_orientation(name: &str) -> Result<DistanceMeasure, String> {
    match name {
        "horizontal" => Ok(DistanceMeasure::Horizontal),
        "vertical" => Ok(DistanceMeasure::Vertical),
        "aligned" => Ok(DistanceMeasure::Aligned),
        _ => Err(format!(
            "dimension orientation {name:?}: expected aligned, horizontal, or vertical"
        )),
    }
}
pub(crate) fn line_midpoint_hit(
    geometry: &Sketch2D,
    plane: oblikovati_model::sketch::SketchPlane,
    pixel: [i32; 2],
    window: &dyn crate::HeadWindow,
) -> Result<Option<[f64; 2]>, String> {
    let mut best: Option<(f64, [f64; 2])> = None;
    for line in geometry.lines() {
        let [a, b] = line.endpoints;
        let pa = geometry.point(a).map_err(|c| c.to_string())?.position;
        let pb = geometry.point(b).map_err(|c| c.to_string())?.position;
        let mid = [pa[0].midpoint(pb[0]), pa[1].midpoint(pb[1])];
        if let Ok(mid_px) = window.sketch_pixel(plane, mid) {
            let d = (f64::from(mid_px[0]) - f64::from(pixel[0]))
                .hypot(f64::from(mid_px[1]) - f64::from(pixel[1]));
            if d <= 3.5 && best.is_none_or(|(prev, _)| d < prev) {
                best = Some((d, mid));
            }
        }
    }
    Ok(best.map(|(_, mid)| mid))
}
fn dimension_distance_measure(orientation: &str) -> DistanceMeasure {
    match orientation {
        "horizontal" => DistanceMeasure::Horizontal,
        "vertical" => DistanceMeasure::Vertical,
        _ => DistanceMeasure::Aligned,
    }
}
