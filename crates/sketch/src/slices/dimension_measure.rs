// SPDX-License-Identifier: GPL-2.0-only
//! What a General Dimension measures: the user can ask for the horizontal size of a sloping line,
//! or for the radius of a circle, in place of the usual size (#4439).

use super::{
    SketchConstraintKind, SketchConstraintSlice,
    constraint_session::TEXT_PLACE,
    relation_operands::{Shape, operands},
};
use crate::{sketch::Sketch2D, tolerances::GEOMETRIC_COINCIDENCE_TOL};
use oblikovati_api::types::{
    DIM_CONSTRAINT_ARC_LENGTH, DIM_CONSTRAINT_DIAMETER, DIM_CONSTRAINT_RADIUS,
    DimensionConstraintKind,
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
/// All values of the field.
pub(super) const MEASURES: [&str; 7] = [
    AUTOMATIC, LINEAR[0], LINEAR[1], LINEAR[2], DIAMETER, RADIUS, ARC_LENGTH,
];

/// The measures that fit the selected shapes; the first one is the usual size.
fn fitting(shapes: &[Shape]) -> &'static [&'static str] {
    match shapes {
        [Shape::Line] | [Shape::Point, Shape::Point] => &LINEAR,
        [Shape::Circle] => &[DIAMETER, RADIUS],
        [Shape::Arc] => &[RADIUS, DIAMETER, ARC_LENGTH],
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
    let kind = match chosen {
        RADIUS => DIM_CONSTRAINT_RADIUS,
        DIAMETER => DIM_CONSTRAINT_DIAMETER,
        ARC_LENGTH => DIM_CONSTRAINT_ARC_LENGTH,
        orientation => return Ok(Some((None, orientation.to_ascii_lowercase()))),
    };
    Ok(Some((Some(kind), String::new())))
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
        let ids = super::relation_edit::selected_ids(values).unwrap_or_default();
        let selected = operands(sketch, &ids).unwrap_or_default();
        let shapes: Vec<Shape> = selected.iter().map(|operand| operand.shape).collect();
        let offered = fitting(&shapes);
        let chosen = chosen(values).filter(|chosen| offered.contains(chosen));
        let chosen = chosen.or(offered.first().copied());
        let mark = |measure: &&'static str| (*measure, Some(*measure) == chosen);
        offered.iter().map(mark).collect()
    }
}
