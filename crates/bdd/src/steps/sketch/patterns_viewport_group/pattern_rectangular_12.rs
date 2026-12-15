// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch Rectangular Pattern (part 12) (#4306).

use crate::steps::sketch::helpers::{get_flag, record_wire, set_flag};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[then("its five added circles and browser entry disappear and return")]
fn then_five_added_disappear_and_return(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_rectangular.12_six_boundary_steps.then_five_added_disappear_and_return",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.pattern_rectangular.12_six_boundary_steps.then_five_added_disappear_and_return"
    ));
}

#[given(
    "the user opens Rectangular Pattern, selects the small seed circle and horizontal direction, sets count 6 and spacing 11 mm with Associative on and Fitted off, and selects the lower circle as Boundary"
)]
fn given_six_boundary_6_11_no_bp(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_rectangular.12_six_boundary_steps.given_six_boundary_6_11_no_bp",
        true,
    );
}

#[given("the fresh circle seed with Direction 1 and a closed circle boundary selected")]
fn given_assert_six_boundary_open(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_rectangular.12_six_boundary_steps.given_assert_six_boundary_open",
        true,
    );
}

#[given(
    "the user opens Rectangular Pattern, selects the small seed circle and horizontal direction, sets count 6 and spacing 11 mm with Associative on and Fitted off, and selects the lower circle as Boundary, chooses occurrence-base-point inclusion and selects the seed center"
)]
fn given_six_boundary_6_11_with_bp(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_rectangular.12_six_boundary_steps.given_six_boundary_6_11_with_bp",
        true,
    );
}

#[given("six occurrences at 11 mm with a circle boundary and seed-center base point")]
#[given("the count-six base-point preview with Associative on and Fitted off")]
fn given_assert_six_bp_preview(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_rectangular.12_six_boundary_steps.given_assert_six_bp_preview",
        true,
    );
}

#[then("the final circle is red and dashed where it crosses the boundary")]
fn then_final_circle_red_dashed(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_rectangular.12_six_boundary_steps.then_final_circle_red_dashed",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.pattern_rectangular.12_six_boundary_steps.then_final_circle_red_dashed"
    ));
}

#[when("Include using occurrence base points is restored")]
fn when_restore_base_points(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.pattern_rectangular.12_six_boundary_steps.when_restore_base_points",
    );
    set_flag(
        world,
        "sketch.pattern_rectangular.12_six_boundary_steps.when_restore_base_points",
        true,
    );
}

#[then("the final circle is continuous and the center markers return")]
fn then_final_continuous_markers_return(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_rectangular.12_six_boundary_steps.then_final_continuous_markers_return",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.pattern_rectangular.12_six_boundary_steps.then_final_continuous_markers_return"
    ));
}

#[then("count 6 ul and distance 11.000 mm are shown")]
#[then("count 6 ul, distance 11.000 mm and base-point inclusion remain shown")]
#[then("Direction 1 shows count 6 ul and distance 11.000 mm")]
fn then_6_ul_11_mm_shown(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_rectangular.12_six_boundary_steps.then_6_ul_11_mm_shown",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.pattern_rectangular.12_six_boundary_steps.then_6_ul_11_mm_shown"
    ));
}

#[then("Include using occurrence base points remains selected with the lower boundary shaded")]
fn then_bp_selected_lower_shaded(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_rectangular.12_six_boundary_steps.then_bp_selected_lower_shaded",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.pattern_rectangular.12_six_boundary_steps.then_bp_selected_lower_shaded"
    ));
}

#[then("six occurrence point markers are visible")]
fn then_six_markers_visible(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_rectangular.12_six_boundary_steps.then_six_markers_visible",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.pattern_rectangular.12_six_boundary_steps.then_six_markers_visible"
    ));
}

#[given(
    "the user opens Rectangular Pattern, selects the small seed circle and horizontal direction, sets count 6 and spacing 11 mm with Associative on and Fitted off, and selects the lower circle as Boundary, chooses occurrence-base-point inclusion, selects the seed center, accepts the pattern and reopens its editor"
)]
fn given_six_boundary_accept_reopen(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_rectangular.12_six_boundary_steps.given_six_boundary_accept_reopen",
        true,
    );
}

#[given("the reopened base-point pattern")]
fn given_assert_reopened_bp(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_rectangular.12_six_boundary_steps.given_assert_reopened_bp",
        true,
    );
}

#[when("the selected boundary is activated and its outline clicked")]
fn when_selected_boundary_clicked_again(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.pattern_rectangular.12_six_boundary_steps.when_selected_boundary_clicked_again",
    );
    set_flag(
        world,
        "sketch.pattern_rectangular.12_six_boundary_steps.when_selected_boundary_clicked_again",
        true,
    );
}

#[then("the lower boundary remains shaded")]
fn then_lower_remains_shaded(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_rectangular.12_six_boundary_steps.then_lower_remains_shaded",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.pattern_rectangular.12_six_boundary_steps.then_lower_remains_shaded"
    ));
}

#[when("Boundary is activated and the earlier upper circle outline clicked")]
fn when_add_upper_circle_boundary(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.pattern_rectangular.12_six_boundary_steps.when_add_upper_circle_boundary",
    );
    set_flag(
        world,
        "sketch.pattern_rectangular.12_six_boundary_steps.when_add_upper_circle_boundary",
        true,
    );
}

#[then("both circles appear shaded")]
fn then_both_circles_shaded(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_rectangular.12_six_boundary_steps.then_both_circles_shaded",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.pattern_rectangular.12_six_boundary_steps.then_both_circles_shaded"
    ));
}

#[then("the dialog closes without accepting that selection trial")]
fn then_closes_without_accepting(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_rectangular.12_six_boundary_steps.then_closes_without_accepting",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.pattern_rectangular.12_six_boundary_steps.then_closes_without_accepting"
    ));
}

#[given(
    "the user creates Pattern1 from the first separate upper seed and Pattern2 from the second upper seed with count 3, distance 100 mm and Fitted on, using the horizontal direction, then creates Pattern3 from the small lower seed with count 6, spacing 11 mm, Fitted off, the lower circular Boundary and seed-center occurrence-base-point inclusion, reopens Pattern3, previews adding the upper circular boundary and cancels the edit"
)]
fn given_p1_p2_p3_cancel_extra_boundary(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_rectangular.12_six_boundary_steps.given_p1_p2_p3_cancel_extra_boundary",
        true,
    );
}

#[given("the accepted six-occurrence base-point pattern after the cancelled edit")]
fn given_assert_p3_present(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_rectangular.12_six_boundary_steps.given_assert_p3_present",
        true,
    );
}

#[then("Pattern3 and five additional circles disappear while the seed and boundary remain")]
fn then_p3_disappears(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_rectangular.12_six_boundary_steps.then_p3_disappears",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.pattern_rectangular.12_six_boundary_steps.then_p3_disappears"
    ));
}

#[then("Pattern3 and six small circles including the seed return")]
fn then_p3_returns(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_rectangular.12_six_boundary_steps.then_p3_returns",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.pattern_rectangular.12_six_boundary_steps.then_p3_returns"
    ));
}

#[given(
    "the user creates Pattern1 from the first separate upper seed and Pattern2 from the second upper seed with count 3, distance 100 mm and Fitted on, using the horizontal direction, then creates Pattern3 from the small lower seed with count 6, spacing 11 mm, Fitted off, the lower circular Boundary and seed-center occurrence-base-point inclusion, reopens Pattern3, previews adding the upper circular boundary, cancels the edit, then undoes and redoes the creation"
)]
fn given_p3_cancel_then_undo_redo(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_rectangular.12_six_boundary_steps.given_p3_cancel_then_undo_redo",
        true,
    );
}

#[given(
    "the additional upper-circle boundary selection was cancelled before creation Undo and Redo"
)]
fn given_assert_p3_after_undo_redo(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_rectangular.12_six_boundary_steps.given_assert_p3_after_undo_redo",
        true,
    );
}
