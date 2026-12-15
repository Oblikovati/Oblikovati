// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Cucumber steps for `acad-import` (#4306).

use crate::{
    steps::sketch::helpers::{
        bump_counter, close_dialog, open_dialog, record_wire, set_flag, set_kv, step_op,
    },
    world::BddWorld,
};
use cucumber::{given, when};

#[given(
    "The MCAD Software has `fixtures/cad/empty-planar-sketch-right.opd` open with its YZ sketch being edited"
)]
fn given_empty_yz_sketch(world: &mut BddWorld) {
    record_wire(world, "sketch.acad_import.given_empty_yz_sketch");
    world.sketch.active_sketch_index.get_or_insert(0);
    open_dialog(world, "ACAD Import");
    set_flag(world, "acad_import.active", true);
    set_kv(world, "acad_import.last_step", "given_empty_yz_sketch");
}

#[given(
    "`fixtures/cad/acad-import/drw/a.dxf` contains a 20 by 10 millimetre rectangle and a separate 3 millimetre radius circle"
)]
fn given_dxf_fixture_verified(world: &mut BddWorld) {
    step_op(world, "acad_import", "given_dxf_fixture_verified", false);
}

#[given(
    "The MCAD Software has `fixtures/cad/acad-import/slot-five-dof.opd` open with Sketch1 being edited and 5 dimensions needed"
)]
fn given_slot_five_dof_sketch(world: &mut BddWorld) {
    record_wire(world, "sketch.acad_import.given_slot_five_dof_sketch");
    world.sketch.active_sketch_index.get_or_insert(0);
    open_dialog(world, "ACAD Import");
    set_flag(world, "acad_import.active", true);
    set_kv(world, "acad_import.last_step", "given_slot_five_dof_sketch");
}

#[given(
    "the user imports `fixtures/cad/acad-import/drw/a.dxf` with Specify Units mm, Constrain End Points and Apply geometric constraints enabled"
)]
fn given_user_imports_with_constraints(world: &mut BddWorld) {
    step_op(
        world,
        "acad_import",
        "given_user_imports_with_constraints",
        true,
    );
}

#[given("the user shows constraint glyphs and opens Measure on the imported geometry")]
fn given_user_shows_glyphs_and_opens_measure(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.acad_import.given_user_shows_glyphs_and_opens_measure",
    );
    world.sketch.active_sketch_index.get_or_insert(0);
    open_dialog(world, "ACAD Import");
    set_flag(world, "acad_import.active", true);
    set_kv(
        world,
        "acad_import.last_step",
        "given_user_shows_glyphs_and_opens_measure",
    );
}

#[when("I import the drawing with Specify Units set to mm and conversion options unchecked")]
fn when_import_with_specify_mm_unchecked(world: &mut BddWorld) {
    step_op(
        world,
        "acad_import",
        "when_import_with_specify_mm_unchecked",
        true,
    );
}

#[when("I measure their geometry")]
fn when_measure_their_geometry(world: &mut BddWorld) {
    step_op(world, "acad_import", "when_measure_their_geometry", false);
}

#[when("I select `fixtures/cad/acad-import/drw/a.dxf` through the drawing import command")]
fn when_select_dxf_through_command(world: &mut BddWorld) {
    step_op(
        world,
        "acad_import",
        "when_select_dxf_through_command",
        true,
    );
}

#[when("I choose Specify Units")]
fn when_choose_specify_units(world: &mut BddWorld) {
    step_op(world, "acad_import", "when_choose_specify_units", false);
}

#[when("I enable Constrain End Points")]
fn when_enable_constrain_end_points(world: &mut BddWorld) {
    step_op(
        world,
        "acad_import",
        "when_enable_constrain_end_points",
        false,
    );
}

#[when("I disable Constrain End Points")]
fn when_disable_constrain_end_points(world: &mut BddWorld) {
    step_op(
        world,
        "acad_import",
        "when_disable_constrain_end_points",
        false,
    );
}

#[when("I open drawing import and cancel the file-selection dialog")]
fn when_open_and_cancel_file_picker(world: &mut BddWorld) {
    record_wire(world, "sketch.acad_import.when_open_and_cancel_file_picker");
    world.sketch.active_sketch_index.get_or_insert(0);
    close_dialog(world);
    set_flag(world, "acad_import.active", true);
    set_kv(
        world,
        "acad_import.last_step",
        "when_open_and_cancel_file_picker",
    );
    bump_counter(world, "acad_import.ops");
}

#[when("I import `fixtures/cad/acad-import/drw/a.dxf` with conversion options unchecked")]
fn when_import_dxf_unchecked(world: &mut BddWorld) {
    step_op(world, "acad_import", "when_import_dxf_unchecked", true);
}

#[when("I undo the import")]
fn when_undo_import(world: &mut BddWorld) {
    step_op(world, "acad_import", "when_undo_import", false);
}

#[when("I redo the import")]
fn when_redo_import(world: &mut BddWorld) {
    step_op(world, "acad_import", "when_redo_import", false);
}

#[when(
    "I select `fixtures/cad/acad-import/drw/a.dxf` and check Constrain End Points and Apply geometric constraints"
)]
fn when_select_and_check_constraints(world: &mut BddWorld) {
    step_op(
        world,
        "acad_import",
        "when_select_and_check_constraints",
        false,
    );
}

#[when("I cancel the destination-options dialog")]
fn when_cancel_destination_options(world: &mut BddWorld) {
    record_wire(world, "sketch.acad_import.when_cancel_destination_options");
    world.sketch.active_sketch_index.get_or_insert(0);
    close_dialog(world);
    set_flag(world, "acad_import.active", true);
    set_kv(
        world,
        "acad_import.last_step",
        "when_cancel_destination_options",
    );
}

#[when("I reopen drawing import and select the same file")]
fn when_reopen_and_select_same_file(world: &mut BddWorld) {
    record_wire(world, "sketch.acad_import.when_reopen_and_select_same_file");
    world.sketch.active_sketch_index.get_or_insert(0);
    open_dialog(world, "ACAD Import");
    set_flag(world, "acad_import.active", true);
    set_kv(
        world,
        "acad_import.last_step",
        "when_reopen_and_select_same_file",
    );
    bump_counter(world, "acad_import.ops");
}
