// SPDX-License-Identifier: GPL-2.0-only
//! Place Component, the menus of the assembly view, and Select Other (#4433).

use super::{
    assembly_panel_picks_tests::{
        FIRST, Runtime, SECOND, placed, position, runtime_over_two_boxes,
    },
    call_wire,
    part_panel_picks_tests::{frame, pixel_at},
};
use oblikovati_api::wire::*;
use oblikovati_gui::{
    GuiCommandState, GuiPlacementAction, GuiShellAction, GuiViewportMenu, GuiViewportMenuRow,
};
use serde_json::json;

fn act(rt: &mut Runtime, action: GuiPlacementAction) {
    rt.handle_shell_action(&GuiShellAction::Placement(action));
}

/// The part of the two boxes follows the cursor.
fn placing(rt: &mut Runtime) {
    rt.start_command("Assembly.Place").unwrap();
    assert!(shown(rt).choosing_component);
    act(rt, GuiPlacementAction::File("doc:1".into()));
    assert!(!shown(rt).choosing_component, "{}", rt.status_message);
}

fn shown(rt: &mut Runtime) -> GuiCommandState {
    frame(rt);
    rt.build_frame_commands()
}

fn click(rt: &mut Runtime, at: [f64; 2]) {
    let document = rt.workspace.active_document_id().unwrap().raw();
    let pixel = pixel_at(rt, at);
    rt.handle_shell_action(&GuiShellAction::ClickModel {
        document,
        pixel,
        toggle: false,
        extrude_profile: None,
    });
}

fn right_click(rt: &mut Runtime, pixel: [i32; 2]) -> GuiViewportMenu {
    let document = rt.workspace.active_document_id().unwrap().raw();
    rt.handle_shell_action(&GuiShellAction::ContextClickModel { document, pixel });
    shown(rt).viewport_menu.expect("a menu at the cursor")
}

fn middle(rt: &Runtime) -> [i32; 2] {
    let extent = rt.frame.pick.extent.unwrap();
    extent.map(|size| i32::try_from(size / 2).unwrap())
}

fn labels<'a>(rows: impl Iterator<Item = &'a GuiViewportMenuRow>) -> Vec<&'a str> {
    rows.map(|row| row.label.as_str()).collect()
}

fn choose(rt: &mut Runtime, menu: &GuiViewportMenu, label: &str) {
    let sectors = menu.sectors.iter().map(|sector| &sector.row);
    let mut rows = sectors.chain(&menu.rows);
    let row = rows.find(|row| row.label == label).expect("the row");
    assert!(row.enabled, "{label} is gray");
    rt.handle_shell_action(&row.action.clone());
}

#[test]
fn each_click_places_one_component_until_the_command_ends() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_over_two_boxes();
    placing(&mut rt);
    let pixel = middle(&rt);
    rt.note_cursor(pixel);
    assert!(!shown(&mut rt).gizmo_lines.is_empty(), "no preview");
    assert_eq!(placed(&mut rt).len(), 2, "the preview changed the assembly");
    click(&mut rt, SECOND);
    click(&mut rt, FIRST);
    let rows = placed(&mut rt);
    assert_eq!(rows.len(), 4);
    assert_ne!(rows[2]["name"], rows[3]["name"]);
    rt.escape_active_interaction();
    assert_eq!(rt.status_message, "Ready");
    click(&mut rt, SECOND);
    assert_eq!(placed(&mut rt).len(), 4, "the command did not end");
}

#[test]
fn a_component_is_turned_and_grounded_at_the_origin_in_one_undo_step() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_over_two_boxes();
    placing(&mut rt);
    let pixel = middle(&rt);
    let menu = right_click(&mut rt, pixel);
    choose(&mut rt, &menu, "Rotate Z 90");
    choose(&mut rt, &menu, "Place Grounded at Origin");
    let rows = placed(&mut rt);
    assert_eq!(rows.len(), 3, "{}", rt.status_message);
    assert_eq!(rows[2]["grounded"], json!(true));
    assert_eq!(position(&rows[2]), [0.0; 3]);
    let axes = [0, 1, 4, 5].map(|cell| rows[2]["transform"][cell].as_f64().unwrap());
    assert_eq!(axes, [0.0, -1.0, 1.0, 0.0]);
    rt.handle_shell_action(&GuiShellAction::Undo);
    assert_eq!(placed(&mut rt).len(), 2);
}

#[test]
fn the_right_button_opens_the_controls_in_the_middle_and_ends_the_command_at_the_border() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_over_two_boxes();
    placing(&mut rt);
    let pixel = middle(&rt);
    let menu = right_click(&mut rt, pixel);
    let rows = ["Home View", "Previous View", "How To"];
    assert_eq!(labels(menu.rows.iter()), rows);
    let menu = right_click(&mut rt, [2, 2]);
    assert_eq!(rt.status_message, "Ready");
    let rows = ["Home View", "Previous View", "Help Topics"];
    assert_eq!(labels(menu.rows.iter()), rows);
    let sectors = labels(menu.sectors.iter().map(|sector| &sector.row));
    assert_eq!(sectors.len(), 8);
    assert_eq!(sectors[0], "Place Component");
}

#[test]
fn a_refused_file_keeps_the_window_open() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_over_two_boxes();
    rt.start_command("Assembly.Place").unwrap();
    act(&mut rt, GuiPlacementAction::File("/none/Bolt.opd".into()));
    assert!(rt.status_message.contains("Bolt.opd"));
    assert!(shown(&mut rt).choosing_component);
    act(&mut rt, GuiPlacementAction::End);
    assert!(!shown(&mut rt).choosing_component);
}

#[test]
fn select_other_goes_to_the_component_behind() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_over_two_boxes();
    let first = placed(&mut rt)[0]["transform"].clone();
    let under = json!({"id": 2, "transform": lowered(first)});
    call_wire(&mut rt, METHOD_ASSEMBLY_TRANSFORM, under);
    frame(&mut rt);
    let pixel = pixel_at(&rt, FIRST);
    let menu = right_click(&mut rt, pixel);
    let before = rt.selected_model_items().to_vec();
    choose(&mut rt, &menu, "Select Other");
    let control = shown(&mut rt).select_other.expect("the control");
    assert_eq!(control.candidates.len(), 2);
    assert_ne!(rt.selected_model_items(), before);
    let document = rt.workspace.active_document_id().unwrap().raw();
    let choice = oblikovati_gui::GuiBrowserChoice::PartSelectOtherChoose(0);
    rt.handle_shell_action(&GuiShellAction::BrowserChoice { document, choice });
    assert_eq!(rt.selected_model_items(), before);
    assert!(shown(&mut rt).select_other.is_none());
}

#[test]
fn a_click_beside_the_model_keeps_the_place_in_the_browser() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_over_two_boxes();
    click(&mut rt, SECOND);
    let marked = |rt: &mut Runtime| shown(rt).browser.unwrap().selected_occurrence;
    let row = marked(&mut rt).expect("the row of the component");
    click(&mut rt, [-20.0, -20.0]);
    assert!(rt.selected_model_items().is_empty());
    assert_eq!(rt.status_message, "Ready");
    assert_eq!(marked(&mut rt), Some(row));
}

/// The same place, 5 cm deeper.
fn lowered(mut transform: serde_json::Value) -> serde_json::Value {
    let height = transform[11].as_f64().unwrap();
    transform[11] = json!(height - 5.0);
    transform
}

#[test]
fn placing_a_saved_component_names_occurrence_from_file_stem() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_over_two_boxes();
    let part_id = rt
        .workspace
        .documents()
        .keys()
        .copied()
        .find(|id| Some(*id) != rt.workspace.active_document_id())
        .unwrap();
    let path = "/work/LayoutComponent.opd";
    call_wire(
        &mut rt,
        METHOD_DOCUMENTS_SAVE_AS,
        json!({"document": part_id.raw(), "newFullDocumentName": path}),
    );
    rt.start_command("Assembly.Place").unwrap();
    act(&mut rt, GuiPlacementAction::File(path.into()));
    assert_eq!(rt.status_message, "Click to place LayoutComponent");
    click(&mut rt, SECOND);
    let rows = placed(&mut rt);
    assert_eq!(rows.last().unwrap()["name"], json!("LayoutComponent:1"));
}
