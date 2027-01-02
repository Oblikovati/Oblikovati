// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Cucumber steps for `project-geometry` (#4306).

use super::{image_tool, ops, projection_tool, source_sketch};
use crate::steps::expect;
use crate::steps::sketch::assertions;
use crate::steps::sketch::image_view;
use crate::steps::sketch::model_checks;
use crate::steps::sketch::pick::{self, Target};
use crate::steps::sketch::trace;
use crate::world::BddWorld;
use cucumber::{given, then, when};

/// The size that the resolution in the file gives, in centimeters.
const BITMAP_SIZE: [f64; 2] = [2.2575, 1.6931];
/// The middle of the bitmap, away from the arc and the line, in centimeters.
const BITMAP_MIDDLE: [f64; 2] = [-6.0, -6.0];

#[given(
    "a writable copy of `fixtures/cad/project-geometry/arc-line.opd` is open with Sketch3 being edited"
)]
fn open_arc_line_sketch3(world: &mut BddWorld) {
    ops::open_fixture_on_sketch(
        world,
        "fixtures/cad/project-geometry/arc-line.opd",
        "Sketch3",
    );
}

#[given("Sketch2 is visible and contains the arc and 10 mm d0 line")]
fn sketch2_visible_arc_and_line(world: &mut BddWorld) {
    model_checks::sketch_is_shown(world, "Sketch2", true);
    let rows = assertions::sketch_entities(world, ops::sketch_index_named(world, "Sketch2"));
    for kind in ["arc", "line"] {
        assert!(
            rows.iter().any(|row| row.kind == kind),
            "Sketch2 has no {kind}: {rows:?}"
        );
    }
}

#[given("Sketch3 uses the same YZ plane")]
fn sketch3_uses_yz_plane(world: &mut BddWorld) {
    model_checks::edited_sketch_is(world, "Sketch3");
    for sketch in ["Sketch2", "Sketch3"] {
        projection_tool::is_on_yz(world, sketch);
    }
}

#[when("the user select the upper arc and then the line with Project Geometry")]
fn select_upper_arc_and_line(world: &mut BddWorld) {
    projection_tool::start(world);
    projection_tool::project_curve(world, "Sketch2", "arc");
    projection_tool::project_curve(world, "Sketch2", "line");
}

#[when("the user press Escape and hide source Sketch2")]
fn escape_and_hide_sketch2(world: &mut BddWorld) {
    projection_tool::leave(world);
    projection_tool::hide(world, "Sketch2");
}

#[then("the yellow arc, center point and line remain visible")]
fn yellow_arc_center_and_line_visible(world: &mut BddWorld) {
    projection_tool::has_links(world, "arc", 1);
    projection_tool::has_links(world, "line", 1);
    projection_tool::is_yellow(world);
}

#[then("Sketch3 reports Fully Constrained")]
#[then("the sketch reports Fully Constrained")]
fn sketch_reports_fully_constrained(world: &mut BddWorld) {
    expect::dimensions_needed(world, 0);
}

#[given("a writable copy of `fixtures/cad/project-geometry/arc-line.opd` is open")]
fn open_arc_line(world: &mut BddWorld) {
    ops::open_fixture(world, "fixtures/cad/project-geometry/arc-line.opd");
}

#[given(
    "the user edits Sketch2 and inserts `fixtures/cad/sketch-image/checkerboard.bmp` as a linked image away from its arc and line"
)]
fn edit_sketch2_insert_checkerboard(world: &mut BddWorld) {
    source_sketch::open(world, "Sketch2");
    pick::look_at_area(world, BITMAP_MIDDLE, 8.0);
    image_tool::open_chooser(world);
    image_tool::choose_file(world, "checkerboard.bmp");
    image_tool::check_link(world);
    image_tool::accept_file(world);
    image_tool::waits_for_place(world);
    let [x, y] = BITMAP_MIDDLE;
    let [width, height] = BITMAP_SIZE;
    let upper_left = [x - width / 2.0, y + height / 2.0];
    pick::click(world, Target::At(upper_left));
    image_tool::end_placement(world);
    expect::browser_rows(world, &["Image1"], true);
}

#[given("the user finishes Sketch2 and edits Sketch3 with Sketch2 visible")]
fn finish_sketch2_edit_sketch3(world: &mut BddWorld) {
    source_sketch::open(world, "Sketch3");
    model_checks::sketch_is_shown(world, "Sketch2", true);
}

#[given("the user invokes Project Geometry and selects the source arc and line")]
fn given_invoke_project_select_arc_and_line(world: &mut BddWorld) {
    projection_tool::start(world);
    for kind in ["arc", "line"] {
        projection_tool::project_curve(world, "Sketch2", kind);
    }
}

#[given("Project Geometry is accepting references")]
fn project_geometry_accepting_references(world: &mut BddWorld) {
    assertions::assert_sketch_tool_active(world);
}

#[when("the user click inside the linked bitmap away from its boundary")]
fn click_inside_linked_bitmap(world: &mut BddWorld) {
    trace::note_start(world);
    pick::look_at_area(world, BITMAP_MIDDLE, 8.0);
    image_view::is_shown(world, true);
    pick::click(world, Target::At(BITMAP_MIDDLE));
    trace::is_unchanged(world);
    assertions::assert_sketch_tool_active(world);
}

#[when("the user exit the command and hide the source sketch")]
fn exit_command_and_hide_source(world: &mut BddWorld) {
    projection_tool::leave(world);
    projection_tool::hide(world, "Sketch2");
}

#[then("no bitmap outline or bitmap content appears among the isolated yellow projections")]
fn no_bitmap_among_projections(world: &mut BddWorld) {
    image_view::is_shown(world, false);
    projection_tool::is_yellow(world);
}

#[given("the user projects the arc and line into Sketch3, exits the command and hides Sketch2")]
#[given(
    "the user projects the visible Sketch2 arc and dimensioned line into Sketch3, exits the command and hides Sketch2"
)]
fn project_arc_and_line_exit_hide(world: &mut BddWorld) {
    projection_tool::isolate_arc_and_line(world);
}

#[given("the isolated projected line measures 10.000 mm")]
fn isolated_projected_line_measures_10mm(world: &mut BddWorld) {
    source_sketch::line_is_long(world, "Sketch3", 1.0);
}

#[when("the user edit source Sketch2 dimension d0 from 10 mm to 20 mm")]
fn edit_sketch2_d0_to_20mm(world: &mut BddWorld) {
    source_sketch::set_dimension(world, "Sketch2", ["10", "20"]);
}
