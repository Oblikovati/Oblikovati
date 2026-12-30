// SPDX-License-Identifier: GPL-2.0-only
//! Tests of the editor of an equation curve (#4430).

use super::super::tests::{CIRCLE, place, recipe, sheet, tool};
use super::*;
use crate::slices::tool_session::SketchInteractiveTool;
use oblikovati_command_core::InteractiveTool;

/// A sketch with the circle, and the tool that edits it.
fn edited() -> (Sketch2D, SketchEntityId, SketchInteractiveTool) {
    let mut sketch = Sketch2D::default();
    let id = place(&recipe(&CIRCLE), &mut sketch).unwrap();
    let mut open = tool(&[]);
    for (field, value) in SketchToolSlice::equation_curve_values(&sketch, id.0).unwrap() {
        open.on_panel_edit(&field, value);
    }
    (sketch, id, open)
}

fn texts(tool: &SketchInteractiveTool, sketch: &Sketch2D) -> Vec<(&'static str, String)> {
    let slice = SketchToolSlice::new(SketchToolKind::EquationCurve);
    slice.equation_panel_texts(&tool.commit_values(), sketch, &sheet())
}

#[test]
fn an_edit_changes_the_same_curve_and_keeps_the_text_of_the_user() {
    let (mut sketch, id, mut open) = edited();
    assert_eq!(open.recipe.text(FIRST), "5 mm");
    assert!(SketchToolSlice::edits_equation_curve(&open.commit_values()));
    open.on_panel_edit(FIRST, PanelValue::Text("6".into()));
    assert_eq!(place(&open.recipe, &mut sketch).unwrap(), id);
    let curve = sketch.equation_curve(id).unwrap();
    assert_eq!((&*curve.expr_a, sketch.equation_curves().len()), ("6", 1));
    assert!((curve.samples[0][0] - 0.6).abs() < 1.0e-9); // tol:test
}

#[test]
fn show_units_gives_the_units_until_an_equation_changes() {
    let (sketch, _, mut open) = edited();
    open.on_panel_edit(FIRST, PanelValue::Text("6".into()));
    assert!(texts(&open, &sketch).is_empty());
    open.on_panel_edit(UNITS, PanelValue::Toggle(true));
    let shown = texts(&open, &sketch);
    assert!(shown.contains(&(FIRST, "6 mm".into())), "{shown:?}");
    open.on_panel_edit(FIRST, PanelValue::Text("7".into()));
    assert!(texts(&open, &sketch).is_empty());
}

#[test]
fn show_transform_gives_the_place_of_the_curve() {
    let (mut sketch, id, mut open) = edited();
    let mut curve = sketch.equation_curve(id).unwrap().clone();
    (curve.offset, curve.rotation_deg) = ([0.1, 0.0], 30.0);
    sketch.replace_equation_curve(curve).unwrap();
    open.on_panel_edit(PLACE, PanelValue::Toggle(true));
    let shown = texts(&open, &sketch).into_iter().map(|(_, text)| text);
    let shown: Vec<_> = shown.collect();
    assert_eq!(shown, ["1.000 mm", "0.000 mm", "30.00 deg"]);
}
