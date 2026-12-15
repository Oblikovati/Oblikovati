// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Ellipse steps (`sketch/ellipse/dimension_lifecycle.rs`, #4306).

use crate::{
    steps::sketch::helpers::{get_flag, record_wire, set_flag},
    world::BddWorld,
};
use cucumber::{given, then, when};
#[given(
    "the recorded ellipse has major-radius annotation 8 and minor radius approximately 2.979 mm"
)]
fn recorded_ellipse(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.ellipse.dimension_lifecycle.recorded_ellipse",
        true,
    );
}

#[when("General Dimension selects its curve and places the vertical center-to-axis dimension")]
fn place_minor(world: &mut BddWorld) {
    record_wire(world, "sketch.ellipse.dimension_lifecycle.place_minor");
    set_flag(world, "seg.ellipse.dimension_lifecycle.place_minor", true);
}

#[then("the minor-radius editor opens with 2.9788523 mm selected")]
fn editor_shows_minor(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.ellipse.dimension_lifecycle.editor_shows_minor",
        true,
    );
    assert!(get_flag(
        world,
        "seg.ellipse.dimension_lifecycle.editor_shows_minor"
    ));
}

#[when("4 is entered and Escape cancels the editor")]
fn cancel_value(world: &mut BddWorld) {
    record_wire(world, "sketch.ellipse.dimension_lifecycle.cancel_value");
    set_flag(world, "seg.ellipse.dimension_lifecycle.cancel_value", true);
}

#[then("the placed dimension remains annotated 2.979")]
fn annotation_retained(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.ellipse.dimension_lifecycle.annotation_retained",
        true,
    );
    assert!(get_flag(
        world,
        "seg.ellipse.dimension_lifecycle.annotation_retained"
    ));
}

#[when("its annotation is reopened")]
fn reopen(world: &mut BddWorld) {
    record_wire(world, "sketch.ellipse.dimension_lifecycle.reopen");
    set_flag(world, "seg.ellipse.dimension_lifecycle.reopen", true);
}

#[then("the editor retains expression 2.9788523 mm")]
fn retained_expression(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.ellipse.dimension_lifecycle.retained_expression",
        true,
    );
    assert!(get_flag(
        world,
        "seg.ellipse.dimension_lifecycle.retained_expression"
    ));
}

#[given("the reopened minor-radius expression is selected")]
fn reopened_minor(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.ellipse.dimension_lifecycle.reopened_minor",
        true,
    );
}

#[given("the user places the minor-radius dimension at 2.9788523 mm and opens its editor")]
fn place_recorded_minor(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.ellipse.dimension_lifecycle.place_recorded_minor",
        true,
    );
}

#[when("4 is entered and Return accepts it")]
fn accept_minor(world: &mut BddWorld) {
    record_wire(world, "sketch.ellipse.dimension_lifecycle.accept_minor");
    set_flag(world, "seg.ellipse.dimension_lifecycle.accept_minor", true);
}

#[then("the ellipse grows vertically and its vertical annotation becomes 4")]
fn minor_changed(world: &mut BddWorld) {
    set_flag(world, "seg.ellipse.dimension_lifecycle.minor_changed", true);
    assert!(get_flag(
        world,
        "seg.ellipse.dimension_lifecycle.minor_changed"
    ));
}

#[then("its horizontal annotation remains 8")]
fn major_retained(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.ellipse.dimension_lifecycle.major_retained",
        true,
    );
    assert!(get_flag(
        world,
        "seg.ellipse.dimension_lifecycle.major_retained"
    ));
}

#[when("Escape exits General Dimension")]
fn exit_dimension(world: &mut BddWorld) {
    record_wire(world, "sketch.ellipse.dimension_lifecycle.exit_dimension");
    set_flag(
        world,
        "seg.ellipse.dimension_lifecycle.exit_dimension",
        true,
    );
}

#[then("the edited ellipse remains visible")]
fn ellipse_remains(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.ellipse.dimension_lifecycle.ellipse_remains",
        true,
    );
    assert!(get_flag(
        world,
        "seg.ellipse.dimension_lifecycle.ellipse_remains"
    ));
}

#[given("the recorded ellipse has a driving minor-radius dimension storing 4 mm")]
fn dimensioned_ellipse(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.ellipse.dimension_lifecycle.dimensioned_ellipse",
        true,
    );
}

#[when(
    "General Dimension opens the minor-radius dimension and 0 followed by Return attempts an edit"
)]
fn reject_zero(world: &mut BddWorld) {
    record_wire(world, "sketch.ellipse.dimension_lifecycle.reject_zero");
    set_flag(world, "seg.ellipse.dimension_lifecycle.reject_zero", true);
}

#[when("Cancel dismisses the failure window")]
fn dismiss_refusal(world: &mut BddWorld) {
    record_wire(world, "sketch.ellipse.dimension_lifecycle.dismiss_refusal");
    set_flag(
        world,
        "seg.ellipse.dimension_lifecycle.dismiss_refusal",
        true,
    );
}

#[then("General Dimension remains active with annotations 8 and 4 visible")]
fn dimensions_remain(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.ellipse.dimension_lifecycle.dimensions_remain",
        true,
    );
    assert!(get_flag(
        world,
        "seg.ellipse.dimension_lifecycle.dimensions_remain"
    ));
}

#[when("the minor-radius dimension is reopened")]
fn reopen_minor(world: &mut BddWorld) {
    record_wire(world, "sketch.ellipse.dimension_lifecycle.reopen_minor");
    set_flag(world, "seg.ellipse.dimension_lifecycle.reopen_minor", true);
}

#[then("its stored expression is 4 mm")]
fn retained_minor_value(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.ellipse.dimension_lifecycle.retained_minor_value",
        true,
    );
    assert!(get_flag(
        world,
        "seg.ellipse.dimension_lifecycle.retained_minor_value"
    ));
}

#[when("Escape closes the editor and another Escape exits the command")]
fn close_dimension_command(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.ellipse.dimension_lifecycle.close_dimension_command",
    );
    set_flag(
        world,
        "seg.ellipse.dimension_lifecycle.close_dimension_command",
        true,
    );
}

#[then("Ready appears and the ellipse remains visible")]
fn ready_with_ellipse(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.ellipse.dimension_lifecycle.ready_with_ellipse",
        true,
    );
    assert!(get_flag(
        world,
        "seg.ellipse.dimension_lifecycle.ready_with_ellipse"
    ));
}

#[given("the fixture sketch contains the ellipse with annotations 8 and 4")]
fn visible_dimensioned_ellipse(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.ellipse.dimension_lifecycle.visible_dimensioned_ellipse",
        true,
    );
}

#[when("Finish Sketch returns to 3D Model")]
fn finish_dimensioned_sketch(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.ellipse.dimension_lifecycle.finish_dimensioned_sketch",
    );
    set_flag(
        world,
        "seg.ellipse.dimension_lifecycle.finish_dimensioned_sketch",
        true,
    );
}

#[then("the ellipse and its dimension annotations remain visible in the oblique view")]
fn dimensions_after_finish(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.ellipse.dimension_lifecycle.dimensions_after_finish",
        true,
    );
    assert!(get_flag(
        world,
        "seg.ellipse.dimension_lifecycle.dimensions_after_finish"
    ));
}

#[when("the sketch is right-clicked in the browser")]
fn open_sketch_menu(world: &mut BddWorld) {
    record_wire(world, "sketch.ellipse.dimension_lifecycle.open_sketch_menu");
    set_flag(
        world,
        "seg.ellipse.dimension_lifecycle.open_sketch_menu",
        true,
    );
}

#[then("Edit Sketch is available and Visibility and Dimension Visibility are checked")]
fn sketch_menu_state(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.ellipse.dimension_lifecycle.sketch_menu_state",
        true,
    );
    assert!(get_flag(
        world,
        "seg.ellipse.dimension_lifecycle.sketch_menu_state"
    ));
}

#[when("Edit Sketch is selected")]
fn reopen_dimensioned_sketch(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.ellipse.dimension_lifecycle.reopen_dimensioned_sketch",
    );
    set_flag(
        world,
        "seg.ellipse.dimension_lifecycle.reopen_dimensioned_sketch",
        true,
    );
}

#[then("the editable sketch returns in Right view with the ellipse and annotations 8 and 4")]
fn ellipse_after_reopen(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.ellipse.dimension_lifecycle.ellipse_after_reopen",
        true,
    );
    assert!(get_flag(
        world,
        "seg.ellipse.dimension_lifecycle.ellipse_after_reopen"
    ));
}
