// SPDX-License-Identifier: GPL-2.0-only
//! A user places a base view, adds views from it, and uses its menu, with the mouse (#4434).

use super::*;
use crate::runtime::tests::{
    call_wire,
    sheet_view_tests::{block_drawing, click_sheet, named, right_click_sheet, show},
    sketch_tool_input_tests::Runtime,
};
use oblikovati_api::wire::METHOD_DRAWING_VIEWS_LIST;
use oblikovati_gui::{GuiShellAction, GuiViewportMenuRow, PropertyPanelEvent};
use serde_json::{Value, json};

fn views(rt: &mut Runtime) -> Vec<Value> {
    let listed = call_wire(rt, METHOD_DRAWING_VIEWS_LIST, json!({}));
    listed["views"].as_array().cloned().unwrap_or_default()
}

fn mark_names(rt: &Runtime) -> Vec<String> {
    let marks = rt.view_marks().into_iter();
    marks.map(|mark| mark.name).collect()
}

/// The panel of a new base view, on a sheet that has the view Front already.
fn new_base_view() -> Runtime {
    let (mut rt, _) = block_drawing();
    rt.start_command(BASE_VIEW).unwrap();
    show(&mut rt);
    show(&mut rt);
    rt
}

fn ok(rt: &mut Runtime) {
    rt.handle_property_panel_event(&PropertyPanelEvent::Ok);
    show(rt);
    show(rt);
}

#[test]
fn a_new_view_has_a_frame_and_four_directions_before_ok() {
    let _lease = crate::test_context::acquire();
    let mut rt = new_base_view();
    assert_eq!(
        mark_names(&rt),
        [
            "View Preview",
            "Project Up",
            "Project Right",
            "Project Down",
            "Project Left"
        ]
    );
    assert!(named(&rt, "Project Down").is_some(), "the window draws it");
    assert_eq!(views(&mut rt).len(), 1, "the drawing is the same");
}

#[test]
fn a_click_beside_the_new_view_adds_a_view_that_hangs_from_it() {
    let _lease = crate::test_context::acquire();
    let mut rt = new_base_view();
    click_sheet(&mut rt, [210.0, 60.0]);
    let previews = mark_names(&rt).into_iter();
    assert_eq!(previews.filter(|name| name == "View Preview").count(), 2);
    ok(&mut rt);
    let added = views(&mut rt);
    assert_eq!(added.len(), 3, "{}", rt.status_message());
    assert_eq!(added[2]["baseView"], added[1]["name"]);
    assert_eq!(added[2]["centerXmm"], added[1]["centerXmm"]);
}

#[test]
fn two_clicks_move_the_new_view() {
    let _lease = crate::test_context::acquire();
    let mut rt = new_base_view();
    click_sheet(&mut rt, [210.0, 148.5]);
    click_sheet(&mut rt, [300.0, 200.0]);
    ok(&mut rt);
    let added = views(&mut rt);
    assert_eq!(added.len(), 2, "{}", rt.status_message());
    for (axis, wanted) in [("centerXmm", 300.0), ("centerYmm", 200.0)] {
        let at = added[1][axis].as_f64().unwrap();
        // tol:test — the size of one pixel on the sheet.
        assert!((at - wanted).abs() < 1.0, "{axis}: {at}");
    }
}

fn menu_row<'a>(rows: &'a [GuiViewportMenuRow], label: &str) -> &'a GuiViewportMenuRow {
    let found = rows.iter().find(|row| row.label == label);
    found.unwrap_or_else(|| panic!("{label:?}: expected it in {rows:?}"))
}

#[test]
fn the_menu_of_a_view_selects_it_and_changes_it() {
    let _lease = crate::test_context::acquire();
    let (mut rt, _) = block_drawing();
    right_click_sheet(&mut rt, [105.0, 152.0]);
    let commands = rt.build_frame_commands();
    assert_eq!(commands.selected_sheet_view.as_deref(), Some("Front"));
    let menu = commands.viewport_menu.expect("a menu");
    let around: Vec<_> = menu.sectors.iter().map(|it| &it.row.label).collect();
    assert_eq!(
        around,
        [
            "Projected View",
            "Section View",
            "Detail View",
            "Auxiliary View",
            "Edit View"
        ]
    );
    let label = menu_row(&menu.rows, "Show View Label");
    let shown = label.checked;
    rt.handle_shell_action(&label.action);
    let turn = &menu_row(&menu.rows, "Rotate").rows[0];
    rt.handle_shell_action(&turn.action);
    let view = &views(&mut rt)[0];
    assert_eq!(view["showLabel"], !shown, "{}", rt.status_message());
    assert_eq!(view["rotationDeg"], 270.0);
}

#[test]
fn a_projected_view_starts_from_the_selected_view_and_ends_in_the_menu() {
    let _lease = crate::test_context::acquire();
    let (mut rt, _) = block_drawing();
    click_sheet(&mut rt, [105.0, 152.0]);
    rt.start_command("Drawing.ProjectedView").unwrap();
    assert_eq!(rt.status_message(), "Select view location");
    click_sheet(&mut rt, [100.0, 220.0]);
    let wanted = "Select another view location or right-click and choose Create";
    assert_eq!(rt.status_message(), wanted);
    right_click_sheet(&mut rt, [100.0, 220.0]);
    let menu = rt.build_frame_commands().viewport_menu.expect("a menu");
    let create = menu.sectors.iter().find(|it| it.row.label == "Create");
    rt.handle_shell_action(&create.expect("the end of the command").row.action);
    assert_eq!(views(&mut rt).len(), 2, "{}", rt.status_message());
    assert!(rt.workspace().repl().active_tool().is_none());
}

#[test]
fn a_projected_view_leaves_the_line_and_comes_back() {
    let _lease = crate::test_context::acquire();
    let (mut rt, _) = block_drawing();
    click_sheet(&mut rt, [105.0, 152.0]);
    rt.start_command("Drawing.ProjectedView").unwrap();
    click_sheet(&mut rt, [100.0, 220.0]);
    ok(&mut rt);
    let align = |rt: &mut Runtime, label: &str| {
        right_click_sheet(rt, [100.0, 220.0]);
        let menu = rt.build_frame_commands().viewport_menu.expect("a menu");
        let row = menu_row(&menu_row(&menu.rows, "Alignment").rows, label).clone();
        assert!(row.enabled, "{label}");
        // The window closes its menu when the user chooses a row.
        rt.close_viewport_menu();
        rt.handle_shell_action(&row.action);
        show(rt);
    };
    align(&mut rt, "Break Alignment");
    let free = &views(&mut rt)[1];
    assert!(
        free["aligned"].is_null() && free["showLabel"] == true,
        "{free}"
    );
    click_sheet(&mut rt, [100.0, 220.0]);
    rt.start_command("Drawing.AlignView").unwrap();
    let menu = rt.build_frame_commands().viewport_menu.expect("a menu");
    assert!(!menu_row(&menu.rows, "Break Alignment").enabled);
    rt.close_viewport_menu();
    align(&mut rt, "Vertical");
    assert_eq!(rt.status_message(), "Select base view");
    click_sheet(&mut rt, [105.0, 152.0]);
    let back = &views(&mut rt)[1];
    assert!(
        back["aligned"] == true && back["showLabel"] == false,
        "{back}"
    );
}

#[test]
fn a_right_click_on_the_empty_sheet_opens_no_menu() {
    let _lease = crate::test_context::acquire();
    let (mut rt, _) = block_drawing();
    right_click_sheet(&mut rt, [300.0, 250.0]);
    assert!(rt.build_frame_commands().viewport_menu.is_none());
    rt.handle_shell_action(&GuiShellAction::AnswerDrawingPrompt(true));
    assert!(rt.status_message().contains("expected an open question"));
}
