// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Cucumber steps for `acad-import` (#4306).

use super::{acad_import_shapes as acad, ops};
use crate::world::BddWorld;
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
fn given_user_imports_with_constraints(_world: &mut BddWorld) {
    acad::import_ui_gap("import with Constrain End Points and Apply geometric constraints");
}

#[given("the user shows constraint glyphs and opens Measure on the imported geometry")]
fn given_user_shows_glyphs_and_opens_measure(world: &mut BddWorld) {
    ops::set_sketch_glyphs_visible(world, true);
    acad::assert_shapes_present(world);
}

#[when("I import the drawing with Specify Units set to mm and conversion options unchecked")]
fn when_import_with_specify_mm_unchecked(world: &mut BddWorld) {
    acad::import_fixture_dxf(world);
}

#[when("I measure their geometry")]
fn when_measure_their_geometry(world: &mut BddWorld) {
    acad::assert_shapes_present(world);
}

#[when("I select `fixtures/cad/acad-import/drw/a.dxf` through the drawing import command")]
fn when_select_dxf_through_command(_world: &mut BddWorld) {
    acad::import_ui_gap("select a.dxf through the drawing import command");
}

#[when("I choose Specify Units")]
fn when_choose_specify_units(world: &mut BddWorld) {
    ops::click_ui(world, "Specify Units");
}

#[when("I enable Constrain End Points")]
fn when_enable_constrain_end_points(world: &mut BddWorld) {
    ops::assert_widget_checked(world, "Constrain End Points", false);
    ops::click_ui(world, "Constrain End Points");
}

#[when("I disable Constrain End Points")]
fn when_disable_constrain_end_points(world: &mut BddWorld) {
    ops::assert_widget_checked(world, "Constrain End Points", true);
    ops::click_ui(world, "Constrain End Points");
}

#[when("I open drawing import and cancel the file-selection dialog")]
fn when_open_and_cancel_file_picker(_world: &mut BddWorld) {
    acad::import_ui_gap("open drawing import and cancel the file-selection dialog");
}

#[when("I import `fixtures/cad/acad-import/drw/a.dxf` with conversion options unchecked")]
fn when_import_dxf_unchecked(world: &mut BddWorld) {
    acad::import_fixture_dxf(world);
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
fn when_select_and_check_constraints(_world: &mut BddWorld) {
    acad::import_ui_gap("select a.dxf and check the constraint conversion options");
}

#[when("I cancel the destination-options dialog")]
fn when_cancel_destination_options(world: &mut BddWorld) {
    ops::click_ui(world, "Cancel");
}

#[when("I reopen drawing import and select the same file")]
fn when_reopen_and_select_same_file(_world: &mut BddWorld) {
    acad::import_ui_gap("reopen drawing import and select the same file");
}
