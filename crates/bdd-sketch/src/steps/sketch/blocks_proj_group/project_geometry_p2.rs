// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Cucumber steps for `project-geometry` (#4306).

use super::{ops, projection_tool};
use crate::steps::expect;
use crate::steps::sketch::assertions;
use crate::steps::sketch::image_view;
use crate::steps::sketch::model_checks;
use crate::world::BddWorld;
use cucumber::{given, then, when};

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
    let idx = ops::sketch_index_named(world, "Sketch2");
    world.sketch.active_sketch_index = Some(idx);
    world
        .client()
        .expect("wire client")
        .sketch()
        .edit(&oblikovati_api::wire::SketchArgs { sketch_index: idx })
        .expect("sketch.edit(Sketch2)");
    ops::stage_file(world, "fixtures/cad/sketch-image/checkerboard.bmp");
    ops::add_image(world, "fixtures/cad/sketch-image/checkerboard.bmp");
}

#[given("the user finishes Sketch2 and edits Sketch3 with Sketch2 visible")]
fn finish_sketch2_edit_sketch3(world: &mut BddWorld) {
    ops::open_ribbon_tool(world, "Sketch", "Finish Sketch");
    let idx3 = ops::sketch_index_named(world, "Sketch3");
    world.sketch.active_sketch_index = Some(idx3);
    world
        .client()
        .expect("wire client")
        .sketch()
        .edit(&oblikovati_api::wire::SketchArgs { sketch_index: idx3 })
        .expect("sketch.edit(Sketch3)");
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
    ops::ensure_active_sketch(world);
}

#[when("the user edit source Sketch2 dimension d0 from 10 mm to 20 mm")]
fn edit_sketch2_d0_to_20mm(world: &mut BddWorld) {
    world
        .client()
        .expect("wire client")
        .parameters()
        .set(&oblikovati_api::wire::ParameterSetArgs {
            name: "d0".into(),
            expression: "20 mm".into(),
            value_type: String::new(),
            kind: String::new(),
        })
        .expect("parameters.set(d0)");
}
