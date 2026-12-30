// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Cucumber steps for `sketch/dimension-radius` part 4 (#4306).

use super::super::{measure_tool, pick::Target};
use super::{annotation, ops, round_tool};
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("a circle exists in the active sketch")]
fn circle_exists(world: &mut BddWorld) {
    expect::sketch_has(world, "circle", 1);
}

#[when("D selects its circumference and Dimension Type is opened")]
fn d_selects_circle_opens_type(world: &mut BddWorld) {
    round_tool::select(world, Target::CirclePerimeter);
    round_tool::open_types(world);
}

#[then("Diameter is checked and Radius is offered")]
fn diameter_checked_radius_offered(world: &mut BddWorld) {
    round_tool::types_offered(world, "Diameter", &["Radius"]);
}

#[then("Arc Length is not listed")]
fn arc_length_not_listed(world: &mut BddWorld) {
    expect::text_absent(world, &["Arc Length"]);
}

#[when("Radius is selected")]
fn select_radius_for_circle(world: &mut BddWorld) {
    annotation::choose_row(world, "Radius");
}

#[then("the preview becomes a radial leader rounded 16.771")]
fn preview_radial_leader_16_771(world: &mut BddWorld) {
    round_tool::preview_shown(world, "16.771");
}

#[when("placement is performed")]
fn perform_circle_placement(world: &mut BddWorld) {
    annotation::place_text(world);
}

#[then("d74 opens with 16.7706943 mm selected")]
fn d74_opens_16_7706943(world: &mut BddWorld) {
    round_tool::editor_holds(world, "d74", "16.7706943 mm");
}

#[given(
    "the user opens General Dimension, selects the circle, chooses Radius and places its preview to open the editor"
)]
fn open_circle_radius_editor(world: &mut BddWorld) {
    round_tool::place_size(world, Target::CirclePerimeter, "Radius");
}

#[given("the circle Radius editor")]
fn circle_radius_editor_open(world: &mut BddWorld) {
    round_tool::editor_holds(world, "d74", "16.7706943 mm");
}

#[when("separate keys 1 then 5 then Return are performed")]
fn keys_1_5_return(world: &mut BddWorld) {
    annotation::type_value(world, "15");
}

#[then("annotation 15 remains and the circle shrinks")]
fn annotation_15_circle_shrinks(world: &mut BddWorld) {
    round_tool::shows_size(world, "15", ("circle", 15.0));
}

#[when("the command is exited and Measure selects the circle")]
fn exit_and_measure_circle(world: &mut BddWorld) {
    round_tool::measure(world, Target::CirclePerimeter);
}

#[then("Curve Radius is 15.000 mm and Diameter is 30.000 mm")]
fn measure_circle_15_30(world: &mut BddWorld) {
    measure_tool::reports(
        world,
        &[
            "Selection 1: Curve",
            "Radius 15.000 mm",
            "Diameter 30.000 mm",
        ],
    );
}

#[then("Length is 94.248 mm and Angle is 360.00 deg")]
fn measure_circle_94_248_360(world: &mut BddWorld) {
    measure_tool::reports(world, &["Length 94.248 mm", "Angle 360.00 deg"]);
}

#[given("the user edits d74 from 16.7706943 mm to 15 mm and accepts it in this session")]
fn edit_d74_to_15_in_session(world: &mut BddWorld) {
    round_tool::change(world, "16.771", "15");
}

#[then("the larger circle and annotation 16.771 return")]
fn larger_circle_and_16_771_return(world: &mut BddWorld) {
    round_tool::shows_size(world, "16.771", ("circle", 16.770_694_3));
}

#[then("the smaller circle and annotation 15 return")]
fn smaller_circle_and_15_return(world: &mut BddWorld) {
    round_tool::shows_size(world, "15", ("circle", 15.0));
}

#[given(
    "a native part fixture contains an editable 2D sketch with a dimensioned arc and separate geometrically constrained geometry"
)]
fn open_visibility_candidate_fixture(world: &mut BddWorld) {
    super::super::pick::seed_dimensioned_arc(world);
}

#[given("geometric constraint glyphs are hidden and no sketch command is active")]
fn glyphs_hidden_and_ready(world: &mut BddWorld) {
    if world.is_sketch3d() {
        return crate::steps::sketch3d::common_steps::given_no_sketch_command_and_glyphs_hidden(
            world,
        );
    }
    ops::set_sketch_glyphs_visible(world, false);
    round_tool::leave(world);
}

#[given("the arc radius dimension is selected")]
fn select_arc_radius_dimension(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[then("geometric constraint glyphs are hidden")]
fn glyphs_are_hidden(world: &mut BddWorld) {
    if world.is_sketch3d() {
        return crate::steps::sketch3d::glyphs_are_shown(world, false);
    }
    expect::constraint_glyphs(world, false);
}

#[then("geometric constraint glyphs are shown")]
fn glyphs_are_shown(world: &mut BddWorld) {
    if world.is_sketch3d() {
        return crate::steps::sketch3d::glyphs_are_shown(world, true);
    }
    expect::constraint_glyphs(world, true);
}

#[then("no sketch object is selected")]
fn no_sketch_object_selected(world: &mut BddWorld) {
    if world.is_sketch3d() {
        return crate::steps::sketch3d::common_steps::then_sketch3d_selection_empty(world);
    }
    expect::selected(world, 0);
}

#[then("the radius dimension and arc remain visible in place")]
fn radius_and_arc_remain_in_place(world: &mut BddWorld) {
    expect::sketch_has(world, "arc", 1);
    crate::steps::sketch::assertions::assert_sketch_dimensions(world, 1);
}

#[given(
    regex = r"^a (?:writable )?copy of `fixtures/cad/dimension-radius/([a-z0-9-]+)\.opd` is open with (Sketch[0-9]+) being edited in RIGHT view$"
)]
fn open_radius_fixture(world: &mut BddWorld, fixture: String, sketch: String) {
    let path = format!("fixtures/cad/dimension-radius/{fixture}.opd");
    ops::open_fixture_on_sketch(world, &path, &sketch);
    ops::set_view_orientation(world, "RIGHT");
}
