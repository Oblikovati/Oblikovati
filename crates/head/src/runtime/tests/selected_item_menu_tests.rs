// SPDX-License-Identifier: GPL-2.0-only
//! What a selected face or edge offers in the viewport, and the boundary chain of Boundary Patch
//! (#4432).

use super::part_panel_picks_tests::{
    change, click_at, frame, pixel_at, runtime_over_box, selection,
};
use crate::runtime::DesktopRuntime;
use oblikovati_api::wire::METHOD_SKETCH_ADD_ENTITY;
use oblikovati_command_core::{PanelValue, SelectorKind};
use oblikovati_gui::{GuiSelectionKind, GuiShellAction, GuiViewportMenu};
use oblikovati_workspace::MemoryDocumentFiles;
use serde_json::json;

type Runtime = DesktopRuntime<MemoryDocumentFiles>;

fn menu(rt: &mut Runtime) -> GuiViewportMenu {
    rt.open_part_menu();
    rt.build_frame_commands().viewport_menu.expect("a menu")
}

fn sector_labels(menu: &GuiViewportMenu) -> Vec<&str> {
    let sectors = menu.sectors.iter();
    sectors.map(|it| it.row.label.as_str()).collect()
}

fn row_labels(menu: &GuiViewportMenu) -> Vec<&str> {
    menu.rows.iter().map(|row| row.label.as_str()).collect()
}

/// Select the edge between the top and the front of the box.
fn select_front_edge(rt: &mut Runtime) {
    // The sketch of the box has a line at the same place.
    rt.handle_shell_action(&GuiShellAction::SetSelectionEnabled {
        kind: GuiSelectionKind::SketchEntity,
        enabled: false,
    });
    click_at(rt, [1.0, 0.0]);
    let selected = rt.selected_model_items();
    assert!(
        matches!(selected, [only] if only.starts_with("edge:")),
        "{selected:?}"
    );
}

#[test]
fn a_selected_edge_has_a_cue_and_the_view_commands() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_over_box();
    select_front_edge(&mut rt);
    let cue = rt.build_frame_commands().sketch_pick_cue.expect("a cue");
    // The filter is off for sketch items, thus the list does not offer the line at this place.
    assert_eq!(cue.candidates, ["1. Edge", "2. Face", "3. Extrusion1"]);
    let empty = pixel_at(&rt, [2.5, 1.5]);
    rt.filtered_item_at(empty).unwrap();
    let kept = rt.build_frame_commands().sketch_pick_cue.expect("a cue");
    assert_eq!(kept.pixel, cue.pixel);
    let menu = menu(&mut rt);
    // The first row comes from the preferences of the user.
    assert_eq!(row_labels(&menu), ["Chamfer", "Look At", "Home View"]);
    assert!(sector_labels(&menu).contains(&"Fillet"));
}

#[test]
fn look_at_shows_a_straight_edge_level() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_over_box();
    select_front_edge(&mut rt);
    let menu = menu(&mut rt);
    let look_at = menu.rows.iter().find(|row| row.label == "Look At").unwrap();
    rt.handle_shell_action(&look_at.action);
    frame(&mut rt);
    let refused = rt.status_message().contains("View Face");
    assert!(!refused, "{}", rt.status_message());
    let camera = rt.workspace().camera();
    let level = camera.up[0].abs() < 1e-9 && (camera.eye[0] - camera.target[0]).abs() < 1e-9;
    assert!(level, "{camera:?}");
}

#[test]
fn a_selected_face_offers_tangencies_in_the_ring_and_not_fillet() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_over_box();
    click_at(&mut rt, [1.0, 0.5]);
    let menu = menu(&mut rt);
    let ring = sector_labels(&menu);
    assert!(ring.contains(&"Select Tangencies"), "{ring:?}");
    assert!(ring.contains(&"Select Other..."), "{ring:?}");
    assert!(!ring.contains(&"Fillet"), "{ring:?}");
}

/// Select Other opened the Selection Filter and no list (shared-tool-lifecycle:1112, :1141).
#[test]
fn select_other_opens_the_candidates_of_a_face() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_over_box();
    click_at(&mut rt, [1.0, 0.5]);
    let menu = menu(&mut rt);
    let sectors = menu.sectors.iter().map(|it| &it.row);
    let mut rows = sectors.chain(&menu.rows);
    let row = rows.find(|row| row.label == "Select Other...").unwrap();
    let action = row.action.clone();
    let commands = rt.build_frame_commands();
    // The menu shows a row in gray when the rules refuse its action.
    assert!(action.enabled(&commands), "{action:?}");
    rt.handle_shell_action(&action);
    let cue = rt.build_frame_commands().sketch_pick_cue.expect("a cue");
    assert!(cue.list_open);
    assert_eq!(cue.candidates[0], "1. Face");
    assert!(cue.candidates.len() > 1, "{:?}", cue.candidates);
}

#[test]
fn a_selected_face_offers_the_view_commands() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_over_box();
    click_at(&mut rt, [1.0, 0.5]);
    let menu = menu(&mut rt);
    let rows = row_labels(&menu);
    let has = |label| rows.contains(&label);
    assert!(has("Look At") && has("Home View"), "{rows:?}");
}

#[test]
fn select_tangencies_adds_the_faces_beside_a_round_one() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_over_box();
    let round = super::part_panel_picks_tests::round_one_upright_edge(&mut rt);
    let click = crate::runtime::model_selection::ClickMode::Replace;
    rt.select_model_item(round, [1, 1], click).unwrap();
    rt.start_command("Select.Tangencies").unwrap();
    assert_eq!(rt.selected_model_items().len(), 3);
    rt.start_command("Select.Tangencies").unwrap();
    assert_eq!(rt.selected_model_items().len(), 3, "no face goes away");
}

#[test]
fn select_tangencies_needs_a_face() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_over_box();
    let refused = rt.start_command("Select.Tangencies").unwrap_err();
    assert!(refused.contains("select a face"), "{refused}");
}

/// One click on a line selected only this line, and the patch needs the closed boundary.
#[test]
fn one_click_gives_boundary_patch_the_closed_boundary() {
    let _lease = crate::test_context::acquire();
    let mut rt = super::part_panel_picks_tests::runtime_over_rectangle();
    rt.start_command("Surface.Patch").unwrap();
    frame(&mut rt);
    let field = rt.field_of_kind(SelectorKind::AnyEntity).expect("a field");
    click_at(&mut rt, [1.0, 0.0]);
    let status = rt.status_message();
    assert_eq!(selection(&rt, &field.id).len(), 4, "{status}");
    change(&mut rt, "automaticEdgeChain", PanelValue::Toggle(false));
    assert_eq!(selection(&rt, &field.id).len(), 1);
    change(&mut rt, "automaticEdgeChain", PanelValue::Toggle(true));
    assert_eq!(selection(&rt, &field.id).len(), 4);
}

/// The diagonal of the boundary is not a part of it (boundary-patch-05).
#[test]
fn a_click_on_a_diagonal_adds_nothing_to_the_boundary() {
    let _lease = crate::test_context::acquire();
    let mut rt = super::part_panel_picks_tests::runtime_over_rectangle();
    let line = json!({"sketchIndex": 0, "kind": "line", "points": [[0, 0], [2, 1]]});
    super::call_wire(&mut rt, METHOD_SKETCH_ADD_ENTITY, line);
    rt.start_command("Surface.Patch").unwrap();
    frame(&mut rt);
    let field = rt.field_of_kind(SelectorKind::AnyEntity).expect("a field");
    change(&mut rt, "automaticEdgeChain", PanelValue::Toggle(false));
    click_at(&mut rt, [1.5, 0.0]);
    let side = selection(&rt, &field.id);
    assert_eq!(side.len(), 1, "{}", rt.status_message());
    super::feature_preview_tests::settle(&mut rt);
    click_at(&mut rt, [1.0, 0.5]);
    assert_eq!(selection(&rt, &field.id), side);
    let status = rt.status_message();
    assert!(status.contains("inside the boundary"), "{status}");
}

fn scene_colors(rt: &Runtime) -> Vec<[f32; 4]> {
    let triangles = rt.current_scene().triangles.iter();
    triangles.map(|it| it.color).collect()
}

/// Viewport-entity-selection: a selected face looked like all other faces.
#[test]
fn a_selected_face_has_the_color_until_the_selection_ends() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_over_box();
    let own = scene_colors(&rt);
    click_at(&mut rt, [1.0, 0.5]);
    assert!(rt.has_selected_face(), "{:?}", rt.selected_model_items());
    rt.refresh_selected_outlines();
    let shown = scene_colors(&rt);
    let changed = own.iter().zip(&shown).filter(|(own, shown)| own != shown);
    // The top of the box is a rectangle.
    assert_eq!(changed.count(), 2);
    assert!(rt.clear_model_selection());
    rt.refresh_selected_outlines();
    assert_eq!(scene_colors(&rt), own);
}
