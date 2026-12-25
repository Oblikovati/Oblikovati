// SPDX-License-Identifier: GPL-2.0-only
//! The editor of an ordinate dimension (#4434).

use crate::{
    models::DrawingModels,
    slices::{DrawingCommandSlice, ordinate::tests::drawing_with_a_set, panel_commit::tests::set},
};
use oblikovati_command_core::PanelValue;

#[test]
fn the_editor_changes_the_text_and_the_precision_of_one_label() {
    let (mut doc, names) = drawing_with_a_set();
    let models = DrawingModels::default();
    let mut tool = DrawingCommandSlice::dimension_tool(&doc, &models, &names[1]).unwrap();
    assert_eq!(tool.panel_spec().title, "Edit Dimension");
    assert!(tool.panel_spec().disabled_fields.contains("model_value"));
    set(&mut tool, "text", PanelValue::Text("<<>> TYP".into()));
    set(&mut tool, "precision", PanelValue::Choice("0.1".into()));
    DrawingCommandSlice::commit_panel(&mut doc, tool.as_ref(), None).unwrap();
    let style = doc.resolve_dimension_style(None);
    let shown = doc.ordinate_dimensions_on_sheet(0);
    let shown: Vec<_> = shown.iter().map(|own| own.format(&style)).collect();
    assert_eq!(shown, ["0.00", "20.0 TYP", "30.00"]);

    set(&mut tool, "text", PanelValue::Text("TYP".into()));
    let refused = DrawingCommandSlice::commit_panel(&mut doc, tool.as_ref(), None);
    assert!(refused.unwrap_err().to_string().contains("TYP"));
}
