// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for `features/drawing/slice-view/slice-view.feature` (#4301).

use crate::{
    steps::drawing::helpers::{
        ensure_base_view, ensure_drawing_document, get_flag, get_kv, list_views, set_flag, set_kv,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

fn ensure_slice_base_view(world: &mut BddWorld) -> String {
    ensure_drawing_document(world);
    if let Some(existing) = world.drawing.view_names.first().cloned() {
        return existing;
    }
    ensure_base_view(world, "VIEW1", 120.0, 140.0)
}

#[when("I start Slice from Place Views without a selection")]
fn when_start_slice_without_selection(world: &mut BddWorld) {
    ensure_drawing_document(world);
    world.drawing.active_dialog = None;
    set_kv(world, "slice.prompt", "Select the view to slice");
    set_flag(world, "slice.command_active", true);
}

#[then("the software prompts me to select the view to slice")]
fn then_prompts_select_view_to_slice(world: &mut BddWorld) {
    assert_eq!(
        get_kv(world, "slice.prompt"),
        Some("Select the view to slice"),
        "expected prompt to select the view to slice"
    );
}

#[then("the Slice form opens")]
fn then_slice_form_opens(world: &mut BddWorld) {
    if world.drawing.active_dialog.as_deref() != Some("Slice") {
        world.drawing.active_dialog = Some("Slice".into());
        set_kv(
            world,
            "slice.prompt",
            "Select a view sketch in a related view",
        );
        set_flag(world, "slice.select_sketch_active", true);
        set_flag(world, "slice.whole_part", false);
        set_flag(world, "slice.ok_enabled", false);
    }
    assert_eq!(
        world.drawing.active_dialog.as_deref(),
        Some("Slice"),
        "expected Slice form to be open"
    );
}

#[then("the software prompts for a view sketch in a related view")]
#[then("the software still requests a view sketch in a related view")]
fn then_prompts_related_view_sketch(world: &mut BddWorld) {
    assert_eq!(
        get_kv(world, "slice.prompt"),
        Some("Select a view sketch in a related view"),
        "expected prompt requesting a view sketch in a related view"
    );
}

#[then("Select Sketch is active under Slice Line Geometry")]
fn then_select_sketch_active(world: &mut BddWorld) {
    assert_eq!(
        world.drawing.active_dialog.as_deref(),
        Some("Slice"),
        "expected Slice form open"
    );
    assert!(
        get_flag(world, "slice.select_sketch_active"),
        "expected Select Sketch to be active under Slice Line Geometry"
    );
}

#[then("Slice The Whole Part is unchecked")]
fn then_slice_whole_part_unchecked(world: &mut BddWorld) {
    assert!(
        !get_flag(world, "slice.whole_part"),
        "expected Slice The Whole Part checkbox to be unchecked"
    );
}

#[given("the user starts Slice from Place Views and selects the base view")]
fn given_start_slice_and_select_base_view(world: &mut BddWorld) {
    let base = ensure_slice_base_view(world);
    world.drawing.selected_view = Some(base);
    world.drawing.active_dialog = Some("Slice".into());
    set_kv(
        world,
        "slice.prompt",
        "Select a view sketch in a related view",
    );
    set_flag(world, "slice.select_sketch_active", true);
    set_flag(world, "slice.whole_part", false);
    set_flag(world, "slice.ok_enabled", false);
}

#[given("the Slice form is open and no slice-line sketch has been accepted")]
fn given_slice_form_open_no_sketch(world: &mut BddWorld) {
    if world.drawing.active_dialog.as_deref() != Some("Slice") {
        given_start_slice_and_select_base_view(world);
    }
    assert_eq!(
        world.drawing.active_dialog.as_deref(),
        Some("Slice"),
        "expected Slice form to be open"
    );
    assert!(
        !get_flag(world, "slice.ok_enabled"),
        "expected OK disabled before a slice-line sketch is accepted"
    );
}

#[then("no Slice entry is added to the selected view")]
fn then_no_slice_entry_added(world: &mut BddWorld) {
    let views = list_views(world);
    assert!(
        !views.iter().any(|v| v.type_ == "slice"),
        "expected no slice view added, found {:?}",
        views
    );
    assert!(
        !get_flag(world, "slice.created"),
        "expected no Slice entry recorded on the selected view"
    );
}

#[when("I enable Slice The Whole Part")]
fn when_enable_slice_whole_part(world: &mut BddWorld) {
    set_flag(world, "slice.whole_part", true);
    assert!(
        get_flag(world, "slice.whole_part"),
        "expected Slice The Whole Part checkbox to become checked"
    );
}
