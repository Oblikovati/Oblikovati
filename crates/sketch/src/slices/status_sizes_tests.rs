// SPDX-License-Identifier: GPL-2.0-only
//! Tests of the sizes in the status line (#4430).

use super::{SketchToolKind, status_sizes::STATUS_SIZES};
use crate::{Sketch2D, SketchToolSlice};
use oblikovati_command_core::{PanelValue, ToolPick};
use oblikovati_parameters::ParameterSheet;

fn shown(kind: SketchToolKind, end: [f64; 2]) -> Vec<(&'static str, String)> {
    let sheet = ParameterSheet::new(Default::default());
    let values = [(
        "points".to_owned(),
        PanelValue::Selection(vec!["0,0".into()]),
    )];
    let slice = SketchToolSlice::new(kind);
    let pick = ToolPick::Point2D(end);
    let sizes = slice.sizes_at(&values.into(), &pick, &Sketch2D::default(), &sheet);
    sizes.expect("sizes")
}

#[test]
fn a_circle_has_its_diameter_in_the_field_and_its_radius_in_the_status_line() {
    let sizes = shown(SketchToolKind::Circle, [0.3, 0.0]);
    assert_eq!(sizes[0], ("primary", "6.000 mm".into()));
    assert_eq!(sizes[1], (STATUS_SIZES, "Radius 3.000 mm".into()));
    let zero = shown(SketchToolKind::Circle, [0.0, 0.0]);
    assert_eq!(zero[1].1, "Radius 0.000 mm");
}

#[test]
fn the_status_line_counts_the_angle_of_a_line_up_to_a_full_turn() {
    let sizes = shown(SketchToolKind::Line, [0.0, -1.0]);
    let last = sizes.last().expect("the status");
    assert!(
        last.1.starts_with("Length 10.000 mm  Angle 270.00"),
        "{last:?}"
    );
}

#[test]
fn a_rectangle_has_no_text_in_the_status_line() {
    let sizes = shown(SketchToolKind::Rectangle, [1.0, 1.0]);
    assert!(sizes.iter().all(|(field, _)| *field != STATUS_SIZES));
}
