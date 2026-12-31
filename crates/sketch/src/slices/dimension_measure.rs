// SPDX-License-Identifier: GPL-2.0-only
//! What a General Dimension measures: the user can ask for the horizontal size of a sloping line,
//! or for the radius of a circle, in place of the usual size (#4439).

use super::{
    SketchConstraintKind, SketchConstraintSlice,
    constraint_session::TEXT_PLACE,
    line_midpoint::marked_midpoints,
    relation_operands::{Operand, Shape, operands},
};
use crate::{
    sketch::{Sketch2D, SketchEntityId},
    tolerances::GEOMETRIC_COINCIDENCE_TOL,
};
use oblikovati_api::types::{
    DIM_CONSTRAINT_ARC_LENGTH, DIM_CONSTRAINT_DIAMETER, DIM_CONSTRAINT_ELLIPSE_MINOR_RADIUS,
    DIM_CONSTRAINT_ELLIPSE_RADIUS, DIM_CONSTRAINT_RADIUS, DimensionConstraintKind,
};
use oblikovati_command_core::PanelValue;
use oblikovati_foundation::DomainError;
use std::collections::BTreeMap;

/// The field of the dimension tool.
pub(super) const MEASURE_FIELD: &str = "measure";
/// The usual size of the selected entities.
pub(super) const AUTOMATIC: &str = "Automatic";
const LINEAR: [&str; 3] = ["Aligned", "Vertical", "Horizontal"];
const RADIUS: &str = "Radius";
const DIAMETER: &str = "Diameter";
const ARC_LENGTH: &str = "Arc Length";
const MAJOR_RADIUS: &str = "Major Radius";
const MINOR_RADIUS: &str = "Minor Radius";
/// All values of the field.
pub(super) const MEASURES: [&str; 9] = [
    AUTOMATIC,
    LINEAR[0],
    LINEAR[1],
    LINEAR[2],
    DIAMETER,
    RADIUS,
    ARC_LENGTH,
    MAJOR_RADIUS,
    MINOR_RADIUS,
];

/// The measures that fit the selected shapes; the first one is the usual size.
fn fitting(shapes: &[Shape]) -> &'static [&'static str] {
    match shapes {
        [Shape::Line] | [Shape::Point, Shape::Point] => &LINEAR,
        [Shape::Circle] => &[DIAMETER, RADIUS],
        [Shape::Arc] => &[RADIUS, DIAMETER, ARC_LENGTH],
        [Shape::Ellipse] => &[MAJOR_RADIUS, MINOR_RADIUS],
        _ => &[],
    }
}

/// The kind and the orientation of the request, when the user chose a measure.
pub(super) fn chosen_measure(
    values: &BTreeMap<String, PanelValue>,
    shapes: &[Shape],
) -> Result<Option<(Option<DimensionConstraintKind>, String)>, DomainError> {
    let Some(chosen) = chosen(values).filter(|chosen| *chosen != AUTOMATIC) else {
        return Ok(None);
    };
    if !fitting(shapes).contains(&chosen) {
        return Err(DomainError::Validation {
            subject: format!("dimension measure {chosen:?} of {shapes:?}"),
            expected: format!("one of {:?}", [&[AUTOMATIC], fitting(shapes)].concat()),
        });
    }
    Ok(Some(measure_kind_or_orientation(chosen)))
}

fn measure_kind_or_orientation(chosen: &str) -> (Option<DimensionConstraintKind>, String) {
    let kind = match chosen {
        RADIUS => DIM_CONSTRAINT_RADIUS,
        DIAMETER => DIM_CONSTRAINT_DIAMETER,
        ARC_LENGTH => DIM_CONSTRAINT_ARC_LENGTH,
        MAJOR_RADIUS => DIM_CONSTRAINT_ELLIPSE_RADIUS,
        MINOR_RADIUS => DIM_CONSTRAINT_ELLIPSE_MINOR_RADIUS,
        orientation => return (None, orientation.to_ascii_lowercase()),
    };
    (Some(kind), String::new())
}

fn chosen(values: &BTreeMap<String, PanelValue>) -> Option<&str> {
    match values.get(MEASURE_FIELD) {
        Some(PanelValue::Choice(chosen)) => Some(chosen),
        _ => None,
    }
}

/// The orientation that the place of the text asks for: the user drags the text away from the
/// dimension line, thus the direction that is most square to the drag is the one to measure. A
/// size of zero, such as the height of a horizontal line, is not a choice.
///
/// # Example
/// `placed_orientation([[0.0; 2], [3.0, 1.0]], [1.5, 4.0]) == "horizontal"`
pub(super) fn placed_orientation([a, b]: [[f64; 2]; 2], text: [f64; 2]) -> &'static str {
    let along = [b[0] - a[0], b[1] - a[1]];
    let length = along[0].hypot(along[1]);
    let drag = [0, 1].map(|axis| text[axis] - (a[axis] + b[axis]) * 0.5);
    let square = |direction: [f64; 2]| (direction[0] * drag[0] + direction[1] * drag[1]).abs();
    let has_size = |size: f64| size.abs() > GEOMETRIC_COINCIDENCE_TOL;
    if !has_size(length) || !has_size(along[0]) || !has_size(along[1]) {
        return "aligned";
    }
    let aligned = square(along.map(|part| part / length));
    let [horizontal, vertical] = [square([1.0, 0.0]), square([0.0, 1.0])];
    if aligned <= horizontal.min(vertical) {
        "aligned"
    } else if horizontal <= vertical {
        "horizontal"
    } else {
        "vertical"
    }
}

/// The radius of the ellipse that the place of the text asks for. As for a sloping line, the text is
/// beside the measured size: a text above a level ellipse asks for the size along its level axis.
///
/// # Example
/// `placed_radius(&sketch, ellipse, [0.0, 5.0]) == Some(DIM_CONSTRAINT_ELLIPSE_RADIUS)` for a level
/// ellipse at the origin.
pub(super) fn placed_radius(
    sketch: &Sketch2D,
    ellipse: SketchEntityId,
    text: [f64; 2],
) -> Option<DimensionConstraintKind> {
    let ellipse = sketch.ellipse(ellipse).ok()?;
    let center = sketch.point(ellipse.center()).ok()?.position;
    let drag = [text[0] - center[0], text[1] - center[1]];
    let [x, y] = ellipse.major_axis();
    let along = (drag[0] * x + drag[1] * y).abs();
    let across = (drag[1] * x - drag[0] * y).abs();
    Some(if along <= across {
        DIM_CONSTRAINT_ELLIPSE_RADIUS
    } else {
        DIM_CONSTRAINT_ELLIPSE_MINOR_RADIUS
    })
}

impl SketchConstraintSlice {
    /// Put the place of the dimension text, in sketch coordinates, into the values of the tool.
    ///
    /// # Example
    /// ```
    /// use oblikovati_sketch::SketchConstraintSlice;
    /// let mut values = Default::default();
    /// SketchConstraintSlice::place_dimension_text(&mut values, [1.0, 2.5]);
    /// assert_eq!(values.len(), 1);
    /// ```
    pub fn place_dimension_text(values: &mut BTreeMap<String, PanelValue>, [x, y]: [f64; 2]) {
        values.insert(TEXT_PLACE.into(), PanelValue::Text(format!("{x},{y}")));
    }

    /// The sizes that a dimension of the selected entities can measure, and the one that is
    /// chosen. The list is empty when there is no choice.
    ///
    /// # Example
    /// ```
    /// use oblikovati_sketch::{Sketch2D, SketchConstraintKind, SketchConstraintSlice};
    /// let dimension = SketchConstraintSlice::new(SketchConstraintKind::GeneralDimension);
    /// let measures = dimension.measures(&Default::default(), &Sketch2D::default());
    /// assert!(measures.is_empty());
    /// ```
    pub fn measures(
        &self,
        values: &BTreeMap<String, PanelValue>,
        sketch: &Sketch2D,
    ) -> Vec<(&'static str, bool)> {
        if self.kind() != SketchConstraintKind::GeneralDimension {
            return Vec::new();
        }
        let offered = fitting(&picked_shapes(values, sketch));
        let chosen = chosen(values).filter(|chosen| offered.contains(chosen));
        let chosen = chosen.or(offered.first().copied());
        let mark = |measure: &&'static str| (*measure, Some(*measure) == chosen);
        offered.iter().map(mark).collect()
    }
}

/// The shape of each pick. The middle of a curve is a point, thus it has no size of its own.
fn picked_shapes(values: &BTreeMap<String, PanelValue>, sketch: &Sketch2D) -> Vec<Shape> {
    let ids = super::relation_edit::selected_ids(values).unwrap_or_default();
    let selected = operands(sketch, &ids).unwrap_or_default();
    let shape = |(operand, is_midpoint): (&Operand, bool)| match is_midpoint {
        true => Shape::Point,
        false => operand.shape,
    };
    let midpoints = marked_midpoints(values, &ids);
    selected.iter().zip(midpoints).map(shape).collect()
}
