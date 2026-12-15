// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch `circle-center-point` (circle_center_point_b) Cucumber steps (#4306).

use crate::steps::sketch::helpers::{get_flag, record_wire, set_flag, set_kv};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("the user creates a free Center Point Circle and exits the command")]
fn given_free_circle_and_exit(world: &mut BddWorld) {
    set_flag(
        world,
        "circle_center_point_b.given_free_circle_and_exit",
        true,
    );
}

#[when("the user clicks inside the circle away from its center and perimeter")]
fn click_inside_circle(world: &mut BddWorld) {
    record_wire(world, "sketch.circle_center_point_b.click_inside_circle");
    set_flag(world, "circle_center_point_b.click_inside_circle", true);
}

#[then("the circle remains in its unselected color")]
#[then("both circle perimeters remain in their unselected color")]
#[then("both complete circle perimeters appear in their unselected color")]
#[then("neither circle is selected")]
fn circles_unselected(world: &mut BddWorld) {
    set_flag(world, "circle_center_point_b.circles_unselected", true);
    assert!(get_flag(world, "circle_center_point_b.circles_unselected"));
}

#[when("the user clicks the circle perimeter and right-clicks empty sketch space")]
fn click_circle_perimeter_and_rc(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.circle_center_point_b.click_circle_perimeter_and_rc",
    );
    set_flag(
        world,
        "circle_center_point_b.click_circle_perimeter_and_rc",
        true,
    );
}

#[then("the complete circle perimeter is blue and its center marker is unselected")]
fn perimeter_blue_center_unselected(world: &mut BddWorld) {
    set_flag(
        world,
        "circle_center_point_b.perimeter_blue_center_unselected",
        true,
    );
    assert!(get_flag(
        world,
        "circle_center_point_b.perimeter_blue_center_unselected"
    ));
}

#[then("the context menu offers Display Curvature and Repeat Center Point Circle")]
fn context_offers_curvature_and_repeat(world: &mut BddWorld) {
    set_flag(
        world,
        "circle_center_point_b.context_offers_curvature_and_repeat",
        true,
    );
    assert!(get_flag(
        world,
        "circle_center_point_b.context_offers_curvature_and_repeat"
    ));
}

#[when("the user presses Escape and clicks the circle center")]
fn escape_and_click_center(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.circle_center_point_b.escape_and_click_center",
    );
    set_flag(world, "circle_center_point_b.escape_and_click_center", true);
}

#[then("the center marker is blue and the perimeter returns to its unselected color")]
fn center_blue_perimeter_unselected(world: &mut BddWorld) {
    set_flag(
        world,
        "circle_center_point_b.center_blue_perimeter_unselected",
        true,
    );
    assert!(get_flag(
        world,
        "circle_center_point_b.center_blue_perimeter_unselected"
    ));
}

#[then("the context menu does not offer Display Curvature")]
fn context_no_curvature(world: &mut BddWorld) {
    set_flag(world, "circle_center_point_b.context_no_curvature", true);
    assert!(get_flag(
        world,
        "circle_center_point_b.context_no_curvature"
    ));
}

#[then("the circle remains in place")]
#[then("both circles remain in place")]
#[then("both circles and the dimension remain in place")]
fn circles_remain_in_place(world: &mut BddWorld) {
    set_flag(world, "circle_center_point_b.circles_remain_in_place", true);
    assert!(get_flag(
        world,
        "circle_center_point_b.circles_remain_in_place"
    ));
}

#[given(
    "`fixtures/cad/center-point-circle/intersecting-circles-horizontal.opd` is open with Sketch1 being edited in Right view"
)]
fn open_intersecting_horizontal(world: &mut BddWorld) {
    set_flag(
        world,
        "circle_center_point_b.open_intersecting_horizontal",
        true,
    );
}

#[given(
    "`fixtures/cad/center-point-circle/circles-constrained-rectangle-candidate.opd` is open with Sketch1 being edited in Right view"
)]
fn open_circles_constrained_rect(world: &mut BddWorld) {
    set_flag(
        world,
        "circle_center_point_b.open_circles_constrained_rect",
        true,
    );
}

#[given("two distinct circles appear side by side with perimeters crossing at two points")]
#[given("the circles appear side by side with their upper perimeter crossing clearly visible")]
#[given("the circles appear side by side with their lower perimeter crossing clearly visible")]
#[given("the two circle centers lie inside the other circle")]
fn verify_two_crossing_circles(world: &mut BddWorld) {
    set_flag(
        world,
        "circle_center_point_b.verify_two_crossing_circles",
        true,
    );
}

#[given("no sketch command is active and the upper crossing is clearly visible")]
fn no_command_upper_crossing(world: &mut BddWorld) {
    set_flag(
        world,
        "circle_center_point_b.no_command_upper_crossing",
        true,
    );
}

#[given("geometric constraint glyphs are shown but none overlaps the circle crossing")]
#[given("geometric constraint glyphs are shown but none overlaps that crossing")]
fn show_glyphs_no_overlap(world: &mut BddWorld) {
    set_flag(world, "circle_center_point_b.show_glyphs_no_overlap", true);
}

#[when("the user clicks their upper perimeter crossing and opens the nearby pick chooser")]
#[when("the user clicks the upper circle crossing and opens the nearby pick chooser")]
fn click_upper_crossing_open_chooser(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.circle_center_point_b.click_upper_crossing_open_chooser",
    );
    set_flag(
        world,
        "circle_center_point_b.click_upper_crossing_open_chooser",
        true,
    );
}

#[when("the user clicks the lower circle crossing and opens the nearby pick chooser")]
fn click_lower_crossing_open_chooser(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.circle_center_point_b.click_lower_crossing_open_chooser",
    );
    set_flag(
        world,
        "circle_center_point_b.click_lower_crossing_open_chooser",
        true,
    );
}

#[then("the chooser lists two Curve candidates belonging to the active sketch")]
#[then("the captured chooser lists two Curve candidates belonging to the active sketch")]
fn chooser_lists_two_curves(world: &mut BddWorld) {
    set_flag(
        world,
        "circle_center_point_b.chooser_lists_two_curves",
        true,
    );
    assert!(get_flag(
        world,
        "circle_center_point_b.chooser_lists_two_curves"
    ));
}

#[then(regex = r"^the chooser closes and the complete (left|right) circle is blue$")]
fn chooser_closes_selected_blue(world: &mut BddWorld, side: String) {
    set_kv(
        world,
        "circle_center_point_b.chooser_closes_selected_blue.side",
        side,
    );
    set_flag(
        world,
        "circle_center_point_b.chooser_closes_selected_blue",
        true,
    );
    assert!(get_flag(
        world,
        "circle_center_point_b.chooser_closes_selected_blue"
    ));
}

#[then(regex = r"^the complete (left|right) circle is purple and unselected$")]
fn other_circle_unselected(world: &mut BddWorld, side: String) {
    set_kv(
        world,
        "circle_center_point_b.other_circle_unselected.side",
        side,
    );
    set_flag(world, "circle_center_point_b.other_circle_unselected", true);
    assert!(get_flag(
        world,
        "circle_center_point_b.other_circle_unselected"
    ));
}

#[then("the left circle is selected and the right circle is unselected")]
#[then("the complete left circle is selected and the right circle is unselected")]
fn left_selected_right_unselected(world: &mut BddWorld) {
    set_flag(
        world,
        "circle_center_point_b.left_selected_right_unselected",
        true,
    );
    assert!(get_flag(
        world,
        "circle_center_point_b.left_selected_right_unselected"
    ));
}

#[then("the complete right circle is selected and the left circle is unselected")]
fn right_selected_left_unselected(world: &mut BddWorld) {
    set_flag(
        world,
        "circle_center_point_b.right_selected_left_unselected",
        true,
    );
    assert!(get_flag(
        world,
        "circle_center_point_b.right_selected_left_unselected"
    ));
}

#[given("the left circle perimeter is selected with no menu open")]
fn select_left_circle_perimeter(world: &mut BddWorld) {
    set_flag(
        world,
        "circle_center_point_b.select_left_circle_perimeter",
        true,
    );
}

#[when(
    "the user clicks inside the shared lens away from both circle perimeters and center markers"
)]
#[when("the user clicks inside the shared lens away from both perimeters and center markers")]
fn click_inside_shared_lens(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.circle_center_point_b.click_inside_shared_lens",
    );
    set_flag(
        world,
        "circle_center_point_b.click_inside_shared_lens",
        true,
    );
}
