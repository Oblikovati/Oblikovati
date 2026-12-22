// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for `features/drawing/leader-text/leader-text.feature`.

mod menu_and_dialog_steps;
mod steps;

use crate::{
    steps::drawing::{
        canvas_coords::dismiss_widget_with_escape,
        helpers::{
            assert_widget_absent, click_widget_live, ensure_base_view, ensure_drawing_document,
            list_annotations, list_views, open_ribbon_tab, refresh_drawing_state, wait_for_widget,
        },
        helpers::{click_until_widget, right_click_until_widget, sheet_mm_to_screen},
    },
    world::BddWorld,
};

pub(super) const FORMAT_TEXT_DIALOG: &str = "Format Text";
pub(super) const ARROWHEAD_DIALOG: &str = "Change Arrowhead";
pub(super) const UNIT_ATTRS_DIALOG: &str = "Edit Unit Attributes";
pub(super) const LEADER_EDGE_MM: [f64; 2] = [100.0, 100.0];
pub(super) const LEADER_END_MM: [f64; 2] = [180.0, 140.0];
pub(super) const LEADER_MID_MM: [f64; 2] = [140.0, 120.0];
pub(super) const LEADER_TEXT_MM: [f64; 2] = [195.0, 140.0];

pub(super) fn ensure_leader_view(world: &mut BddWorld) -> String {
    ensure_drawing_document(world);
    let views = list_views(world);
    if let Some(existing) = views.first() {
        return existing.name.clone();
    }
    ensure_base_view(world, "BaseView1", 100.0, 100.0)
}

pub(super) fn start_leader_text_ribbon(world: &mut BddWorld) {
    let _ = ensure_leader_view(world);
    open_ribbon_tab(world, "Annotate");
    let _ = click_widget_live(world, "Leader Text");
    let _ = wait_for_widget(world, "Select a location");
}

pub(super) fn place_leader_note_live(world: &mut BddWorld, text: &str, end_command: bool) {
    start_leader_text_ribbon(world);
    click_until_widget(
        world,
        sheet_mm_to_screen(world, LEADER_EDGE_MM),
        "Select next leader point",
    );
    let end_px = sheet_mm_to_screen(world, LEADER_END_MM);
    world.click_at(end_px).expect("click leader end point");
    std::thread::sleep(std::time::Duration::from_millis(60));
    right_click_until_widget(world, end_px, "Continue");
    enter_leader_note_text(world, text);
    if end_command {
        dismiss_widget_with_escape(world, "status bar", "Select a location");
        assert_widget_absent(world, "Select a location");
    }
    refresh_drawing_state(world);
}

/// Continue from the leader end point, type `text` into Format Text, and accept it.
fn enter_leader_note_text(world: &mut BddWorld, text: &str) {
    let _ = click_widget_live(world, "Continue");
    let _ = wait_for_widget(world, FORMAT_TEXT_DIALOG);
    let _ = click_widget_live(world, "Format Text Body");
    world.type_text(text).expect("type leader note text");
    let _ = click_widget_live(world, "OK");
    assert_widget_absent(world, FORMAT_TEXT_DIALOG);
}

pub(super) fn leader_annotation_count(world: &BddWorld) -> usize {
    list_annotations(world)
        .into_iter()
        .filter(|a| a.kind == "leaderText")
        .count()
}

pub(super) fn assert_widget_enabled(world: &BddWorld, query: &str, expected: bool) {
    let node = wait_for_widget(world, query);
    assert_eq!(
        node.enabled, expected,
        "expected accessible widget {query:?} enabled={expected}, got {}",
        node.enabled
    );
}
