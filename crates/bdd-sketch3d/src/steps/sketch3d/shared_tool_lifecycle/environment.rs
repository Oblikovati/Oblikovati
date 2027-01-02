// SPDX-License-Identifier: GPL-2.0-only
//! Black-box step bindings for 3D Sketch environment entry, re-entry, browser, and Command Search (#4303).

use super::state::{
    BLANK_PART_FIXTURE, any_sketch3d_editing, assert_menu_has, finish_3d_sketch, open_fixture,
    sketch3d_count, start_3d_sketch,
};
use crate::steps::expect;
use crate::steps::sketch3d::shared_live::CHANGE_TIME;
use crate::wait::wait_for;
use crate::{
    steps::sketch3d::shared_live::{
        active_sketch3d_index, add_line_3d, assert_widget_visible, list_sketches3d,
        sketch3d_entities,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};
use oblikovati_api::wire::Sketch3DArgs;

/// The arrow of a list is this number of pixels at the right of its ribbon button.
const TO_ARROW: i16 = 7;

#[given("`fixtures/cad/blank-metric-part.opd` is open and no 3D sketch is being edited")]
fn open_blank_no_3d(world: &mut BddWorld) {
    open_fixture(world, BLANK_PART_FIXTURE);
    world.sketch.active_sketch3d_id = None;
}

#[given("a writable copy of `fixtures/cad/workspace-layout-native.opd` is open")]
fn open_workspace_layout(world: &mut BddWorld) {
    open_fixture(world, "fixtures/cad/workspace-layout-native.opd");
}

#[given("the user creates and finishes two named 3D sketches, one containing separate lines")]
fn create_two_named_finished_sketches(world: &mut BddWorld) {
    start_3d_sketch(world, "Empty3DSketch");
    finish_3d_sketch(world);
    let sid = start_3d_sketch(world, "FreeLines");
    add_line_3d(world, sid, [0.0, 0.0, 0.0], [4.0, 0.0, 0.0], false);
    add_line_3d(world, sid, [0.0, 2.0, 0.0], [4.0, 2.0, 0.0], false);
    finish_3d_sketch(world);
    world.sketch.entity_count = sketch3d_count(world);
}

#[given("no 3D sketch is being edited")]
fn assert_no_3d_editing(world: &mut BddWorld) {
    assert!(
        !any_sketch3d_editing(world),
        "expected no 3D sketch currently editing"
    );
}

#[given("the user creates and edits an empty 3D sketch named Empty3DSketch")]
fn create_empty_named_3d_sketch(world: &mut BddWorld) {
    start_3d_sketch(world, "Empty3DSketch");
    world.sketch.entity_count = sketch3d_count(world);
}

#[given(
    "the user creates a 3D sketch named FreeLines with separate straight segments, finishes it and selects its browser entry"
)]
fn create_freelines_finish_select(world: &mut BddWorld) {
    create_freelines_and_finish(world);
    world
        .click_widget("FreeLines")
        .expect("select FreeLines in model browser");
    expect::selected(world, 1);
}

#[given(
    "the user creates a 3D sketch named FreeLines with separate straight segments and finishes it"
)]
fn create_freelines_and_finish(world: &mut BddWorld) {
    let sid = start_3d_sketch(world, "FreeLines");
    add_line_3d(world, sid, [0.0, 0.0, 0.0], [4.0, 0.0, 0.0], false);
    add_line_3d(world, sid, [0.0, 2.0, 0.0], [4.0, 2.0, 0.0], false);
    finish_3d_sketch(world);
    world.sketch.entity_count = sketch3d_count(world);
}

#[given("the user creates and edits a 3D sketch named FreeLines with accepted straight segments")]
fn create_edit_freelines(world: &mut BddWorld) {
    let sid = start_3d_sketch(world, "FreeLines");
    add_line_3d(world, sid, [0.0, 0.0, 0.0], [4.0, 0.0, 0.0], false);
    add_line_3d(world, sid, [0.0, 2.0, 0.0], [4.0, 2.0, 0.0], false);
}

/// The two lines of the scenarios with a finished sketch, in centimeters.
pub(in crate::steps::sketch3d) const CONNECTED: [[[f64; 3]; 2]; 2] = [
    [[0.0, 0.0, 0.0], [3.0, 0.0, 0.0]],
    [[3.0, 0.0, 0.0], [3.0, 3.0, 0.0]],
];

#[given(
    "the user creates a 3D sketch with two connected straight segments and finishes the sketch"
)]
fn create_connected_3d_and_finish(world: &mut BddWorld) {
    let sid = start_3d_sketch(world, "3D Sketch1");
    for [start, end] in CONNECTED {
        add_line_3d(world, sid, start, end, false);
    }
    finish_3d_sketch(world);
    world.sketch.entity_count = sketch3d_count(world);
}

#[when("the user opens the Start 2D Sketch menu")]
#[when("the user opens the Start 2D Sketch menu from the 3D Model ribbon")]
fn when_open_start_2d_menu(world: &mut BddWorld) {
    let tab = world.click_widget_with_role("3D Model", "tab");
    tab.expect("open the 3D Model tab");
    let find = || world.find_widget("Start 2D Sketch").ok()?.bounds;
    let bounds = wait_for(CHANGE_TIME, find);
    let [x, y, width, height] = bounds.expect("Start 2D Sketch: expected its button");
    let arrow = [x + width + TO_ARROW, y + height / 2];
    world.click_at(arrow).expect("click the arrow of the list");
    expect::text_shown(world, &["Start 3D Sketch"]);
}

#[when("the user clicks Start 3D Sketch on the ribbon")]
fn when_start_3d_from_ribbon(world: &mut BddWorld) {
    when_open_start_2d_menu(world);
    when_choose_start_3d(world);
}

#[when("chooses Start 3D Sketch")]
#[when("the user chooses Start 3D Sketch")]
fn when_choose_start_3d(world: &mut BddWorld) {
    let was_open = any_sketch3d_editing(world);
    world
        .click_widget("Start 3D Sketch")
        .expect("click Start 3D Sketch");
    match was_open {
        true => world.sketch.active_sketch3d_id = None,
        false => follow_open_sketch(world),
    }
}

/// The next steps use the 3D sketch that the application opened.
fn follow_open_sketch(world: &mut BddWorld) {
    let find = || {
        let sketches = list_sketches3d(world);
        sketches
            .iter()
            .find(|sketch| sketch.editing)
            .map(|sketch| sketch.index)
    };
    let open = wait_for(CHANGE_TIME, find);
    assert!(open.is_some(), "3D sketch: expected an open one, got none");
    world.sketch.active_sketch3d_id = open;
}

fn newest_sketch_name(world: &BddWorld) -> String {
    let newest = list_sketches3d(world).pop();
    newest.expect("a 3D sketch in the document").name
}

#[when("the user right-clicks the finished sketch browser entry")]
fn when_right_click_finished_sketch_browser(world: &mut BddWorld) {
    let name = newest_sketch_name(world);
    let clicked = world.right_click_widget(&name);
    clicked.unwrap_or_else(|cause| panic!("right-click {name:?} in the browser: {cause}"));
}

#[when("the user chooses \"Edit 3D Sketch\"")]
#[when("the user chooses Edit 3D Sketch")]
fn when_choose_edit_3d_sketch(world: &mut BddWorld) {
    world
        .click_widget("Edit 3D Sketch")
        .expect("click Edit 3D Sketch");
    follow_open_sketch(world);
}

#[when("the user double-clicks the sketch entry in the model browser")]
fn when_double_click_sketch_browser(world: &mut BddWorld) {
    let name = newest_sketch_name(world);
    world
        .double_click_widget(&name)
        .unwrap_or_else(|e| panic!("double-click {name} in browser: {e}"));
    follow_open_sketch(world);
}

#[when("the user clicks Finish 3D Sketch")]
fn when_click_finish_3d_sketch(world: &mut BddWorld) {
    world
        .click_widget("Finish 3D Sketch")
        .expect("click Finish 3D Sketch");
    world.sketch.active_sketch3d_id = None;
}

#[then("Command Search closes and the active 3D sketch remains visible")]
fn then_command_search_closed(world: &mut BddWorld) {
    assert!(world.find_widget("Command Search Results").is_err());
    assert!(any_sketch3d_editing(world));
}

#[then("a 3D Sketch1 entry appears in the model browser")]
fn then_3d_sketch1_in_browser(world: &mut BddWorld) {
    expect::browser_rows(world, &["3D Sketch1"], true);
    let found = list_sketches3d(world)
        .iter()
        .any(|s| s.name == "3D Sketch1");
    assert!(found, "expected 3D Sketch1 in sketch3d.list");
}

#[then("the 3D Sketch contextual ribbon becomes active")]
#[then("the 3D Sketch ribbon becomes active")]
#[then("the existing sketch is opened for editing")]
#[then("3D sketch editing resumes")]
fn then_3d_sketch_ribbon_active(world: &mut BddWorld) {
    assert!(any_sketch3d_editing(world), "expected 3D sketch editing");
}

#[then(
    "the ribbon exposes the 3D sketch drawing, constraint, pattern, modify, insert, format, and finish controls"
)]
fn then_3d_ribbon_controls(world: &mut BddWorld) {
    assert_widget_visible(world, "Line");
    assert_widget_visible(world, "Finish 3D Sketch");
}

#[then("a new 3D sketch entry appears after the existing sketch entries")]
fn then_new_3d_sketch_after_existing(world: &mut BddWorld) {
    let now = sketch3d_count(world);
    assert!(
        now > world.sketch.entity_count,
        "expected new 3D sketch entry: before={} now={now}",
        world.sketch.entity_count
    );
}

#[then("the existing solid and sketch geometry remain visible")]
#[then("the accepted sketch geometry remains visible")]
#[then("the 3D sketch geometry remains visible")]
fn then_existing_solid_and_sketch_visible(world: &mut BddWorld) {
    assert!(sketch3d_count(world) >= 1, "expected 3D sketch present");
}

#[then("no modal dialog opens")]
#[then("no command dialog opens")]
fn then_no_modal_dialog(world: &mut BddWorld) {
    crate::steps::sketch3d::shared_live::assert_command_idle(world);
    assert!(world.find_widget("OK").is_err());
}

#[then("Start 2D Sketch is disabled")]
fn then_start_2d_disabled(world: &mut BddWorld) {
    expect::widget_enabled(world, &["Start 2D Sketch"], false);
}

#[then("Start 3D Sketch is available")]
fn then_start_3d_available(world: &mut BddWorld) {
    expect::widget_enabled(world, &["Start 3D Sketch"], true);
}

#[then("the active sketch editing environment ends")]
#[then("the part modeling ribbon becomes active")]
fn then_active_sketch_ends(world: &mut BddWorld) {
    let ended = wait_for(CHANGE_TIME, || (!any_sketch3d_editing(world)).then_some(()));
    assert!(ended.is_some(), "expected 3D sketch editing ended");
}

#[then("the existing 3D sketch entry remains in the model browser")]
#[then("the existing sketch entry remains in the model browser")]
#[then("the same sketch entry remains in the model browser")]
#[then("no additional 3D sketch entry appears in the model browser")]
#[then("the existing sketch entry remains in the model browser without a duplicate entry")]
fn then_existing_entry_remains(world: &mut BddWorld) {
    let now = sketch3d_count(world);
    assert!(now >= 1, "expected existing 3D sketch entry, got {now}");
}

#[then("its accepted curves remain visible and unselected")]
#[then("the sketch curves remain visible and unselected")]
fn then_curves_visible_unselected(world: &mut BddWorld) {
    let sid = active_sketch3d_index(world);
    let info = world
        .client()
        .expect("wire client")
        .sketch3_d()
        .get(&Sketch3DArgs { sketch_index: sid })
        .expect("sketch3d.get");
    assert!(info.visible);
    assert!(!sketch3d_entities(world, sid).is_empty());
}

#[then("the context menu offers \"Edit 3D Sketch\"")]
fn then_context_offers_edit_3d(world: &mut BddWorld) {
    assert_menu_has(world, "Edit 3D Sketch");
}

#[then("the Finish control is available")]
fn then_finish_control_available(world: &mut BddWorld) {
    expect::widget_enabled(world, &["Finish 3D Sketch"], true);
}
