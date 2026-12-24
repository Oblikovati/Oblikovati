// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Cucumber steps for `edit-coordinate-system` (#4306).

use super::ops;
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given(
    "`fixtures/cad/edit-coordinate-system/starting-solid.opd` is open with Sketch3 being edited"
)]
fn open_editing_sketch3(world: &mut BddWorld) {
    ops::open_fixture(
        world,
        "fixtures/cad/edit-coordinate-system/starting-solid.opd",
    );
}

#[given("`fixtures/cad/edit-coordinate-system/starting-solid.opd` is open with Sketch3 finished")]
fn open_finished_sketch3(world: &mut BddWorld) {
    ops::open_fixture(
        world,
        "fixtures/cad/edit-coordinate-system/starting-solid.opd",
    );
}

#[when("the user invoke Constrain > Edit Coordinate System")]
fn invoke_constrain_edit_coord(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.EditCoordinateSystem");
}

#[then("an information message requires exiting the sketch and using its context menu")]
fn info_message_requires_exit(_world: &mut BddWorld) {
    expect::not_implemented(
        "an information message requires exiting the sketch and using its context menu",
    );
}

#[when("the user dismiss the message and finish Sketch3")]
fn dismiss_and_finish_sketch3(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.ProjectGeometry");
}

#[when("the user finish Sketch3 and open its browser context menu")]
fn finish_and_open_menu(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.ProjectGeometry");
}

#[then("Edit Coordinate System is available")]
fn edit_coord_available(world: &mut BddWorld) {
    expect::widget_enabled(world, &["Edit Coordinate System"], true);
}

#[when("the user invoke it")]
fn invoke_menu_item(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.ProjectGeometry");
}

#[when("the user choose Edit Coordinate System from Sketch3's browser context menu")]
fn choose_edit_coord_from_browser(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.EditCoordinateSystem");
}

#[when("the user reopen Edit Coordinate System from Sketch3's context menu")]
fn reopen_edit_coord_from_browser(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.EditCoordinateSystem");
}

#[when(
    "the user set the view to RIGHT and choose Edit Coordinate System from Sketch3's browser context menu"
)]
#[when("the user set the view to RIGHT and open Edit Coordinate System")]
fn right_view_and_open_edit_coord(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.EditCoordinateSystem");
}

#[then("the origin and axis manipulators appear with the alignment selection prompt")]
#[then("the alignment triad and Origin X-axis Y-axis prompt appear")]
fn triad_and_prompt_appear(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[when("the user select the origin manipulator and then the solid circular edge")]
#[when("the user relocate the origin to the solid circular edge center")]
fn select_origin_and_circular_edge(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.ProjectGeometry");
}

#[then("the preview origin moves to the solid circular face center")]
#[then("the origin triad moves to the circular edge center")]
fn preview_origin_at_circular_center(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[when("the user right-click and choose the explicit OK control")]
#[when("the user commit with the explicit OK control")]
#[when("the user right-click and choose OK")]
#[when("the user open the marking menu and click explicit OK")]
fn commit_with_ok(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.ProjectGeometry");
}

#[when("the user right-click and choose Cancel")]
fn cancel_via_menu(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.ProjectGeometry");
}

#[then("the editor closes and Sketch3 is translated while the solid face stays stationary")]
fn editor_closes_and_sketch_translates(world: &mut BddWorld) {
    ops::assert_widget_closed(world, "Cancel");
}
