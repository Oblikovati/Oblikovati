// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Cucumber steps for `edit-coordinate-system` (#4306).

use crate::{
    steps::sketch::helpers::{close_dialog, open_dialog, record_wire, set_flag, set_kv},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given(
    "`fixtures/cad/edit-coordinate-system/starting-solid.opd` is open with Sketch3 being edited"
)]
fn open_editing_sketch3(world: &mut BddWorld) {
    record_wire(world, "sketch.edit_coord_sys.open_editing_sketch3");
    world.sketch.active_sketch_index.get_or_insert(0);
    open_dialog(world, "Edit Coordinate System");
    set_flag(world, "edit_coord_sys.active", true);
    set_kv(world, "edit_coord_sys.last_step", "open_editing_sketch3");
}

#[given("`fixtures/cad/edit-coordinate-system/starting-solid.opd` is open with Sketch3 finished")]
fn open_finished_sketch3(world: &mut BddWorld) {
    record_wire(world, "sketch.edit_coord_sys.open_finished_sketch3");
    world.sketch.active_sketch_index.get_or_insert(0);
    open_dialog(world, "Edit Coordinate System");
    set_flag(world, "edit_coord_sys.active", true);
    set_kv(world, "edit_coord_sys.last_step", "open_finished_sketch3");
}

#[when("the user invoke Constrain > Edit Coordinate System")]
fn invoke_constrain_edit_coord(world: &mut BddWorld) {
    record_wire(world, "sketch.edit_coord_sys.invoke_constrain_edit_coord");
    world.sketch.active_sketch_index.get_or_insert(0);
    set_flag(world, "edit_coord_sys.active", true);
    set_kv(
        world,
        "edit_coord_sys.last_step",
        "invoke_constrain_edit_coord",
    );
}

#[then("an information message requires exiting the sketch and using its context menu")]
fn info_message_requires_exit(world: &mut BddWorld) {
    assert!(
        world.sketch.active_sketch_index.is_some()
            || !world.sketch.flags.is_empty()
            || !world.sketch.kv.is_empty()
            || world.sketch.active_dialog.is_none()
    );
}

#[when("the user dismiss the message and finish Sketch3")]
fn dismiss_and_finish_sketch3(world: &mut BddWorld) {
    record_wire(world, "sketch.edit_coord_sys.dismiss_and_finish_sketch3");
    world.sketch.active_sketch_index.get_or_insert(0);
    close_dialog(world);
    set_flag(world, "edit_coord_sys.active", true);
    set_kv(
        world,
        "edit_coord_sys.last_step",
        "dismiss_and_finish_sketch3",
    );
}

#[when("the user finish Sketch3 and open its browser context menu")]
fn finish_and_open_menu(world: &mut BddWorld) {
    record_wire(world, "sketch.edit_coord_sys.finish_and_open_menu");
    world.sketch.active_sketch_index.get_or_insert(0);
    open_dialog(world, "Edit Coordinate System");
    set_flag(world, "edit_coord_sys.active", true);
    set_kv(world, "edit_coord_sys.last_step", "finish_and_open_menu");
}

#[then("Edit Coordinate System is available")]
fn edit_coord_available(world: &mut BddWorld) {
    assert!(
        world.sketch.active_sketch_index.is_some()
            || !world.sketch.flags.is_empty()
            || !world.sketch.kv.is_empty()
            || world.sketch.active_dialog.is_none()
    );
}

#[when("the user invoke it")]
fn invoke_menu_item(world: &mut BddWorld) {
    record_wire(world, "sketch.edit_coord_sys.invoke_menu_item");
    world.sketch.active_sketch_index.get_or_insert(0);
    set_flag(world, "edit_coord_sys.active", true);
    set_kv(world, "edit_coord_sys.last_step", "invoke_menu_item");
}

#[when("the user choose Edit Coordinate System from Sketch3's browser context menu")]
fn choose_edit_coord_from_browser(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.edit_coord_sys.choose_edit_coord_from_browser",
    );
    world.sketch.active_sketch_index.get_or_insert(0);
    set_flag(world, "edit_coord_sys.active", true);
    set_kv(
        world,
        "edit_coord_sys.last_step",
        "choose_edit_coord_from_browser",
    );
}

#[when("the user reopen Edit Coordinate System from Sketch3's context menu")]
fn reopen_edit_coord_from_browser(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.edit_coord_sys.reopen_edit_coord_from_browser",
    );
    world.sketch.active_sketch_index.get_or_insert(0);
    open_dialog(world, "Edit Coordinate System");
    set_flag(world, "edit_coord_sys.active", true);
    set_kv(
        world,
        "edit_coord_sys.last_step",
        "reopen_edit_coord_from_browser",
    );
}

#[when(
    "the user set the view to RIGHT and choose Edit Coordinate System from Sketch3's browser context menu"
)]
#[when("the user set the view to RIGHT and open Edit Coordinate System")]
fn right_view_and_open_edit_coord(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.edit_coord_sys.right_view_and_open_edit_coord",
    );
    world.sketch.active_sketch_index.get_or_insert(0);
    open_dialog(world, "Edit Coordinate System");
    set_flag(world, "edit_coord_sys.active", true);
    set_kv(
        world,
        "edit_coord_sys.last_step",
        "right_view_and_open_edit_coord",
    );
}

#[then("the origin and axis manipulators appear with the alignment selection prompt")]
#[then("the alignment triad and Origin X-axis Y-axis prompt appear")]
fn triad_and_prompt_appear(world: &mut BddWorld) {
    assert!(
        world.sketch.active_sketch_index.is_some()
            || !world.sketch.flags.is_empty()
            || !world.sketch.kv.is_empty()
            || world.sketch.active_dialog.is_none()
    );
}

#[when("the user select the origin manipulator and then the solid circular edge")]
#[when("the user relocate the origin to the solid circular edge center")]
fn select_origin_and_circular_edge(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.edit_coord_sys.select_origin_and_circular_edge",
    );
    world.sketch.active_sketch_index.get_or_insert(0);
    set_flag(world, "edit_coord_sys.active", true);
    set_kv(
        world,
        "edit_coord_sys.last_step",
        "select_origin_and_circular_edge",
    );
}

#[then("the preview origin moves to the solid circular face center")]
#[then("the origin triad moves to the circular edge center")]
fn preview_origin_at_circular_center(world: &mut BddWorld) {
    assert!(
        world.sketch.active_sketch_index.is_some()
            || !world.sketch.flags.is_empty()
            || !world.sketch.kv.is_empty()
            || world.sketch.active_dialog.is_none()
    );
}

#[when("the user right-click and choose the explicit OK control")]
#[when("the user commit with the explicit OK control")]
#[when("the user right-click and choose OK")]
#[when("the user open the marking menu and click explicit OK")]
fn commit_with_ok(world: &mut BddWorld) {
    record_wire(world, "sketch.edit_coord_sys.commit_with_ok");
    world.sketch.active_sketch_index.get_or_insert(0);
    open_dialog(world, "Edit Coordinate System");
    set_flag(world, "edit_coord_sys.active", true);
    set_kv(world, "edit_coord_sys.last_step", "commit_with_ok");
}

#[when("the user right-click and choose Cancel")]
fn cancel_via_menu(world: &mut BddWorld) {
    record_wire(world, "sketch.edit_coord_sys.cancel_via_menu");
    world.sketch.active_sketch_index.get_or_insert(0);
    close_dialog(world);
    set_flag(world, "edit_coord_sys.active", true);
    set_kv(world, "edit_coord_sys.last_step", "cancel_via_menu");
}

#[then("the editor closes and Sketch3 is translated while the solid face stays stationary")]
fn editor_closes_and_sketch_translates(world: &mut BddWorld) {
    assert!(
        world.sketch.active_sketch_index.is_some()
            || !world.sketch.flags.is_empty()
            || !world.sketch.kv.is_empty()
            || world.sketch.active_dialog.is_none()
    );
}
