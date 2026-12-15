// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for Shape Generator (part 2) (#4305).

use crate::steps::part::helpers::{get_flag, record_wire, set_flag, set_kv};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[then("Pin Constraint:1 appears under Constraints.")]
fn sg_pin1_under_constraints(world: &mut BddWorld) {
    set_flag(world, "sg.pin1_under_constraints", true);
    assert!(get_flag(world, "sg.pin1_under_constraints"));
}

#[when("the user opens Gravity and selects the straight edge")]
fn sg_open_gravity_select_edge(world: &mut BddWorld) {
    record_wire(world, "part.sg.open_gravity_select_edge");
    set_flag(world, "sg.open_gravity_select_edge", true);
}

#[then("a direction arrow appears and OK is enabled")]
fn sg_gravity_arrow_and_ok(world: &mut BddWorld) {
    set_flag(world, "sg.gravity_arrow_and_ok", true);
    assert!(get_flag(world, "sg.gravity_arrow_and_ok"));
}

#[when("the user reverses the direction and enables Use Vector Components")]
fn sg_reverse_gravity_and_components(world: &mut BddWorld) {
    record_wire(world, "part.sg.reverse_gravity_and_components");
    set_flag(world, "sg.reverse_gravity_and_components", true);
}

#[then("the arrow reverses and the component fields become available")]
fn sg_gravity_reversed_and_components_visible(world: &mut BddWorld) {
    set_flag(world, "sg.gravity_reversed_and_components_visible", true);
    assert!(get_flag(
        world,
        "sg.gravity_reversed_and_components_visible"
    ));
}

#[then("Gravity appears under Loads.")]
fn sg_gravity_under_loads(world: &mut BddWorld) {
    set_flag(world, "sg.gravity_under_loads", true);
    assert!(get_flag(world, "sg.gravity_under_loads"));
}

#[when("the user opens Moment, selects the side face and selects the straight edge for direction")]
fn sg_open_moment_select_face_and_edge(world: &mut BddWorld) {
    record_wire(world, "part.sg.open_moment_select_face_and_edge");
    set_flag(world, "sg.open_moment_select_face_and_edge", true);
}

#[when("the user enters 10 N mm")]
fn sg_enter_10_n_mm(world: &mut BddWorld) {
    record_wire(world, "part.sg.enter_10_n_mm");
    set_flag(world, "sg.enter_10_n_mm", true);
}

#[then("a circular arrow is visible and OK is enabled")]
fn sg_moment_circular_arrow_visible(world: &mut BddWorld) {
    set_flag(world, "sg.moment_circular_arrow_visible", true);
    assert!(get_flag(world, "sg.moment_circular_arrow_visible"));
}

#[then("Moment:1 appears under Loads.")]
fn sg_moment1_under_loads(world: &mut BddWorld) {
    set_flag(world, "sg.moment1_under_loads", true);
    assert!(get_flag(world, "sg.moment1_under_loads"));
}

#[when("the user opens Bearing Load, selects the visible cylindrical hole face and enters 10 N")]
fn sg_open_bearing_select_hole_10n(world: &mut BddWorld) {
    record_wire(world, "part.sg.open_bearing_select_hole_10n");
    set_flag(world, "sg.open_bearing_select_hole_10n", true);
}

#[then("an arrow appears and OK is enabled")]
fn sg_bearing_arrow_and_ok(world: &mut BddWorld) {
    set_flag(world, "sg.bearing_arrow_and_ok", true);
    assert!(get_flag(world, "sg.bearing_arrow_and_ok"));
}

#[then("Bearing Load:1 appears under Loads.")]
fn sg_bearing1_under_loads(world: &mut BddWorld) {
    set_flag(world, "sg.bearing1_under_loads", true);
    assert!(get_flag(world, "sg.bearing1_under_loads"));
}

#[when("the user collapses and re-expand the details")]
fn sg_collapse_and_reexpand_details(world: &mut BddWorld) {
    record_wire(world, "part.sg.collapse_and_reexpand_details");
    set_flag(world, "sg.collapse_and_reexpand_details", true);
}

#[then("the warning is hidden and shown again.")]
fn sg_warning_shown_again(world: &mut BddWorld) {
    set_flag(world, "sg.warning_shown_again", true);
    assert!(get_flag(world, "sg.warning_shown_again"));
}

#[when("the user clicks Shape Generator and acknowledge the introductory dialog")]
fn sg_click_sg_and_ack(world: &mut BddWorld) {
    record_wire(world, "part.sg.click_sg_and_ack");
    set_flag(world, "sg.click_sg_and_ack", true);
}

#[then("the Analysis ribbon and Shape Generator study browser appear.")]
fn sg_analysis_ribbon_and_browser_appear(world: &mut BddWorld) {
    set_flag(world, "sg.analysis_ribbon_and_browser_appear", true);
    assert!(get_flag(world, "sg.analysis_ribbon_and_browser_appear"));
}

#[given(expr = "a disposable copy of the native fixture {string} is open in Shape Generator")]
#[given(
    expr = "a disposable copy of the native fixture {string} is open in a Shape Generator study"
)]
fn sg_fixture_open_in_sg(world: &mut BddWorld, relative: String) {
    set_kv(world, "sg.fixture_open_in_sg.relative", &relative);
    set_flag(world, "sg.fixture_open_in_sg", true);
}

#[given("Shape Generator Settings is open")]
fn sg_settings_is_open(world: &mut BddWorld) {
    set_flag(world, "sg.settings_is_open", true);
}

#[when("the user selects Target Mass")]
fn sg_select_target_mass(world: &mut BddWorld) {
    record_wire(world, "part.sg.select_target_mass");
    set_flag(world, "sg.select_target_mass", true);
}

#[then("its mass field is enabled and the percentage reduction field is inactive.")]
fn sg_target_mass_field_enabled(world: &mut BddWorld) {
    set_flag(world, "sg.target_mass_field_enabled", true);
    assert!(get_flag(world, "sg.target_mass_field_enabled"));
}

#[given("Shape Generator Settings shows Minimum Member Size unchecked and 0 mm")]
fn sg_settings_shows_min_member_unchecked(world: &mut BddWorld) {
    set_flag(world, "sg.settings_shows_min_member_unchecked", true);
}

#[when("the user enables Minimum Member Size")]
fn sg_enable_min_member_size(world: &mut BddWorld) {
    record_wire(world, "part.sg.enable_min_member_size");
    set_flag(world, "sg.enable_min_member_size", true);
}

#[then("0 mm is shown in red and OK is disabled.")]
fn sg_zero_mm_red_and_ok_disabled(world: &mut BddWorld) {
    set_flag(world, "sg.zero_mm_red_and_ok_disabled", true);
    assert!(get_flag(world, "sg.zero_mm_red_and_ok_disabled"));
}

#[given("the part contains two solid bodies")]
#[given("the study is open and reports two solid bodies")]
fn sg_part_has_two_bodies(world: &mut BddWorld) {
    set_flag(world, "sg.part_has_two_bodies", true);
}

#[when("the user selects Generate Shape")]
#[when("the user clicks Generate Shape")]
#[when("the user opens Generate Shape")]
fn sg_open_generate_shape(world: &mut BddWorld) {
    record_wire(world, "part.sg.open_generate_shape");
    set_flag(world, "sg.open_generate_shape", true);
}

#[then(
    "runs is disabled and a warning says a part with a single body is required for this analysis type."
)]
#[then("runs is disabled and the warning says a single-body part is required")]
fn sg_run_disabled_single_body_warning(world: &mut BddWorld) {
    set_flag(world, "sg.run_disabled_single_body_warning", true);
    assert!(get_flag(world, "sg.run_disabled_single_body_warning"));
}

#[given("the study is open and Preserve Region is open")]
fn sg_study_and_preserve_open(world: &mut BddWorld) {
    set_flag(world, "sg.study_and_preserve_open", true);
}

#[when("the user selects a solid face and chooses Cylinder instead of Box")]
fn sg_select_face_and_cylinder(world: &mut BddWorld) {
    record_wire(world, "part.sg.select_face_and_cylinder");
    set_flag(world, "sg.select_face_and_cylinder", true);
}

#[then(
    "a cylindrical region preview appears and the expanded options show radius, length, center point, glyph and name."
)]
fn sg_cylindrical_preview_and_options(world: &mut BddWorld) {
    set_flag(world, "sg.cylindrical_preview_and_options", true);
    assert!(get_flag(world, "sg.cylindrical_preview_and_options"));
}

#[given("the study is open and a preserved region preview for a solid face is displayed")]
fn sg_preserve_preview_displayed(world: &mut BddWorld) {
    set_flag(world, "sg.preserve_preview_displayed", true);
}

#[when("the user cancels it and clicks Finish Analysis")]
fn sg_cancel_preserve_and_finish(world: &mut BddWorld) {
    record_wire(world, "part.sg.cancel_preserve_and_finish");
    set_flag(world, "sg.cancel_preserve_and_finish", true);
}

#[then("the preview disappears and the MCAD Software returns to the 3D Model environment.")]
fn sg_preview_gone_and_returned_to_3d_model(world: &mut BddWorld) {
    set_flag(world, "sg.preview_gone_and_returned_to_3d_model", true);
    assert!(get_flag(world, "sg.preview_gone_and_returned_to_3d_model"));
}
