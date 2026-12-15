// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Application / Shell Cucumber steps for `viewport_orientation_04` (#4307).

use crate::steps::shell::helpers::{step_check, step_op};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[when("the pointer leaves the orientation control")]
fn when_hover_leave(world: &mut BddWorld) {
    step_op(world, "viewport_orientation", "hover.leave");
}

#[then("the hover highlight clears")]
#[then("the whole edge highlight clears")]
#[then("the whole corner highlight clears")]
fn then_hover_highlight_clears(world: &mut BddWorld) {
    step_check(world, "viewport_orientation", "hover.highlight_clears");
}

#[given("a Part or Assembly 3D document is active in the MCAD Software")]
fn given_hud_contract_part_and_assembly_ready(world: &mut BddWorld) {
    step_op(
        world,
        "viewport_orientation",
        "hud_contract.part_and_assembly_ready",
    );
}

#[when("the pointer is away from the orientation control")]
fn when_hud_contract_leave_cube(world: &mut BddWorld) {
    step_op(world, "viewport_orientation", "hud_contract.leave_cube");
}

#[then(
    "the ViewCube composites transparently over the 3D canvas without an opaque rectangular cutout"
)]
fn then_hud_contract_transparent_cube_margin(world: &mut BddWorld) {
    step_check(
        world,
        "viewport_orientation",
        "hud_contract.transparent_cube_margin",
    );
}

#[then(
    "surrounding controls fade out while the Navigation Bar and lower-left XYZ axis triad remain visible"
)]
fn then_hud_contract_chrome_fades(world: &mut BddWorld) {
    step_check(world, "viewport_orientation", "hud_contract.chrome_fades");
}

#[when("the pointer hovers over the ViewCube")]
fn when_hud_contract_hover_cube(world: &mut BddWorld) {
    step_op(world, "viewport_orientation", "hud_contract.hover_cube");
}

#[then(
    "the Home control, cardinal triangles, curved 90-degree roll arcs, and context-menu chevron appear"
)]
fn then_hud_contract_reveal_controls(world: &mut BddWorld) {
    step_check(
        world,
        "viewport_orientation",
        "hud_contract.reveal_controls",
    );
}

#[then(
    "face labels remain crisp, perspective-aligned to their 3D cube faces, and legible in both Dark and Light themes"
)]
fn then_hud_contract_labels_follow_faces_in_b(world: &mut BddWorld) {
    step_check(
        world,
        "viewport_orientation",
        "hud_contract.labels_follow_faces_in_both_themes",
    );
}

#[given("a Part document with a visible solid and active dimensions is open")]
fn given_hud_contract_part_with_solid_and_dime(world: &mut BddWorld) {
    step_op(
        world,
        "viewport_orientation",
        "hud_contract.part_with_solid_and_dimensions",
    );
}

#[then(
    "Navigation Bar flyout triggers integrate cleanly inside their parent buttons rather than occupying standalone chevron rows"
)]
fn then_hud_contract_nav_bar_flyouts_integrat(world: &mut BddWorld) {
    step_check(
        world,
        "viewport_orientation",
        "hud_contract.nav_bar_flyouts_integrated",
    );
}

#[then("selected 3D model edges highlight in Crisp Teal rather than UI-focus Indigo-Violet")]
fn then_hud_contract_selected_edges_crisp_tea(world: &mut BddWorld) {
    step_check(
        world,
        "viewport_orientation",
        "hud_contract.selected_edges_crisp_teal",
    );
}

#[then("adjacent 3D dimension labels stay clear of perpendicular witness lines")]
fn then_hud_contract_dimension_labels_clear_w(world: &mut BddWorld) {
    step_check(
        world,
        "viewport_orientation",
        "hud_contract.dimension_labels_clear_witness_lines",
    );
}

#[then(
    "live feature manipulator readouts render inside semi-opaque bordered contrast capsules legible on both Dark and Light viewports"
)]
fn then_hud_contract_manipulator_readouts_leg(world: &mut BddWorld) {
    step_check(
        world,
        "viewport_orientation",
        "hud_contract.manipulator_readouts_legible_both_themes",
    );
}

#[then(
    "auto-fit framing keeps 3D geometry clear of the 124px right-edge ViewCube and Navigation Bar safe zone"
)]
fn then_hud_contract_auto_fit_respects_hud_sa(world: &mut BddWorld) {
    step_check(
        world,
        "viewport_orientation",
        "hud_contract.auto_fit_respects_hud_safe_zone",
    );
}

#[given("a part containing a rectangular block is active in the MCAD Software")]
#[given("a rectangular block is active in the MCAD Software")]
fn given_navigation_given_block(world: &mut BddWorld) {
    step_op(world, "viewport_orientation", "navigation.given_block");
}

#[given("its home view shows the block isometrically")]
fn given_navigation_home_iso(world: &mut BddWorld) {
    step_op(world, "viewport_orientation", "navigation.home_iso");
}

#[given("the viewport orientation control is visible")]
#[given("the orientation control is visible in the viewport")]
fn given_navigation_control_visible(world: &mut BddWorld) {
    step_op(world, "viewport_orientation", "navigation.control_visible");
}

#[when("I select the Top face of the orientation control")]
#[when("the user selects the Top face of the orientation control")]
fn when_navigation_select_top(world: &mut BddWorld) {
    step_op(world, "viewport_orientation", "navigation.select_top");
}

#[then("the viewport shows the top of the block face-on as a rectangle")]
fn then_navigation_top_face_on(world: &mut BddWorld) {
    step_check(world, "viewport_orientation", "navigation.top_face_on");
}

#[then("the orientation control displays Top")]
fn then_navigation_displays_top(world: &mut BddWorld) {
    step_check(world, "viewport_orientation", "navigation.displays_top");
}

#[then("the same part and model browser remain active")]
fn then_navigation_same_part(world: &mut BddWorld) {
    step_check(world, "viewport_orientation", "navigation.same_part");
}

#[when("I select the orientation control's Home action")]
#[when("the user selects the orientation control's Home action")]
fn when_navigation_press_home(world: &mut BddWorld) {
    step_op(world, "viewport_orientation", "navigation.press_home");
}

#[then("the viewport returns to the block's isometric home view")]
fn then_navigation_back_home(world: &mut BddWorld) {
    step_check(world, "viewport_orientation", "navigation.back_home");
}

#[given("the orientation control displays the Front view")]
#[given("the orientation control displays Front with its label upright")]
#[given("the orientation control displays an upright Front view")]
fn given_navigation_front_displayed(world: &mut BddWorld) {
    step_op(world, "viewport_orientation", "navigation.front_displayed");
}

#[when("I select the right-side navigation arrow beside the orientation control")]
#[when("the user selects the right-side navigation arrow beside the orientation control")]
fn when_navigation_step_right(world: &mut BddWorld) {
    step_op(world, "viewport_orientation", "navigation.step_right");
}

#[then("the control displays Right")]
fn then_navigation_displays_right(world: &mut BddWorld) {
    step_check(world, "viewport_orientation", "navigation.displays_right");
}

#[then("the block is displayed face-on from the right")]
fn then_navigation_right_face_on(world: &mut BddWorld) {
    step_check(world, "viewport_orientation", "navigation.right_face_on");
}

#[when("I select the left-side navigation arrow")]
#[when("the user selects the left-side navigation arrow")]
fn when_navigation_step_left(world: &mut BddWorld) {
    step_op(world, "viewport_orientation", "navigation.step_left");
}

#[then("the control displays Front")]
fn then_navigation_displays_front(world: &mut BddWorld) {
    step_check(world, "viewport_orientation", "navigation.displays_front");
}

#[then("the block returns to the face-on front view")]
fn then_navigation_front_face_on(world: &mut BddWorld) {
    step_check(world, "viewport_orientation", "navigation.front_face_on");
}

#[given("the block's front face is wider than it is tall on screen")]
fn given_navigation_wider(world: &mut BddWorld) {
    step_op(world, "viewport_orientation", "navigation.wider");
}

#[then("the block's front face is wider than it is tall again")]
fn then_navigation_wider_check(world: &mut BddWorld) {
    step_check(world, "viewport_orientation", "navigation.wider_check");
}

#[when("I select the upper curved rotation arrow on the orientation control")]
#[when("the user selects the upper curved rotation arrow on the orientation control")]
fn when_navigation_roll_upper(world: &mut BddWorld) {
    step_op(world, "viewport_orientation", "navigation.roll_upper");
}

#[then("the control still displays Front with its label rotated by a quarter turn")]
fn then_navigation_label_turned(world: &mut BddWorld) {
    step_check(world, "viewport_orientation", "navigation.label_turned");
}

#[then("the block's front face is taller than it is wide on screen")]
fn then_navigation_taller(world: &mut BddWorld) {
    step_check(world, "viewport_orientation", "navigation.taller");
}

#[when("I select the other curved rotation arrow")]
#[when("the user selects the other curved rotation arrow")]
fn when_navigation_roll_lower(world: &mut BddWorld) {
    step_op(world, "viewport_orientation", "navigation.roll_lower");
}

#[then("the Front label is upright again")]
fn then_navigation_upright_again(world: &mut BddWorld) {
    step_check(world, "viewport_orientation", "navigation.upright_again");
}

#[when("I select the upper-right corner of the orientation control")]
#[when("the user selects the upper-right corner of the orientation control")]
fn when_navigation_select_corner(world: &mut BddWorld) {
    step_op(world, "viewport_orientation", "navigation.select_corner");
}
