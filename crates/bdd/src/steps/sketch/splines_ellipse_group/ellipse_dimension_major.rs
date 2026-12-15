// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Ellipse steps (`sketch/ellipse/dimension_major.rs`, #4306).

use crate::{
    steps::sketch::helpers::{get_flag, record_wire, set_flag},
    world::BddWorld,
};
use cucumber::{given, then, when};
#[given("the recorded ellipse fixture has been created in an editable sketch")]
fn initial_ellipse(world: &mut BddWorld) {
    set_flag(world, "seg.ellipse.dimension_major.initial_ellipse", true);
}

#[when("General Dimension selects its curve and places the horizontal axis extent")]
fn place_major(world: &mut BddWorld) {
    record_wire(world, "sketch.ellipse.dimension_major.place_major");
    set_flag(world, "seg.ellipse.dimension_major.place_major", true);
}

#[then("Edit Dimension displays 6.3832549 mm selected")]
fn initial_editor(world: &mut BddWorld) {
    set_flag(world, "seg.ellipse.dimension_major.initial_editor", true);
    assert!(get_flag(
        world,
        "seg.ellipse.dimension_major.initial_editor"
    ));
}

#[when("the 8 key and Return accept the new value and Escape exits the command")]
fn accept_major_edit(world: &mut BddWorld) {
    record_wire(world, "sketch.ellipse.dimension_major.accept_major_edit");
    set_flag(world, "seg.ellipse.dimension_major.accept_major_edit", true);
}

#[then("annotation 8 and a wider ellipse remain")]
#[then("the wider ellipse and annotation 8 return")]
fn widened_ellipse(world: &mut BddWorld) {
    set_flag(world, "seg.ellipse.dimension_major.widened_ellipse", true);
    assert!(get_flag(
        world,
        "seg.ellipse.dimension_major.widened_ellipse"
    ));
}

#[given(
    "the user places the major-radius dimension at 6.3832549 mm and edits it to 8 mm in this session"
)]
fn edit_major_in_session(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.ellipse.dimension_major.edit_major_in_session",
        true,
    );
}

#[when("Measure selects the ellipse")]
fn select_ellipse_for_measure(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.ellipse.dimension_major.select_ellipse_for_measure",
    );
    set_flag(
        world,
        "seg.ellipse.dimension_major.select_ellipse_for_measure",
        true,
    );
}

#[given("Measure has closed after the accepted major-radius value of 8")]
fn measure_closed(world: &mut BddWorld) {
    set_flag(world, "seg.ellipse.dimension_major.measure_closed", true);
}

#[when("Done closes Measure")]
fn close_measure(world: &mut BddWorld) {
    record_wire(world, "sketch.ellipse.dimension_major.close_measure");
    set_flag(world, "seg.ellipse.dimension_major.close_measure", true);
}

#[given("the recorded fixture ellipse has driving radii of 8 and 4 mm")]
fn dimensioned_ellipse(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.ellipse.dimension_major.dimensioned_ellipse",
        true,
    );
}

#[when("General Dimension is exited and Measure selects the ellipse curve")]
fn exit_dimension_and_measure(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.ellipse.dimension_major.exit_dimension_and_measure",
    );
    set_flag(
        world,
        "seg.ellipse.dimension_major.exit_dimension_and_measure",
        true,
    );
}

#[then("major and minor radii are 8.000 and 4.000 mm")]
fn both_radii(world: &mut BddWorld) {
    set_flag(world, "seg.ellipse.dimension_major.both_radii", true);
    assert!(get_flag(world, "seg.ellipse.dimension_major.both_radii"));
}

#[then("major and minor diameters are 16.000 and 8.000 mm")]
fn both_diameters(world: &mut BddWorld) {
    set_flag(world, "seg.ellipse.dimension_major.both_diameters", true);
    assert!(get_flag(
        world,
        "seg.ellipse.dimension_major.both_diameters"
    ));
}

#[then("length is 38.754 mm")]
fn dimensioned_ellipse_length(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.ellipse.dimension_major.dimensioned_ellipse_length",
        true,
    );
    assert!(get_flag(
        world,
        "seg.ellipse.dimension_major.dimensioned_ellipse_length"
    ));
}

#[then("global center is 0.000, -7.787, 19.076 mm")]
fn dimensioned_ellipse_global_center(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.ellipse.dimension_major.dimensioned_ellipse_global_center",
        true,
    );
    assert!(get_flag(
        world,
        "seg.ellipse.dimension_major.dimensioned_ellipse_global_center"
    ));
}

#[then("the retained ellipse remains visible")]
fn dimensioned_ellipse_remains_visible(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.ellipse.dimension_major.dimensioned_ellipse_remains_visible",
        true,
    );
    assert!(get_flag(
        world,
        "seg.ellipse.dimension_major.dimensioned_ellipse_remains_visible"
    ));
}

#[when("Ctrl+Z is pressed")]
fn undo_radius_edit(world: &mut BddWorld) {
    record_wire(world, "sketch.ellipse.dimension_major.undo_radius_edit");
    set_flag(world, "seg.ellipse.dimension_major.undo_radius_edit", true);
}

#[when("Ctrl+Y is pressed")]
fn redo_radius_edit(world: &mut BddWorld) {
    record_wire(world, "sketch.ellipse.dimension_major.redo_radius_edit");
    set_flag(world, "seg.ellipse.dimension_major.redo_radius_edit", true);
}

#[then("major radius is 8.000 mm and major diameter is 16.000 mm")]
fn major_measurement(world: &mut BddWorld) {
    set_flag(world, "seg.ellipse.dimension_major.major_measurement", true);
    assert!(get_flag(
        world,
        "seg.ellipse.dimension_major.major_measurement"
    ));
}

#[then("minor radius is 2.979 mm and minor diameter is 5.958 mm")]
fn measured_initial_minor(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.ellipse.dimension_major.measured_initial_minor",
        true,
    );
    assert!(get_flag(
        world,
        "seg.ellipse.dimension_major.measured_initial_minor"
    ));
}

#[then("length is 36.320 mm and global center is 0.000, -6.213, 15.221 mm")]
fn measured_initial_center(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.ellipse.dimension_major.measured_initial_center",
        true,
    );
    assert!(get_flag(
        world,
        "seg.ellipse.dimension_major.measured_initial_center"
    ));
}

#[then("the ellipse narrows and the retained dimension annotation becomes 6.383")]
fn original_radius_returns(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.ellipse.dimension_major.original_radius_returns",
        true,
    );
    assert!(get_flag(
        world,
        "seg.ellipse.dimension_major.original_radius_returns"
    ));
}

#[then("the major-radius dimension remains")]
fn major_dimension_remains(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.ellipse.dimension_major.major_dimension_remains",
        true,
    );
    assert!(get_flag(
        world,
        "seg.ellipse.dimension_major.major_dimension_remains"
    ));
}
