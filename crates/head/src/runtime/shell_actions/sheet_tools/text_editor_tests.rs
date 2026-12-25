// SPDX-License-Identifier: GPL-2.0-only
//! The user writes, changes, and turns the texts of a sheet with the mouse (#4434).

use crate::runtime::tests::{
    sheet_view_tests::{block_drawing, click_sheet, named, right_click_sheet, show},
    sketch_tool_input_tests::Runtime,
};
use oblikovati_command_core::PanelValue;
use oblikovati_gui::{
    GuiDrawingSheetAction as Sheet, GuiRichText, GuiSheetDrag, GuiSheetPick, GuiShellAction,
    GuiTextChoice, GuiTextEdit, GuiTextEditor, GuiTextEmphasis, PropertyPanelEvent,
};

const PLACE: [f64; 2] = [250.0, 200.0];

fn editor(rt: &Runtime) -> GuiTextEditor {
    let shown = rt.build_frame_commands().text_editor;
    shown.unwrap_or_else(|| panic!("expected Format Text: {}", rt.status_message()))
}

fn is_open(rt: &Runtime) -> bool {
    rt.build_frame_commands().text_editor.is_some()
}

fn edit(rt: &mut Runtime, edit: GuiTextEdit) {
    rt.run_action(&GuiShellAction::EditText(edit)).unwrap();
    show(rt);
    show(rt);
}

fn write(rt: &mut Runtime, text: &str) {
    edit(rt, GuiTextEdit::Text(GuiRichText::plain(text)));
}

fn list(rt: &Runtime, label: &str) -> GuiTextChoice {
    let GuiTextEditor {
        format, property, ..
    } = editor(rt);
    let mut lists = format.into_iter().chain(property);
    let found = lists.find(|list| list.label == label);
    found.unwrap_or_else(|| panic!("expected the list {label:?}"))
}

fn on_sheet(rt: &Runtime, text: &str) -> bool {
    named(rt, text).is_some_and(|widget| widget.value.is_some())
}

/// A sheet with one note, and no command.
fn noted(text: &str) -> Runtime {
    let (mut rt, _) = block_drawing();
    rt.start_command("Drawing.Text").unwrap();
    click_sheet(&mut rt, PLACE);
    write(&mut rt, text);
    edit(&mut rt, GuiTextEdit::Accept);
    rt.escape_active_interaction();
    assert!(!is_open(&rt) && rt.workspace().repl().active_tool().is_none());
    rt
}

/// The row of the menu that is open.
fn row(rt: &Runtime, label: &str) -> GuiShellAction {
    let menu = rt.build_frame_commands().viewport_menu;
    let rows = menu.expect("a menu").rows;
    let row = rows.iter().find(|row| row.label == label);
    row.unwrap_or_else(|| panic!("{label:?}: got {rows:?}"))
        .action
        .clone()
}

#[test]
fn the_sheet_shows_a_note_while_the_user_writes_it() {
    let _lease = crate::test_context::acquire();
    let (mut rt, _) = block_drawing();
    rt.start_command("Drawing.Text").unwrap();
    assert!(
        rt.status_message().contains("location"),
        "{}",
        rt.status_message()
    );
    assert!(!is_open(&rt) && !rt.shell().property_panel().is_open());
    click_sheet(&mut rt, PLACE);
    write(&mut rt, "Hull inspection note");
    assert!(
        on_sheet(&rt, "Hull inspection note"),
        "{}",
        rt.status_message()
    );
    edit(&mut rt, GuiTextEdit::Accept);
    assert!(
        on_sheet(&rt, "Hull inspection note"),
        "{}",
        rt.status_message()
    );
    let tool = rt.workspace().repl().active_tool();
    assert_eq!(tool.map(|tool| tool.command_id()), Some("Drawing.AddNote"));
    click_sheet(&mut rt, [250.0, 220.0]);
    write(&mut rt, "second");
    rt.escape_active_interaction();
    show(&mut rt);
    assert!(!is_open(&rt) && !on_sheet(&rt, "second"));
    assert!(
        rt.workspace().repl().active_tool().is_some(),
        "the command continues"
    );
}

#[test]
fn the_menu_of_a_note_edits_and_turns_it() {
    let _lease = crate::test_context::acquire();
    let mut rt = noted("Hull inspection note");
    let on_note = [PLACE[0] + 4.0, PLACE[1] + 1.5];
    right_click_sheet(&mut rt, on_note);
    let turn = row(&rt, "Rotate 90 CW");
    let edit_text = row(&rt, "Edit Text");
    assert!(named(&rt, "Text Grip").is_some(), "the note has grips");
    rt.run_action(&turn).unwrap();
    show(&mut rt);
    show(&mut rt);
    let [left, top, right, bottom] = named(&rt, "Hull inspection note").unwrap().bounds;
    assert!(bottom - top > 2.0 * (right - left), "the note is vertical");
    rt.run_action(&edit_text).unwrap();
    assert_eq!(editor(&rt).text, GuiRichText::plain("Hull inspection note"));
    write(&mut rt, "Hull inspection note - revised");
    edit(&mut rt, GuiTextEdit::Accept);
    assert!(on_sheet(&rt, "Hull inspection note - revised"));
    assert!(
        rt.workspace().repl().active_tool().is_none(),
        "{}",
        rt.status_message()
    );
}

#[test]
fn a_part_of_a_note_can_be_italic() {
    let _lease = crate::test_context::acquire();
    let mut rt = noted("Hull note");
    let Some(note) = named(&rt, "Hull note") else {
        panic!("a note");
    };
    assert_eq!(note.value.as_deref(), Some("regular"));
    let drawing = rt.workspace().active_document_id().unwrap().raw();
    let name = "TEXT:1".to_owned();
    let edit_note = Sheet::EditNote {
        drawing,
        note: name,
    };
    rt.run_action(&GuiShellAction::DrawingSheet(edit_note))
        .unwrap();
    let italic = GuiRichText::plain("Hull note").with_emphasis(0..4, GuiTextEmphasis::Italic, true);
    edit(&mut rt, GuiTextEdit::Text(italic));
    edit(&mut rt, GuiTextEdit::Accept);
    let note = named(&rt, "Hull note").unwrap();
    assert_eq!(note.value.as_deref(), Some("italic"));
}

#[test]
fn the_window_offers_the_values_of_the_sheet_and_of_the_model() {
    let _lease = crate::test_context::acquire();
    let (mut rt, _) = block_drawing();
    rt.start_command("Drawing.Text").unwrap();
    click_sheet(&mut rt, PLACE);
    assert_eq!(list(&rt, "Type").options.len(), 9);
    let parameters = list(&rt, "Parameter");
    assert_eq!(list(&rt, "Source").selected, "part");
    let distance = parameters
        .options
        .iter()
        .find(|name| name.ends_with("= 40.000 mm"));
    let distance = distance.unwrap_or_else(|| panic!("{parameters:?}")).clone();
    edit(&mut rt, GuiTextEdit::Choose("name", distance));
    assert_eq!(editor(&rt).inserted, "40.000");
    edit(&mut rt, GuiTextEdit::Choose("precision", "2.12".into()));
    assert_eq!(editor(&rt).inserted, "40.00");
    edit(
        &mut rt,
        GuiTextEdit::Choose("kind", "Sheet Properties".into()),
    );
    let properties = list(&rt, "Property").options;
    assert!(
        properties.contains(&"Sheet Number".into()),
        "{properties:?}"
    );
    edit(&mut rt, GuiTextEdit::Choose("name", "Sheet Number".into()));
    let token = editor(&rt).inserted;
    write(&mut rt, &token);
    assert!(on_sheet(&rt, "1"), "{}", rt.status_message());
    edit(&mut rt, GuiTextEdit::Choose("kind", "Piping Style".into()));
    assert!(list(&rt, "Source").options.is_empty());
    let refused = GuiTextEdit::Choose("kind", "Colour".into());
    let refused = rt
        .run_action(&GuiShellAction::EditText(refused))
        .unwrap_err();
    assert!(refused.contains("Colour"), "{refused}");
}

#[test]
fn two_corners_give_the_note_a_box_that_breaks_its_text() {
    let _lease = crate::test_context::acquire();
    let (mut rt, _) = block_drawing();
    rt.start_command("Drawing.Text").unwrap();
    let drag = rt.build_frame_commands().sheet_tool.drag;
    assert_eq!(drag, Some(GuiSheetDrag::Box));
    let corners = GuiSheetPick {
        drawing: rt.workspace().active_document_id().unwrap().raw(),
        sheet_mm: [270.0, 160.0],
        mm_per_pixel: 0.5,
        double_click: false,
        from_mm: Some(PLACE),
        text: None,
    };
    rt.run_action(&GuiShellAction::PickSheet(corners)).unwrap();
    assert_eq!(rt.build_frame_commands().sheet_tool.drag, None);
    write(&mut rt, "Hull inspection note");
    for line in ["Hull", "inspection", "note"] {
        assert!(on_sheet(&rt, line), "{line:?}: {}", rt.status_message());
    }
}

/// A panel in front of the window took the letters and the click on OK.
#[test]
fn a_text_never_has_a_panel_beside_its_window() {
    let _lease = crate::test_context::acquire();
    let (mut rt, _) = block_drawing();
    rt.start_command("Drawing.Text").unwrap();
    rt.sync_panel_visibility_from_repl();
    assert!(!rt.shell().property_panel().is_open(), "before the click");
    click_sheet(&mut rt, PLACE);
    write(&mut rt, "DEBURR");
    rt.sync_panel_visibility_from_repl();
    assert!(is_open(&rt) && !rt.shell().property_panel().is_open());
}

#[test]
fn a_leader_takes_points_until_continue_and_then_its_text() {
    let _lease = crate::test_context::acquire();
    let (mut rt, _) = block_drawing();
    rt.start_command("Drawing.LeaderText").unwrap();
    for at in [[120.0, 150.0], [160.0, 180.0], [190.0, 180.0]] {
        click_sheet(&mut rt, at);
    }
    let preview = rt.build_frame_commands().sheet_tool.preview;
    assert_eq!(preview.len(), 2, "an arrow and a line: {preview:?}");
    assert_eq!(preview[1].1.len(), 3);
    let drawing = rt.workspace().active_document_id().unwrap().raw();
    let back = GuiShellAction::DrawingSheet(Sheet::RemoveLastPoint { drawing });
    rt.run_action(&back).unwrap();
    assert_eq!(rt.build_frame_commands().sheet_tool.preview[1].1.len(), 2);
    let finish = GuiShellAction::DrawingSheet(Sheet::FinishCommand { drawing });
    rt.run_action(&finish).unwrap();
    write(&mut rt, "Inspect edge");
    edit(&mut rt, GuiTextEdit::Accept);
    assert!(on_sheet(&rt, "Inspect edge"), "{}", rt.status_message());
    rt.escape_active_interaction();
    right_click_sheet(&mut rt, [140.0, 165.0]);
    rt.run_action(&row(&rt, "Edit Leader Text")).unwrap();
    assert_eq!(editor(&rt).text.text(), "Inspect edge");
    edit(&mut rt, GuiTextEdit::Cancel);
    rt.escape_active_interaction();
    right_click_sheet(&mut rt, [140.0, 165.0]);
    rt.run_action(&row(&rt, "Edit Arrowhead")).unwrap();
    let panel = rt.shell().property_panel();
    let title = panel.active_spec().map(|panel| panel.title.as_str());
    assert_eq!(title, Some("Change Arrowhead"));
    rt.handle_property_panel_event(&PropertyPanelEvent::Ok);
    assert!(!rt.shell().property_panel().is_open());
    right_click_sheet(&mut rt, [140.0, 165.0]);
    rt.run_action(&row(&rt, "Delete")).unwrap();
    show(&mut rt);
    assert!(!on_sheet(&rt, "Inspect edge"), "{}", rt.status_message());
}

/// A value that goes into the text has the notation of the text.
#[test]
fn a_note_with_its_own_units_shows_a_parameter_in_inches() {
    let _lease = crate::test_context::acquire();
    let mut rt = noted("Hull note");
    let drawing = rt.workspace().active_document_id().unwrap().raw();
    let units = Sheet::EditUnitAttributes {
        drawing,
        note: "TEXT:1".into(),
    };
    rt.run_action(&GuiShellAction::DrawingSheet(units)).unwrap();
    for (field, value) in [
        ("standards", PanelValue::Toggle(false)),
        ("linear", PanelValue::Choice("in".into())),
        ("unit_string", PanelValue::Toggle(true)),
    ] {
        rt.handle_property_panel_event(&PropertyPanelEvent::FieldChanged {
            field_id: field.into(),
            value,
        });
    }
    rt.handle_property_panel_event(&PropertyPanelEvent::Ok);
    let edit_note = Sheet::EditNote {
        drawing,
        note: "TEXT:1".into(),
    };
    rt.run_action(&GuiShellAction::DrawingSheet(edit_note))
        .unwrap();
    let options = list(&rt, "Parameter").options;
    let size = options.iter().find(|name| name.ends_with("= 40.000 mm"));
    let size = size.unwrap_or_else(|| panic!("{options:?}")).clone();
    edit(&mut rt, GuiTextEdit::Choose("name", size));
    assert_eq!(editor(&rt).inserted, "1.575 in");
}

#[test]
fn cancel_keeps_the_caption_and_the_panel_of_the_view() {
    let _lease = crate::test_context::acquire();
    let (mut rt, _) = block_drawing();
    rt.edit_drawing_view("Front").unwrap();
    let open = PropertyPanelEvent::FieldChanged {
        field_id: "edit_label".into(),
        value: PanelValue::Toggle(true),
    };
    rt.handle_property_panel_event(&open);
    let before = editor(&rt).text;
    assert!(before.text().contains("<View Identifier>"), "{before:?}");
    write(&mut rt, "FRONT");
    edit(&mut rt, GuiTextEdit::Cancel);
    assert!(!is_open(&rt) && rt.shell().property_panel().is_open());
    rt.handle_property_panel_event(&open);
    assert_eq!(editor(&rt).text, before);
}
