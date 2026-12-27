// SPDX-License-Identifier: GPL-2.0-only
//! Sketches on a view, and the crop and the break-out that use them (#4399, #4434).

use crate::runtime::tests::{
    call_wire,
    sheet_view_tests::{block_drawing, click_sheet, show},
    sketch_tool_input_tests::Runtime,
};
use oblikovati_api::wire::METHOD_DRAWING_VIEWS_LIST;
use oblikovati_command_core::PanelValue;
use oblikovati_foundation::{SheetItem, SheetItemKind};
use oblikovati_gui::{GuiDrawingSheetAction as Sheet, GuiShellAction};
use serde_json::json;

fn items(rt: &mut Runtime) -> Vec<SheetItem> {
    show(rt);
    rt.active_sheet().expect("a sheet").items.clone()
}

/// Draw one shape in the open sketch.
fn draw(rt: &mut Runtime, command: &str, points: [[f64; 2]; 2]) {
    rt.start_command(command).unwrap();
    for at in points {
        click_sheet(rt, at);
    }
}

/// Make a sketch on the view with the mouse, and select it in the browser.
fn select_new_sketch(rt: &mut Runtime, drawing: u64, command: &str, points: [[f64; 2]; 2]) {
    rt.start_command("Drawing.StartSketch").unwrap();
    click_sheet(rt, [100.0, 150.0]);
    draw(rt, command, points);
    rt.start_command("Drawing.FinishSketch").unwrap();
    let sketch = items(rt).pop().expect("a sketch");
    assert_eq!(sketch.kind, SheetItemKind::Sketch);
    let (view, item) = (sketch.view, sketch.name);
    let select = Sheet::SelectItem {
        drawing,
        view,
        item,
    };
    rt.run_sheet_action(&select).unwrap();
}

const CIRCLE: [[f64; 2]; 2] = [[100.0, 150.0], [106.0, 150.0]];

#[test]
fn a_selected_closed_sketch_crops_its_view_at_once() {
    let _lease = crate::test_context::acquire();
    let (mut rt, [_, drawing]) = block_drawing();
    select_new_sketch(&mut rt, drawing, "Drawing.SketchCircle", CIRCLE);
    rt.start_command("Drawing.CropView").unwrap();
    let listed = call_wire(&mut rt, METHOD_DRAWING_VIEWS_LIST, json!({}));
    assert_eq!(listed["views"][0]["cropCount"], json!(1));
    assert_eq!(rt.status_message(), "Select a view or view sketch");
}

#[test]
fn an_open_sketch_gives_a_notice_and_no_crop() {
    let _lease = crate::test_context::acquire();
    let (mut rt, [_, drawing]) = block_drawing();
    let line = [[90.0, 150.0], [105.0, 150.0]];
    select_new_sketch(&mut rt, drawing, "Drawing.SketchLine", line);
    rt.start_command("Drawing.CropView").unwrap();
    let notice = rt.frame.sheet_notice.clone().expect("a notice");
    assert!(notice.text.contains("closed profile"), "{notice:?}");
    rt.handle_shell_action(&GuiShellAction::CloseSheetNotice);
    assert!(rt.frame.sheet_notice.is_none());
    let kinds: Vec<_> = items(&mut rt).iter().map(|item| item.kind).collect();
    assert_eq!(kinds, [SheetItemKind::Sketch]);
}

#[test]
fn a_shape_needs_an_open_sketch_and_escape_keeps_the_sketch() {
    let _lease = crate::test_context::acquire();
    let (mut rt, _) = block_drawing();
    let refused = rt.start_command("Drawing.SketchLine").unwrap_err();
    assert!(refused.contains("expected an open sketch"), "{refused}");
    rt.start_command("Drawing.StartSketch").unwrap();
    click_sheet(&mut rt, [100.0, 150.0]);
    rt.start_command("Drawing.SketchLine").unwrap();
    click_sheet(&mut rt, [95.0, 150.0]);
    rt.escape_active_interaction();
    draw(
        &mut rt,
        "Drawing.SketchRectangle",
        [[95.0, 145.0], [105.0, 155.0]],
    );
    let [sketch] = <[_; 1]>::try_from(items(&mut rt)).expect("one sketch");
    assert!(sketch.is_closed && sketch.marks.len() == 4, "{sketch:?}");
}

#[test]
fn a_break_out_draws_its_boundary_and_then_opens_its_panel() {
    let _lease = crate::test_context::acquire();
    let (mut rt, _) = block_drawing();
    rt.start_command("Drawing.BreakOut").unwrap();
    click_sheet(&mut rt, [100.0, 150.0]);
    assert!(rt.shell.property_panel().spec().is_none(), "no boundary");
    // The browser shows the new sketch in the frame after the click.
    let rows = &rt.frame.projection.drawing().expect("a drawing").sheets[0].views[0].items;
    assert_eq!(rows.len(), 1, "{rows:?}");
    draw(&mut rt, "Drawing.SketchCircle", CIRCLE);
    rt.start_command("Drawing.FinishSketch").unwrap();
    assert!(
        rt.shell.property_panel().spec().is_some(),
        "{}",
        rt.status_message()
    );
    assert_eq!(rt.status_message(), "Select the depth point");
    let through = PanelValue::Choice("Through Part".into());
    let tool = rt
        .workspace
        .repl_mut()
        .active_tool_mut()
        .expect("the panel");
    tool.on_panel_edit("depth", through);
    rt.show_missing_click();
    assert_eq!(rt.status_message(), "Select a part to break through");
    click_sheet(&mut rt, [100.0, 170.0]);
    let is_valid = |rt: &Runtime| {
        let tool = rt.workspace.repl().active_tool();
        tool.is_some_and(|tool| tool.panel_spec().is_valid())
    };
    assert!(!is_valid(&rt), "a click on empty space selects no part");
    click_sheet(&mut rt, [90.0, 160.0]);
    assert!(is_valid(&rt), "{}", rt.status_message());
    rt.commit_panel_tool(false);
    let made = items(&mut rt).into_iter().map(|item| item.kind);
    assert!(made.into_iter().any(|kind| kind == SheetItemKind::BreakOut));
}
