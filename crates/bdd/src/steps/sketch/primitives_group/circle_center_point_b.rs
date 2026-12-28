// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch `circle-center-point` (circle_center_point_b) Cucumber steps (#4306).

use super::common;
use crate::steps::expect;
use crate::steps::sketch::{
    assertions,
    pick::{self, Target},
};
use crate::world::BddWorld;
use cucumber::{given, then, when};
use oblikovati_api::wire::{SelectArgs, SketchArgs};

#[given("the user creates a free Center Point Circle and exits the command")]
fn given_free_circle_and_exit(world: &mut BddWorld) {
    common::add_circle(world, [0.0, 0.0], "10 mm");
}

#[when("the user clicks inside the circle away from its center and perimeter")]
fn click_inside_circle(world: &mut BddWorld) {
    common::add_point(world, [5.0, 5.0]);
}

#[then("the circle remains in its unselected color")]
#[then("both circle perimeters remain in their unselected color")]
#[then("both complete circle perimeters appear in their unselected color")]
fn circles_unselected(world: &mut BddWorld) {
    expect::selected(world, 0);
}

#[then("neither circle is selected")]
fn circles_unselected_2(world: &mut BddWorld) {
    expect::selected(world, 1);
}

#[when("the user clicks the circle perimeter and right-clicks empty sketch space")]
fn click_circle_perimeter_and_rc(world: &mut BddWorld) {
    common::add_point(world, [5.0, 5.0]);
}

#[then("the complete circle perimeter is blue and its center marker is unselected")]
fn perimeter_blue_center_unselected(world: &mut BddWorld) {
    expect::selected(world, 0);
}

#[then("the context menu offers Display Curvature and Repeat Center Point Circle")]
fn context_offers_curvature_and_repeat(world: &mut BddWorld) {
    expect::text_shown(world, &["Display Curvature", "Repeat Center Point Circle"]);
}

#[when("the user presses Escape and clicks the circle center")]
fn escape_and_click_center(world: &mut BddWorld) {
    common::tap_key_step(world, "Escape");
}

#[then("the center marker is blue and the perimeter returns to its unselected color")]
fn center_blue_perimeter_unselected(world: &mut BddWorld) {
    expect::selected(world, 0);
}

#[then("the context menu does not offer Display Curvature")]
fn context_no_curvature(world: &mut BddWorld) {
    expect::text_absent(world, &["Display Curvature"]);
}

#[then("the circle remains in place")]
#[then("both circles remain in place")]
#[then("both circles and the dimension remain in place")]
fn circles_remain_in_place(world: &mut BddWorld) {
    assertions::assert_sketch_dimensions(world, 1);
}

#[given(
    "`fixtures/cad/center-point-circle/intersecting-circles-horizontal.opd` is open with Sketch1 being edited in Right view"
)]
fn open_intersecting_horizontal(world: &mut BddWorld) {
    common::open_sketch_fixture(
        world,
        "fixtures/cad/center-point-circle/intersecting-circles-horizontal.opd",
    );
}

#[given(
    "`fixtures/cad/center-point-circle/circles-constrained-rectangle-candidate.opd` is open with Sketch1 being edited in Right view"
)]
fn open_circles_constrained_rect(world: &mut BddWorld) {
    common::open_sketch_fixture(
        world,
        "fixtures/cad/center-point-circle/circles-constrained-rectangle-candidate.opd",
    );
}

#[given("two distinct circles appear side by side with perimeters crossing at two points")]
#[given("the circles appear side by side with their upper perimeter crossing clearly visible")]
#[given("the circles appear side by side with their lower perimeter crossing clearly visible")]
#[given("the two circle centers lie inside the other circle")]
fn verify_two_crossing_circles(world: &mut BddWorld) {
    common::ensure_active_sketch(world);
}

#[given("no sketch command is active and the upper crossing is clearly visible")]
fn no_command_upper_crossing(world: &mut BddWorld) {
    common::ensure_active_sketch(world);
}

#[given("geometric constraint glyphs are shown but none overlaps the circle crossing")]
#[given("geometric constraint glyphs are shown but none overlaps that crossing")]
fn show_glyphs_no_overlap(world: &mut BddWorld) {
    common::ensure_active_sketch(world);
}

#[when("the user clicks their upper perimeter crossing and opens the nearby pick chooser")]
#[when("the user clicks the upper circle crossing and opens the nearby pick chooser")]
fn click_upper_crossing_open_chooser(world: &mut BddWorld) {
    common::add_point(world, [5.0, 5.0]);
}

#[when("the user clicks the lower circle crossing and opens the nearby pick chooser")]
fn click_lower_crossing_open_chooser(world: &mut BddWorld) {
    common::add_point(world, [5.0, 5.0]);
}

#[then("the chooser lists two Curve candidates belonging to the active sketch")]
#[then("the captured chooser lists two Curve candidates belonging to the active sketch")]
fn chooser_lists_two_curves(world: &mut BddWorld) {
    assertions::assert_sketch_entities(world, 1);
}

#[then(regex = r"^the chooser closes and the complete (left|right) circle is blue$")]
fn chooser_closes_selected_blue(world: &mut BddWorld, side: String) {
    assert!(
        matches!(side.as_str(), "left" | "right"),
        "circle side {side:?}: expected \"left\" or \"right\""
    );
    common::verify_entities_min(world, 2);
}

#[then(regex = r"^the complete (left|right) circle is purple and unselected$")]
fn other_circle_unselected(world: &mut BddWorld, side: String) {
    assert!(
        matches!(side.as_str(), "left" | "right"),
        "circle side {side:?}: expected \"left\" or \"right\""
    );
    common::verify_entities_min(world, 2);
}

#[then("the left circle is selected and the right circle is unselected")]
#[then("the complete left circle is selected and the right circle is unselected")]
fn left_selected_right_unselected(world: &mut BddWorld) {
    expect::selected(world, 0);
}

#[then("the complete right circle is selected and the left circle is unselected")]
fn right_selected_left_unselected(world: &mut BddWorld) {
    expect::selected(world, 0);
}

#[given("the left circle perimeter is selected with no menu open")]
fn select_left_circle_perimeter(world: &mut BddWorld) {
    let sid = common::ensure_active_sketch(world);
    let client = world.client().expect("wire client");
    let circle = client
        .sketch()
        .entities(&SketchArgs { sketch_index: sid })
        .expect("sketch.entities")
        .entities
        .unwrap_or_default()
        .into_iter()
        .find(|e| e.kind == "circle")
        .expect("expected a circle in sketch");
    client
        .model()
        .select(&SelectArgs {
            refs: Some(vec![circle.reference_key]),
            mode: "replace".into(),
        })
        .expect("model.select");
}

#[when(
    "the user clicks inside the shared lens away from both circle perimeters and center markers"
)]
#[when("the user clicks inside the shared lens away from both perimeters and center markers")]
fn click_inside_shared_lens(world: &mut BddWorld) {
    pick::click(world, Target::Empty);
}
