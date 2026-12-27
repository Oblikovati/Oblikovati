// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Application / Shell Cucumber steps for `viewport_orientation_04` (#4307).

use super::common::*;
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[when("the pointer leaves the orientation control")]
fn when_hover_leave(world: &mut BddWorld) {
    set_view_orientation(world, orientation_from_text("iso"));
}

#[then("the hover highlight clears")]
#[then("the whole edge highlight clears")]
#[then("the whole corner highlight clears")]
fn then_hover_highlight_clears(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[given("a Part or Assembly 3D document is active in the MCAD Software")]
fn given_hud_contract_part_and_assembly_ready(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_camera_valid(world);
}

#[when("the pointer is away from the orientation control")]
fn when_hud_contract_leave_cube(world: &mut BddWorld) {
    set_view_orientation(world, orientation_from_text("iso"));
}

#[then(
    "the ViewCube composites transparently over the 3D canvas without an opaque rectangular cutout"
)]
fn then_hud_contract_transparent_cube_margin(_world: &mut BddWorld) {
    expect::not_implemented(
        "the ViewCube composites transparently over the 3D canvas without an opaque rectangular cutout",
    );
}

#[then(
    "surrounding controls fade out while the Navigation Bar and lower-left XYZ axis triad remain visible"
)]
fn then_hud_contract_chrome_fades(_world: &mut BddWorld) {
    expect::not_implemented(
        "surrounding controls fade out while the Navigation Bar and lower-left XYZ axis triad remain visible",
    );
}

#[when("the pointer hovers over the ViewCube")]
fn when_hud_contract_hover_cube(world: &mut BddWorld) {
    set_view_orientation(world, orientation_from_text("iso"));
}

#[then(
    "the Home control, cardinal triangles, curved 90-degree roll arcs, and context-menu chevron appear"
)]
fn then_hud_contract_reveal_controls(_world: &mut BddWorld) {
    expect::not_implemented(
        "the Home control, cardinal triangles, curved 90-degree roll arcs, and context-menu chevron appear",
    );
}

#[then(
    "face labels remain crisp, perspective-aligned to their 3D cube faces, and legible in both Dark and Light themes"
)]
fn then_hud_contract_labels_follow_faces_in_b(_world: &mut BddWorld) {
    expect::not_implemented(
        "face labels remain crisp, perspective-aligned to their 3D cube faces, and legible in both Dark and Light themes",
    );
}

#[given("a Part document with a visible solid and active dimensions is open")]
fn given_hud_contract_part_with_solid_and_dime(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_camera_valid(world);
}

#[then(
    "Navigation Bar flyout triggers integrate cleanly inside their parent buttons rather than occupying standalone chevron rows"
)]
fn then_hud_contract_nav_bar_flyouts_integrat(_world: &mut BddWorld) {
    expect::not_implemented(
        "Navigation Bar flyout triggers integrate cleanly inside their parent buttons rather than occupying standalone chevron rows",
    );
}

#[then("selected 3D model edges highlight in Crisp Teal rather than UI-focus Indigo-Violet")]
fn then_hud_contract_selected_edges_crisp_tea(_world: &mut BddWorld) {
    expect::not_implemented(
        "selected 3D model edges highlight in Crisp Teal rather than UI-focus Indigo-Violet",
    );
}

#[then("adjacent 3D dimension labels stay clear of perpendicular witness lines")]
fn then_hud_contract_dimension_labels_clear_w(_world: &mut BddWorld) {
    expect::not_implemented(
        "adjacent 3D dimension labels stay clear of perpendicular witness lines",
    );
}

#[then(
    "live feature manipulator readouts render inside semi-opaque bordered contrast capsules legible on both Dark and Light viewports"
)]
fn then_hud_contract_manipulator_readouts_leg(_world: &mut BddWorld) {
    expect::not_implemented(
        "live feature manipulator readouts render inside semi-opaque bordered contrast capsules legible on both Dark and Light viewports",
    );
}

#[then(
    "auto-fit framing keeps 3D geometry clear of the 124px right-edge ViewCube and Navigation Bar safe zone"
)]
fn then_hud_contract_auto_fit_respects_hud_sa(_world: &mut BddWorld) {
    expect::not_implemented(
        "auto-fit framing keeps 3D geometry clear of the 124px right-edge ViewCube and Navigation Bar safe zone",
    );
}

#[given("a part containing a rectangular block is active in the MCAD Software")]
#[given("a rectangular block is active in the MCAD Software")]
fn given_navigation_given_block(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_camera_valid(world);
}

#[given("its home view shows the block isometrically")]
fn given_navigation_home_iso(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_camera_valid(world);
}

#[given("the viewport orientation control is visible")]
#[given("the orientation control is visible in the viewport")]
fn given_navigation_control_visible(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_camera_valid(world);
}

#[when("I select the Top face of the orientation control")]
#[when("the user selects the Top face of the orientation control")]
fn when_navigation_select_top(world: &mut BddWorld) {
    set_view_orientation(world, orientation_from_text("top"));
}

#[then("the viewport shows the top of the block face-on as a rectangle")]
fn then_navigation_top_face_on(_world: &mut BddWorld) {
    expect::not_implemented("the viewport shows the top of the block face-on as a rectangle");
}

#[then("the orientation control displays Top")]
fn then_navigation_displays_top(world: &mut BddWorld) {
    expect::text_shown(world, &["Top"]);
}

#[then("the same part and model browser remain active")]
fn then_navigation_same_part(_world: &mut BddWorld) {
    expect::not_implemented("the same part and model browser remain active");
}

#[when("I select the orientation control's Home action")]
#[when("the user selects the orientation control's Home action")]
fn when_navigation_press_home(world: &mut BddWorld) {
    set_view_orientation(world, orientation_from_text("iso"));
}

#[then("the viewport returns to the block's isometric home view")]
fn then_navigation_back_home(_world: &mut BddWorld) {
    expect::not_implemented("the viewport returns to the block's isometric home view");
}

#[given("the orientation control displays the Front view")]
#[given("the orientation control displays Front with its label upright")]
#[given("the orientation control displays an upright Front view")]
fn given_navigation_front_displayed(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_camera_valid(world);
}

#[when("I select the right-side navigation arrow beside the orientation control")]
#[when("the user selects the right-side navigation arrow beside the orientation control")]
fn when_navigation_step_right(world: &mut BddWorld) {
    tap_live_key(world, "Escape");
}

#[then("the control displays Right")]
fn then_navigation_displays_right(world: &mut BddWorld) {
    expect::text_shown(world, &["Right"]);
}

#[then("the block is displayed face-on from the right")]
fn then_navigation_right_face_on(_world: &mut BddWorld) {
    expect::not_implemented("the block is displayed face-on from the right");
}

#[when("I select the left-side navigation arrow")]
#[when("the user selects the left-side navigation arrow")]
fn when_navigation_step_left(world: &mut BddWorld) {
    tap_live_key(world, "Escape");
}

#[then("the control displays Front")]
fn then_navigation_displays_front(world: &mut BddWorld) {
    expect::text_shown(world, &["Front"]);
}

#[then("the block returns to the face-on front view")]
fn then_navigation_front_face_on(world: &mut BddWorld) {
    expect::standard_view(world, "front");
}

#[given("the block's front face is wider than it is tall on screen")]
fn given_navigation_wider(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_camera_valid(world);
}

#[then("the block's front face is wider than it is tall again")]
fn then_navigation_wider_check(_world: &mut BddWorld) {
    expect::not_implemented("the block's front face is wider than it is tall again");
}

#[when("I select the upper curved rotation arrow on the orientation control")]
#[when("the user selects the upper curved rotation arrow on the orientation control")]
fn when_navigation_roll_upper(world: &mut BddWorld) {
    tap_live_key(world, "Escape");
}

#[then("the control still displays Front with its label rotated by a quarter turn")]
fn then_navigation_label_turned(_world: &mut BddWorld) {
    expect::not_implemented(
        "the control still displays Front with its label rotated by a quarter turn",
    );
}

#[then("the block's front face is taller than it is wide on screen")]
fn then_navigation_taller(_world: &mut BddWorld) {
    expect::not_implemented("the block's front face is taller than it is wide on screen");
}

#[when("I select the other curved rotation arrow")]
#[when("the user selects the other curved rotation arrow")]
fn when_navigation_roll_lower(world: &mut BddWorld) {
    tap_live_key(world, "Escape");
}

#[then("the Front label is upright again")]
fn then_navigation_upright_again(_world: &mut BddWorld) {
    expect::not_implemented("the Front label is upright again");
}

#[when("I select the upper-right corner of the orientation control")]
#[when("the user selects the upper-right corner of the orientation control")]
fn when_navigation_select_corner(world: &mut BddWorld) {
    set_view_orientation(world, orientation_from_text("right"));
}
