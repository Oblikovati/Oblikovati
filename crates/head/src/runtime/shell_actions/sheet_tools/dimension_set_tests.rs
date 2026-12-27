// SPDX-License-Identifier: GPL-2.0-only
//! The menu commands of a baseline set on a view of a block: 40 mm wide, 20 mm high (#4434).

use super::tests::dimensions;
use crate::runtime::tests::{
    call_wire,
    sheet_view_tests::{block_drawing, click_sheet, show},
    sketch_tool_input_tests::Runtime,
};
use oblikovati_api::wire::METHOD_DRAWING_VIEWS_ADD_BASE;
use oblikovati_command_core::PanelValue;
use oblikovati_gui::{
    GuiDrawingSheetAction as Sheet, GuiRichText, GuiSheetDimensionChange as Change, GuiShellAction,
    GuiTextEdit,
};
use serde_json::{Value, json};

/// A set of the two ends of the left edge and the upper end of the right edge.
fn placed_set(rt: &mut Runtime) -> Vec<String> {
    rt.start_command("Drawing.BaselineSet").unwrap();
    for edge in [[80.0, 150.0], [120.0, 150.0]] {
        click_sheet(rt, edge);
    }
    rt.finish_sheet_points();
    click_sheet(rt, [150.0, 150.0]);
    rt.finish_sheet_points();
    show(rt);
    texts(rt, "name")
}

fn texts(rt: &mut Runtime, field: &str) -> Vec<String> {
    let dims = dimensions(rt);
    let texts = dims.iter().map(|dim| dim[field].as_str());
    texts.map(|text| text.expect("a text").to_owned()).collect()
}

fn change(rt: &mut Runtime, drawing: u64, dimension: &str, change: Change) {
    let action = Sheet::ChangeDimension {
        drawing,
        dimension: dimension.into(),
        change,
    };
    rt.run_action(&GuiShellAction::DrawingSheet(action))
        .unwrap();
    show(rt);
}

#[test]
fn a_member_highlights_its_set_and_a_precision_goes_to_all_members() {
    let _lease = crate::test_context::acquire();
    let (mut rt, [_, drawing]) = block_drawing();
    let names = placed_set(&mut rt);
    assert_eq!(names.len(), 2, "{}", rt.status_message());
    rt.frame.sheet_tool.point_at([150.0, 150.0]);
    let marks = rt.shown_sheet_tool().marks;
    let named = |name: &str| marks.iter().filter(|mark| mark.name == name).count();
    assert_eq!(
        (named("Selected Dimension"), named("Dimension Grip")),
        (2, 8)
    );
    let set = Sheet::SetDimension {
        drawing,
        dimension: names[0].clone(),
        fields: vec![("precision", PanelValue::Choice("0".into()))],
    };
    rt.run_action(&GuiShellAction::DrawingSheet(set)).unwrap();
    assert_eq!(texts(&mut rt, "text"), ["20", "20"]);
}

#[test]
fn members_are_added_detached_and_deleted() {
    let _lease = crate::test_context::acquire();
    let (mut rt, [_, drawing]) = block_drawing();
    let names = placed_set(&mut rt);
    change(&mut rt, drawing, &names[0], Change::AddMember);
    assert_eq!(rt.status_message(), "Click on a location");
    click_sheet(&mut rt, [100.0, 160.0]);
    assert_eq!(dimensions(&mut rt).len(), 3, "{}", rt.status_message());
    assert_eq!(rt.status_message(), "Click on a location");
    assert!(rt.end_sheet_command());
    change(&mut rt, drawing, &names[0], Change::DetachMember);
    assert!(!rt.is_in_baseline_set(&names[0]));
    assert!(rt.is_in_baseline_set(&names[1]));
    change(&mut rt, drawing, &names[1], Change::DeleteMember);
    assert_eq!(dimensions(&mut rt).len(), 2);
}

#[test]
fn the_text_window_adds_words_to_one_member() {
    let _lease = crate::test_context::acquire();
    let (mut rt, [_, drawing]) = block_drawing();
    let names = placed_set(&mut rt);
    change(&mut rt, drawing, &names[0], Change::Text);
    let shown = rt.shown_text_editor().expect("the window for the text");
    assert_eq!(shown.text.text(), "<<>>");
    for edit in [
        GuiTextEdit::Text(GuiRichText::plain("<<>> TYP")),
        GuiTextEdit::Accept,
    ] {
        rt.run_action(&GuiShellAction::EditText(edit)).unwrap();
    }
    assert!(rt.shown_text_editor().is_none());
    assert_eq!(texts(&mut rt, "text"), ["20.00 TYP", "20.00"]);
}

#[test]
fn a_dimension_moves_to_the_next_click() {
    let _lease = crate::test_context::acquire();
    let (mut rt, [_, drawing]) = block_drawing();
    let names = placed_set(&mut rt);
    let before: Vec<Value> = dimensions(&mut rt);
    change(&mut rt, drawing, &names[0], Change::Move);
    assert_eq!(rt.status_message(), super::dimension_set::MOVE_PROMPT);
    click_sheet(&mut rt, [60.0, 150.0]);
    assert_eq!(rt.status_message(), "Ready");
    let sheet = rt.active_sheet().expect("a sheet");
    let place = sheet.dimensions.iter().find(|(name, _)| *name == names[0]);
    let [x, y] = place.expect("the dimension").1;
    // A click is on a whole pixel, thus its place is not exact.
    assert!((x - 60.0).hypot(y - 150.0) < 0.5, "moved to {:?}", [x, y]);
    assert_eq!(dimensions(&mut rt).len(), before.len());
}

fn add_view(rt: &mut Runtime, name: &str, orientation: &str, center: [f64; 2]) {
    let view = json!({
        "name": name, "orientation": orientation, "scale": 1.0,
        "centerXmm": center[0], "centerYmm": center[1]
    });
    call_wire(rt, METHOD_DRAWING_VIEWS_ADD_BASE, view);
    show(rt);
}

#[test]
fn a_dimension_moves_to_a_view_that_shows_its_edges_and_stays_with_a_notice_otherwise() {
    let _lease = crate::test_context::acquire();
    let (mut rt, [_, drawing]) = block_drawing();
    let names = placed_set(&mut rt);
    add_view(&mut rt, "Side", "right", [250.0, 150.0]);
    add_view(&mut rt, "Above", "top", [250.0, 230.0]);
    change(&mut rt, drawing, &names[0], Change::Move);
    click_sheet(&mut rt, [250.0, 230.0]);
    let notice = rt.frame.sheet_notice.take().expect("a notice");
    assert_eq!(
        (notice.title, notice.answer),
        ("Move Dimension to New View", "Cancel")
    );
    assert_eq!(rt.workspace.view_of_dimension(&names[0]), Some("Front"));
    change(&mut rt, drawing, &names[0], Change::Move);
    click_sheet(&mut rt, [250.0, 150.0]);
    assert!(rt.frame.sheet_notice.is_none(), "{}", rt.status_message());
    assert_eq!(rt.workspace.view_of_dimension(&names[0]), Some("Side"));
}
