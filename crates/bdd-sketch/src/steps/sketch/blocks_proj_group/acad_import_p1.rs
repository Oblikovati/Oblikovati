// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Cucumber steps for `acad-import` (#4306, #4430).

use super::{acad_import_shapes as acad, drawing_tool as tool, ops};
use crate::{steps::expect, world::BddWorld};
use cucumber::{given, when};
use oblikovati_api::wire::SketchArgs;

#[given(
    "The MCAD Software has `fixtures/cad/empty-planar-sketch-right.opd` open with its YZ sketch being edited"
)]
fn given_empty_yz_sketch(world: &mut BddWorld) {
    ops::open_fixture(world, "fixtures/cad/empty-planar-sketch-right.opd");
    let idx = ops::active_sketch_index(world);
    let plane = world
        .client()
        .expect("wire client")
        .sketch()
        .get(&SketchArgs { sketch_index: idx })
        .expect("sketch.get")
        .plane;
    assert!(
        plane.to_ascii_uppercase().contains("YZ"),
        "sketch plane {plane:?}: expected YZ"
    );
}

#[given(
    "`fixtures/cad/acad-import/drw/a.dxf` contains a 20 by 10 millimetre rectangle and a separate 3 millimetre radius circle"
)]
fn given_dxf_fixture_verified(world: &mut BddWorld) {
    acad::verify_dxf_fixture(world);
}

#[given(
    "The MCAD Software has `fixtures/cad/acad-import/slot-five-dof.opd` open with Sketch1 being edited and 5 dimensions needed"
)]
fn given_slot_five_dof_sketch(world: &mut BddWorld) {
    ops::open_fixture_on_sketch(
        world,
        "fixtures/cad/acad-import/slot-five-dof.opd",
        "Sketch1",
    );
    ops::verify_dof_queried(world, Some(5));
}

#[given(
    "the user imports `fixtures/cad/acad-import/drw/a.dxf` with Specify Units mm, Constrain End Points and Apply geometric constraints enabled"
)]
fn given_user_imports_with_constraints(world: &mut BddWorld) {
    tool::select_drawing(world);
    tool::specify_millimeters(world);
    tool::constrain(world);
    tool::finish(world);
}

#[given("the user shows constraint glyphs and opens Measure on the imported geometry")]
fn given_user_shows_glyphs_and_opens_measure(world: &mut BddWorld) {
    tool::show_marks(world);
    tool::measure_sides(world);
    tool::sides_are_measured(world);
}

#[when("I import the drawing with Specify Units set to mm and conversion options unchecked")]
fn when_import_with_specify_mm_unchecked(world: &mut BddWorld) {
    tool::import_plain(world);
}

#[when("I measure their geometry")]
fn when_measure_their_geometry(world: &mut BddWorld) {
    tool::measure_sides(world);
}

#[when("I select `fixtures/cad/acad-import/drw/a.dxf` through the drawing import command")]
fn when_select_dxf_through_command(world: &mut BddWorld) {
    tool::select_drawing(world);
}

#[when("I choose Specify Units")]
fn when_choose_specify_units(world: &mut BddWorld) {
    ops::click_ui(world, tool::SPECIFY);
    expect::radio_chosen(world, tool::SPECIFY);
}

#[when("I enable Constrain End Points")]
fn when_enable_constrain_end_points(world: &mut BddWorld) {
    expect::widget_checked(world, &[tool::JOIN], false);
    ops::click_ui(world, tool::JOIN);
}

#[when("I disable Constrain End Points")]
fn when_disable_constrain_end_points(world: &mut BddWorld) {
    expect::widget_checked(world, &[tool::JOIN], true);
    ops::click_ui(world, tool::JOIN);
}

#[when("I open drawing import and cancel the file-selection dialog")]
fn when_open_and_cancel_file_picker(world: &mut BddWorld) {
    tool::open_chooser(world);
    tool::cancel(world);
}

#[when("I import `fixtures/cad/acad-import/drw/a.dxf` with conversion options unchecked")]
fn when_import_dxf_unchecked(world: &mut BddWorld) {
    tool::import_plain(world);
}

#[when("I undo the import")]
fn when_undo_import(world: &mut BddWorld) {
    ops::undo(world);
}

#[when("I redo the import")]
fn when_redo_import(world: &mut BddWorld) {
    ops::redo(world);
}

#[when(
    "I select `fixtures/cad/acad-import/drw/a.dxf` and check Constrain End Points and Apply geometric constraints"
)]
fn when_select_and_check_constraints(world: &mut BddWorld) {
    tool::select_drawing(world);
    tool::constrain(world);
}

#[when("I cancel the destination-options dialog")]
fn when_cancel_destination_options(world: &mut BddWorld) {
    tool::cancel(world);
}

#[when("I reopen drawing import and select the same file")]
fn when_reopen_and_select_same_file(world: &mut BddWorld) {
    tool::select_drawing(world);
}
