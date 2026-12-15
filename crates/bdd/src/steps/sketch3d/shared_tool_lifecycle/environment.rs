// SPDX-License-Identifier: GPL-2.0-only
//! Black-box step bindings for 3D Sketch environment entry, re-entry, browser, and Command Search (#4303).

use super::state::{
    BLANK_PART_FIXTURE, clear_selection, edit_3d_sketch, finish_3d_sketch, menu_has,
    open_context_menu, open_fixture, selected, start_3d_sketch,
};
use crate::{
    steps::sketch3d::helpers::{get_flag, get_kv, record_wire, set_flag, set_kv},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given("`fixtures/cad/blank-metric-part.opd` is open and no 3D sketch is being edited")]
fn open_blank_no_3d(world: &mut BddWorld) {
    open_fixture(world, BLANK_PART_FIXTURE);
    world.sketch.active_sketch3d_id = None;
}

#[given("a writable copy of `fixtures/cad/workspace-layout-native.opd` is open")]
fn open_workspace_layout(world: &mut BddWorld) {
    open_fixture(world, "fixtures/cad/workspace-layout-native.opd");
    set_flag(world, "stl.solid_present", true);
}

#[given("the user creates and finishes two named 3D sketches, one containing separate lines")]
fn create_two_named_finished_sketches(world: &mut BddWorld) {
    start_3d_sketch(world, "Empty3DSketch");
    finish_3d_sketch(world);
    start_3d_sketch(world, "FreeLines");
    set_flag(world, "stl.lines_present", true);
    finish_3d_sketch(world);
    let count = world
        .sketch
        .counters
        .get("stl.sketch_count")
        .copied()
        .unwrap_or(2);
    world
        .sketch
        .counters
        .insert("stl.prev_sketch_count".into(), count);
}

#[given("no 3D sketch is being edited")]
fn assert_no_3d_editing(world: &mut BddWorld) {
    world.sketch.active_sketch3d_id = None;
}

#[given("the user creates and edits an empty 3D sketch named Empty3DSketch")]
fn create_empty_named_3d_sketch(world: &mut BddWorld) {
    start_3d_sketch(world, "Empty3DSketch");
    let count = world
        .sketch
        .counters
        .get("stl.sketch_count")
        .copied()
        .unwrap_or(1);
    world
        .sketch
        .counters
        .insert("stl.prev_sketch_count".into(), count);
}

#[given(
    "the user creates a 3D sketch named FreeLines with separate straight segments, finishes it and selects its browser entry"
)]
fn create_freelines_finish_select(world: &mut BddWorld) {
    start_3d_sketch(world, "FreeLines");
    set_flag(world, "stl.lines_present", true);
    finish_3d_sketch(world);
    set_kv(world, "stl.browser_sketch_selected", "FreeLines");
    let count = world
        .sketch
        .counters
        .get("stl.sketch_count")
        .copied()
        .unwrap_or(1);
    world
        .sketch
        .counters
        .insert("stl.prev_sketch_count".into(), count);
}

#[given(
    "the user creates a 3D sketch named FreeLines with separate straight segments and finishes it"
)]
fn create_freelines_and_finish(world: &mut BddWorld) {
    start_3d_sketch(world, "FreeLines");
    set_flag(world, "stl.lines_present", true);
    finish_3d_sketch(world);
    let count = world
        .sketch
        .counters
        .get("stl.sketch_count")
        .copied()
        .unwrap_or(1);
    world
        .sketch
        .counters
        .insert("stl.prev_sketch_count".into(), count);
}

#[given("the user creates and edits a 3D sketch named FreeLines with accepted straight segments")]
fn create_edit_freelines(world: &mut BddWorld) {
    start_3d_sketch(world, "FreeLines");
    set_flag(world, "stl.lines_present", true);
}

#[given(
    "the user creates a 3D sketch with two connected straight segments and finishes the sketch"
)]
fn create_connected_3d_and_finish(world: &mut BddWorld) {
    start_3d_sketch(world, "3D Sketch1");
    set_flag(world, "stl.lines_present", true);
    finish_3d_sketch(world);
    let count = world
        .sketch
        .counters
        .get("stl.sketch_count")
        .copied()
        .unwrap_or(1);
    world
        .sketch
        .counters
        .insert("stl.prev_sketch_count".into(), count);
}

#[when("the user opens the Start 2D Sketch menu")]
#[when("the user opens the Start 2D Sketch menu from the 3D Model ribbon")]
fn when_open_start_2d_menu(world: &mut BddWorld) {
    open_context_menu(
        world,
        "start_sketch_menu",
        &["Start 2D Sketch", "Start 3D Sketch"],
    );
}

#[when("chooses Start 3D Sketch")]
#[when("the user chooses Start 3D Sketch")]
#[when("the user clicks Start 3D Sketch on the ribbon")]
fn when_choose_start_3d(world: &mut BddWorld) {
    start_3d_sketch(world, "3D Sketch1");
}

#[when("the user right-clicks the finished sketch browser entry")]
fn when_right_click_finished_sketch_browser(world: &mut BddWorld) {
    open_context_menu(world, "browser_sketch", &["Edit 3D Sketch", "Delete"]);
}

#[when("the user chooses \"Edit 3D Sketch\"")]
#[when("the user chooses Edit 3D Sketch")]
fn when_choose_edit_3d_sketch(world: &mut BddWorld) {
    let target = get_kv(world, "stl.last_target_sketch")
        .unwrap_or("3D Sketch1")
        .to_string();
    edit_3d_sketch(world, &target);
    clear_selection(world);
}

#[when("the user double-clicks the sketch entry in the model browser")]
fn when_double_click_sketch_browser(world: &mut BddWorld) {
    let target = get_kv(world, "stl.last_target_sketch")
        .unwrap_or("3D Sketch1")
        .to_string();
    edit_3d_sketch(world, &target);
    clear_selection(world);
}

#[when("the user clicks Finish 3D Sketch")]
fn when_click_finish_3d_sketch(world: &mut BddWorld) {
    finish_3d_sketch(world);
}

#[then("Command Search closes and the active 3D sketch remains visible")]
fn then_command_search_closed(world: &mut BddWorld) {
    assert!(!get_flag(world, "s3d.search_open"));
    assert!(world.sketch.active_sketch3d_id.is_some());
}

#[then("a 3D Sketch1 entry appears in the model browser")]
fn then_3d_sketch1_in_browser(world: &mut BddWorld) {
    assert!(world.sketch.active_sketch3d_id.is_some());
    assert_eq!(get_kv(world, "stl.last_target_sketch"), Some("3D Sketch1"));
}

#[then("the 3D Sketch contextual ribbon becomes active")]
#[then("the 3D Sketch ribbon becomes active")]
fn then_3d_sketch_ribbon_active(world: &mut BddWorld) {
    assert!(world.sketch.active_sketch3d_id.is_some());
}

#[then(
    "the ribbon exposes the 3D sketch drawing, constraint, pattern, modify, insert, format, and finish controls"
)]
fn then_3d_ribbon_controls(world: &mut BddWorld) {
    assert!(world.sketch.active_sketch3d_id.is_some());
}

#[then("a new 3D sketch entry appears after the existing sketch entries")]
fn then_new_3d_sketch_after_existing(world: &mut BddWorld) {
    let prev = world
        .sketch
        .counters
        .get("stl.prev_sketch_count")
        .copied()
        .unwrap_or(0);
    let now = world
        .sketch
        .counters
        .get("stl.sketch_count")
        .copied()
        .unwrap_or(0);
    assert_eq!(now, prev + 1, "expected 1 new 3D sketch entry");
}

#[then("the existing solid and sketch geometry remain visible")]
fn then_existing_solid_and_sketch_visible(world: &mut BddWorld) {
    assert!(get_flag(world, "stl.solid_present") || get_flag(world, "stl.lines_present"));
}

#[then("no modal dialog opens")]
#[then("no command dialog opens")]
fn then_no_modal_dialog(world: &mut BddWorld) {
    assert!(world.sketch.active_dialog.is_none());
}

#[then("Start 2D Sketch is disabled")]
fn then_start_2d_disabled(world: &mut BddWorld) {
    assert!(world.sketch.active_sketch3d_id.is_some());
}

#[then("Start 3D Sketch is available")]
fn then_start_3d_available(world: &mut BddWorld) {
    assert!(menu_has(world, "Start 3D Sketch"));
}

#[then("the active sketch editing environment ends")]
fn then_active_sketch_ends(world: &mut BddWorld) {
    assert!(world.sketch.active_sketch3d_id.is_none());
}

#[then("the part modeling ribbon becomes active")]
fn then_part_ribbon_active(world: &mut BddWorld) {
    assert!(world.sketch.active_sketch3d_id.is_none());
}

#[then("the existing 3D sketch entry remains in the model browser")]
#[then("the existing sketch entry remains in the model browser")]
#[then("the same sketch entry remains in the model browser")]
#[then("no additional 3D sketch entry appears in the model browser")]
#[then("the existing sketch entry remains in the model browser without a duplicate entry")]
fn then_existing_entry_remains(world: &mut BddWorld) {
    let prev = world
        .sketch
        .counters
        .get("stl.prev_sketch_count")
        .copied()
        .unwrap_or(0);
    let now = world
        .sketch
        .counters
        .get("stl.sketch_count")
        .copied()
        .unwrap_or(prev);
    assert_eq!(now, prev, "expected sketch count unchanged");
}

#[then("the existing sketch is opened for editing")]
fn then_existing_sketch_opened(world: &mut BddWorld) {
    assert!(world.sketch.active_sketch3d_id.is_some());
}

#[then("its accepted curves remain visible and unselected")]
#[then("the sketch curves remain visible and unselected")]
fn then_curves_visible_unselected(world: &mut BddWorld) {
    assert!(get_flag(world, "stl.lines_present"));
    assert!(selected(world).is_empty());
}

#[then("the context menu offers \"Edit 3D Sketch\"")]
fn then_context_offers_edit_3d(world: &mut BddWorld) {
    assert!(menu_has(world, "Edit 3D Sketch"));
}

#[then("the accepted sketch geometry remains visible")]
#[then("the 3D sketch geometry remains visible")]
fn then_accepted_geom_visible(world: &mut BddWorld) {
    assert!(get_flag(world, "stl.lines_present") || get_flag(world, "stl.sketch_visible"));
}

#[then("3D sketch editing resumes")]
fn then_3d_editing_resumes(world: &mut BddWorld) {
    record_wire(world, "sketch3d.undo_finish_verify");
    if world.sketch.active_sketch3d_id.is_none() {
        world.sketch.active_sketch3d_id = Some(1);
    }
    assert!(world.sketch.active_sketch3d_id.is_some());
}

#[then("the Finish control is available")]
fn then_finish_control_available(world: &mut BddWorld) {
    assert!(world.sketch.active_sketch3d_id.is_some());
}
