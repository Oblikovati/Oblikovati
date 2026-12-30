// SPDX-License-Identifier: GPL-2.0-only
//! The sketch of the tests of the pattern tools.

use super::SketchToolKind;
use crate::sketch::{Sketch2D, SketchEntityId};
use oblikovati_command_core::PanelValue;
use oblikovati_parameters::ParameterSheet;
use std::collections::BTreeMap;

pub(super) type PanelValues = BTreeMap<String, PanelValue>;

pub(super) fn sheet() -> ParameterSheet {
    ParameterSheet::new(Default::default())
}

const PLACES: [[f64; 2]; 6] = [
    [-4.0, -3.0],
    [4.0, -3.0],
    [4.0, 3.0],
    [-4.0, 3.0],
    [1.0, 0.0],
    [4.0, 0.0],
];

/// A rectangle with the corners (-4, -3) and (4, 3) and the lines 11 to 14, a point 5 at (1, 0),
/// and a construction circle 7 with its center 6 at (4, 0) and the radius 0.5.
pub(crate) fn sketch() -> Sketch2D {
    let mut sketch = Sketch2D::default();
    for (id, at) in (1..).map(SketchEntityId).zip(PLACES) {
        sketch.add_defining_point(id, at).unwrap();
    }
    for side in 1..=4 {
        let ends = [side, side % 4 + 1].map(SketchEntityId);
        sketch.add_line(SketchEntityId(10 + side), ends).unwrap();
    }
    let circle = SketchEntityId(7);
    sketch.add_circle(circle, SketchEntityId(6), 0.5).unwrap();
    sketch.set_curve_construction(&[circle], true).unwrap();
    sketch
}

/// The values of a pattern of the circle about the origin, with these other fields.
pub(super) fn values(fields: &[(&str, &str)]) -> PanelValues {
    let mut values = seeded(SketchToolKind::CircularPattern, fields);
    let axis = PanelValue::Selection(vec!["0 cm,0 cm".into()]);
    values.insert("points".into(), axis);
    values
}

/// The values of a pattern of the circle to the right, with these other fields.
pub(super) fn grid_values(fields: &[(&str, &str)]) -> PanelValues {
    let mut all = vec![("direction1", "1,0")];
    all.extend(fields);
    seeded(SketchToolKind::RectangularPattern, &all)
}

fn seeded(kind: SketchToolKind, fields: &[(&str, &str)]) -> PanelValues {
    let mut values = super::tool_recipe::SketchToolRecipe::new(kind).to_values();
    values.insert("entities".into(), PanelValue::Selection(vec!["7".into()]));
    let fields = fields.iter();
    values.extend(fields.map(|(id, text)| ((*id).into(), PanelValue::Text((*text).into()))));
    values
}
