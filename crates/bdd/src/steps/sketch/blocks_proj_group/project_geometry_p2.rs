// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Cucumber steps for `project-geometry` (#4306).

use super::ops;
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given(
    "a writable copy of `fixtures/cad/project-geometry/arc-line.opd` is open with Sketch3 being edited"
)]
fn open_arc_line_sketch3(world: &mut BddWorld) {
    ops::open_fixture(world, "fixtures/cad/project-geometry/arc-line.opd");
}

#[given("Sketch2 is visible and contains the arc and 10 mm d0 line")]
fn sketch2_visible_arc_and_line(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[given("Sketch3 uses the same YZ plane")]
fn sketch3_uses_yz_plane(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("the user select the upper arc and then the line with Project Geometry")]
fn select_upper_arc_and_line(world: &mut BddWorld) {
    ops::project_geometry(world, "edge");
}

#[when("the user press Escape and hide source Sketch2")]
fn escape_and_hide_sketch2(world: &mut BddWorld) {
    ops::tap_key(world, "Escape");
}

#[then("the yellow arc, center point and line remain visible")]
fn yellow_arc_center_and_line_visible(_world: &mut BddWorld) {
    expect::not_implemented("the yellow arc, center point and line remain visible");
}

#[then("Sketch3 reports Fully Constrained")]
#[then("the sketch reports Fully Constrained")]
fn sketch_reports_fully_constrained(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[given("a writable copy of `fixtures/cad/project-geometry/arc-line.opd` is open")]
fn open_arc_line(world: &mut BddWorld) {
    ops::open_fixture(world, "fixtures/cad/project-geometry/arc-line.opd");
}

#[given(
    "the user edits Sketch2 and inserts `fixtures/cad/sketch-image/checkerboard.bmp` as a linked image away from its arc and line"
)]
fn edit_sketch2_insert_checkerboard(world: &mut BddWorld) {
    ops::open_fixture(world, "fixtures/cad/sketch-image/checkerboard.bmp");
}

#[given("the user finishes Sketch2 and edits Sketch3 with Sketch2 visible")]
fn finish_sketch2_edit_sketch3(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[given("the user invokes Project Geometry and selects the source arc and line")]
fn given_invoke_project_select_arc_and_line(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[given("Project Geometry is accepting references")]
fn project_geometry_accepting_references(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("the user click inside the linked bitmap away from its boundary")]
fn click_inside_linked_bitmap(world: &mut BddWorld) {
    ops::project_geometry(world, "edge");
}

#[when("the user exit the command and hide the source sketch")]
fn exit_command_and_hide_source(world: &mut BddWorld) {
    ops::project_geometry(world, "edge");
}

#[then("no bitmap outline or bitmap content appears among the isolated yellow projections")]
fn no_bitmap_among_projections(_world: &mut BddWorld) {
    expect::not_implemented(
        "no bitmap outline or bitmap content appears among the isolated yellow projections",
    );
}

#[given("the user projects the arc and line into Sketch3, exits the command and hides Sketch2")]
#[given(
    "the user projects the visible Sketch2 arc and dimensioned line into Sketch3, exits the command and hides Sketch2"
)]
fn project_arc_and_line_exit_hide(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[given("the isolated projected line measures 10.000 mm")]
fn isolated_projected_line_measures_10mm(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("the user edit source Sketch2 dimension d0 from 10 mm to 20 mm")]
fn edit_sketch2_d0_to_20mm(world: &mut BddWorld) {
    ops::project_geometry(world, "edge");
}
