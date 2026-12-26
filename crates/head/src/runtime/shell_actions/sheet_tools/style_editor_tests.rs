// SPDX-License-Identifier: GPL-2.0-only
//! The user copies a style, changes the copy, and gives it to one dimension (#4434).

use super::tests::dimensions;
use crate::runtime::tests::{
    sheet_view_tests::{block_drawing, click_sheet, show},
    sketch_tool_input_tests::Runtime,
};
use oblikovati_command_core::PanelValue;
use oblikovati_gui::GuiStyleEditorAction as Action;

const ISO: &str = "Default (ISO)";
const COPY: &str = "Copy of Default (ISO)";

/// The height of the block, 20 mm, with its editor open.
fn dimension_with_editor() -> (Runtime, String) {
    let (mut rt, _) = block_drawing();
    rt.start_command("Drawing.OrdinateDimension").unwrap();
    for at in [[100.0, 150.0], [80.0, 140.0], [100.0, 160.0]] {
        click_sheet(&mut rt, at);
    }
    rt.finish_sheet_points();
    click_sheet(&mut rt, [150.0, 150.0]);
    rt.escape_active_interaction();
    show(&mut rt);
    let name = rt.dimension_at([150.0, 160.0]).expect("a label");
    rt.open_style_editor(&name).unwrap();
    (rt, name)
}

fn texts(rt: &mut Runtime) -> Vec<String> {
    let own = dimensions(rt);
    let texts = own.iter().map(|own| own["text"].as_str());
    texts.map(|text| text.expect("a text").to_owned()).collect()
}

#[test]
fn a_copied_style_goes_to_the_selected_dimension_only() {
    let _lease = crate::test_context::acquire();
    let (mut rt, name) = dimension_with_editor();
    rt.style_editor_action(&Action::AskName);
    let shown = rt.shown_style_editor().expect("an editor");
    assert_eq!(shown.new_style.as_deref(), Some(COPY));
    rt.style_editor_action(&Action::Create(COPY.into(), true));
    let on = Action::Set("unit_string".into(), PanelValue::Toggle(true));
    rt.style_editor_action(&on);
    assert!(rt.shown_style_editor().expect("an editor").changed);
    rt.style_editor_action(&Action::SaveAndClose);
    assert!(rt.shown_style_editor().is_none(), "{}", rt.status_message());
    assert_eq!(texts(&mut rt), ["0.00", "20.00"]);
    rt.frame.sheet_tool.select_dimension(Some(name));
    rt.style_editor_action(&Action::Assign(Some(COPY.into())));
    assert_eq!(texts(&mut rt), ["0.00", "20.00 mm"]);
    let offered = rt.offered_styles();
    assert_eq!(offered.assigned.as_deref(), Some(COPY));
    rt.style_editor_action(&Action::Assign(None));
    assert_eq!(texts(&mut rt), ["0.00", "20.00"]);
}

#[test]
fn a_change_must_be_saved_or_reset_before_a_different_style_shows() {
    let _lease = crate::test_context::acquire();
    let (mut rt, _) = dimension_with_editor();
    rt.style_editor_action(&Action::Create(COPY.into(), true));
    let wrong = Action::Set("text_height".into(), PanelValue::Text("no".into()));
    rt.style_editor_action(&wrong);
    assert!(rt.status_message().contains("got \"no\""));
    let on = Action::Set("unit_string".into(), PanelValue::Toggle(true));
    rt.style_editor_action(&on);
    rt.style_editor_action(&Action::Select(ISO.into()));
    assert!(rt.status_message().contains("Save or Reset first"));
    rt.style_editor_action(&Action::Reset);
    rt.style_editor_action(&Action::Back);
    let shown = rt.shown_style_editor().expect("an editor");
    assert_eq!((shown.selected.as_str(), shown.can_go_back), (ISO, false));
    rt.escape_active_interaction();
    assert!(rt.shown_style_editor().is_none());
}
