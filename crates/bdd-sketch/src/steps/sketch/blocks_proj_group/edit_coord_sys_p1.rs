// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Cucumber steps for `edit-coordinate-system` (#4306).

use super::{
    frame_place,
    frame_tool::{self, START},
    new_sketch_tool, ops,
};
use crate::steps::{expect, shell::live_shell::open_pinned_in_live_window};
use crate::world::BddWorld;
use cucumber::{given, then, when};

const FIXTURE: &str = "fixtures/cad/edit-coordinate-system/starting-solid.opd";
const SKETCH: &str = "Sketch3";

#[given(
    "`fixtures/cad/edit-coordinate-system/starting-solid.opd` is open with Sketch3 being edited"
)]
fn open_editing_sketch3(world: &mut BddWorld) {
    ops::open_fixture_on_sketch(world, FIXTURE, SKETCH);
    new_sketch_tool::is_in_edit(world, true);
}

#[given("`fixtures/cad/edit-coordinate-system/starting-solid.opd` is open with Sketch3 finished")]
fn open_finished_sketch3(world: &mut BddWorld) {
    open_pinned_in_live_window(world, FIXTURE);
    world.sketch.active_sketch_index = Some(ops::sketch_index_named(world, SKETCH));
    new_sketch_tool::is_in_edit(world, false);
}

#[when("the user invoke Constrain > Edit Coordinate System")]
fn invoke_constrain_edit_coord(world: &mut BddWorld) {
    ops::open_folded_tool(world, "Constrain", "Edit Coordinate System");
}

#[then("an information message requires exiting the sketch and using its context menu")]
fn info_message_requires_exit(world: &mut BddWorld) {
    expect::dialog_open(world, true);
    expect::text_shown(world, &["Finish the sketch", "context menu"]);
}

#[when("the user dismiss the message and finish Sketch3")]
fn dismiss_and_finish_sketch3(world: &mut BddWorld) {
    ops::click_ui(world, "OK");
    expect::text_absent(world, &["Finish the sketch to edit"]);
    new_sketch_tool::finish(world);
}

#[when("the user finish Sketch3 and open its browser context menu")]
fn finish_and_open_menu(world: &mut BddWorld) {
    new_sketch_tool::finish(world);
    frame_tool::open_menu_of_sketch(world);
}

#[then("Edit Coordinate System is available")]
fn edit_coord_available(world: &mut BddWorld) {
    expect::menu_open(world, true);
    expect::widget_enabled(world, &["Edit Coordinate System"], true);
}

#[when("the user invoke it")]
fn invoke_menu_item(world: &mut BddWorld) {
    frame_tool::choose_in_open_menu(world);
}

#[when("the user choose Edit Coordinate System from Sketch3's browser context menu")]
#[when("the user reopen Edit Coordinate System from Sketch3's context menu")]
fn choose_edit_coord_from_browser(world: &mut BddWorld) {
    frame_tool::open(world);
}

#[when(
    "the user set the view to RIGHT and choose Edit Coordinate System from Sketch3's browser context menu"
)]
#[when("the user set the view to RIGHT and open Edit Coordinate System")]
fn right_view_and_open_edit_coord(world: &mut BddWorld) {
    frame_tool::look_right(world);
    frame_tool::open(world);
}

#[then("the origin and axis manipulators appear with the alignment selection prompt")]
#[then("the alignment triad and Origin X-axis Y-axis prompt appear")]
fn triad_and_prompt_appear(world: &mut BddWorld) {
    frame_tool::is_shown(world);
}

#[when("the user select the origin manipulator and then the solid circular edge")]
#[when("the user relocate the origin to the solid circular edge center")]
fn select_origin_and_circular_edge(world: &mut BddWorld) {
    frame_tool::relocate_to_round_edge(world);
}

#[then("the preview origin moves to the solid circular face center")]
#[then("the origin triad moves to the circular edge center")]
fn preview_origin_at_circular_center(world: &mut BddWorld) {
    frame_tool::triad_is_kept(world, false);
    frame_tool::is_at_round_face(world);
}

#[when("the user right-click and choose the explicit OK control")]
#[when("the user commit with the explicit OK control")]
#[when("the user right-click and choose OK")]
#[when("the user open the marking menu and click explicit OK")]
fn commit_with_ok(world: &mut BddWorld) {
    frame_tool::choose_in_view_menu(world, "OK");
    frame_tool::is_closed(world);
}

#[when("the user right-click and choose Cancel")]
fn cancel_via_menu(world: &mut BddWorld) {
    frame_tool::choose_in_view_menu(world, "Cancel (ESC)");
    frame_tool::is_closed(world);
}

#[then("the editor closes and Sketch3 is translated while the solid face stays stationary")]
fn editor_closes_and_sketch_translates(world: &mut BddWorld) {
    frame_tool::is_closed(world);
    frame_place::settles(world, START, false);
    let (before, now) = (
        frame_place::kept(world, START),
        frame_place::placement(world),
    );
    for (old, new) in before.axes.into_iter().zip(now.axes) {
        assert!(frame_place::is_near(old, new), "axes: {before:?} {now:?}");
    }
    frame_place::solid_is_still(world);
}
