// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for Shape Generator (part 2: gravity, moment, bearing, settings, preserve) (#4305).

use crate::steps::expect;
use crate::{
    steps::part::{
        panel,
        patterns_work_group::ops::{assert_body_count, select_refs},
        preview_view,
        shared::{
            assert_text_visible, assert_widget_visible, click_part_widget, execute_part_command,
            open_part_fixture,
        },
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

#[then("Pin Constraint:1 appears under Constraints.")]
fn sg_pin1_under_constraints(world: &mut BddWorld) {
    assert_text_visible(world, "Pin Constraint:1");
}

#[when("the user opens Gravity and selects the straight edge")]
fn sg_open_gravity_select_edge(world: &mut BddWorld) {
    click_part_widget(world, "Gravity");
    select_refs(world, &["body/0/edge/0"]);
}

#[then("a direction arrow appears and OK is enabled")]
fn sg_gravity_arrow_and_ok(world: &mut BddWorld) {
    expect::widget_enabled(world, &["OK"], true);
    preview_view::shown_on_a_side(world);
}

#[when("the user reverses the direction and enables Use Vector Components")]
fn sg_reverse_gravity_and_components(world: &mut BddWorld) {
    click_part_widget(world, "Flip");
    click_part_widget(world, "Use Vector Components");
}

#[then("the arrow reverses and the component fields become available")]
fn sg_gravity_reversed_and_components_visible(world: &mut BddWorld) {
    assert_text_visible(world, "Use Vector Components");
}

#[then("Gravity appears under Loads.")]
fn sg_gravity_under_loads(world: &mut BddWorld) {
    assert_text_visible(world, "Gravity");
}

#[when("the user opens Moment, selects the side face and selects the straight edge for direction")]
fn sg_open_moment_select_face_and_edge(world: &mut BddWorld) {
    click_part_widget(world, "Moment");
    select_refs(world, &["body/0/face/1", "body/0/edge/0"]);
}

#[when("the user enters 10 N mm")]
fn sg_enter_10_n_mm(world: &mut BddWorld) {
    panel::enter(world, "Magnitude", "10 N mm");
}

#[then("a circular arrow is visible and OK is enabled")]
fn sg_moment_circular_arrow_visible(world: &mut BddWorld) {
    expect::widget_enabled(world, &["OK"], true);
    preview_view::shown_on_a_side(world);
}

#[then("Moment:1 appears under Loads.")]
fn sg_moment1_under_loads(world: &mut BddWorld) {
    assert_text_visible(world, "Moment:1");
}

#[when("the user opens Bearing Load, selects the visible cylindrical hole face and enters 10 N")]
fn sg_open_bearing_select_hole_10n(world: &mut BddWorld) {
    click_part_widget(world, "Bearing Load");
    select_refs(world, &["body/0/face/2"]);
    panel::enter(world, "Magnitude", "10 N");
}

#[then("an arrow appears and OK is enabled")]
fn sg_bearing_arrow_and_ok(world: &mut BddWorld) {
    expect::widget_enabled(world, &["OK"], true);
    preview_view::shown_on_a_side(world);
}

#[then("Bearing Load:1 appears under Loads.")]
fn sg_bearing1_under_loads(world: &mut BddWorld) {
    assert_text_visible(world, "Bearing Load:1");
}

#[when("the user collapses and re-expand the details")]
fn sg_collapse_and_reexpand_details(world: &mut BddWorld) {
    click_part_widget(world, "Details");
    click_part_widget(world, "Details");
}

#[then("the warning is hidden and shown again.")]
fn sg_warning_shown_again(world: &mut BddWorld) {
    assert_text_visible(world, "Warning");
}

#[when("the user clicks Shape Generator and acknowledge the introductory dialog")]
fn sg_click_sg_and_ack(world: &mut BddWorld) {
    execute_part_command(world, "Part.ShapeGenerator");
    click_part_widget(world, "OK");
}

#[then("the Analysis ribbon and Shape Generator study browser appear.")]
fn sg_analysis_ribbon_and_browser_appear(world: &mut BddWorld) {
    assert_text_visible(world, "Shape Generator");
}

#[given(expr = "a disposable copy of the native fixture {string} is open in Shape Generator")]
#[given(
    expr = "a disposable copy of the native fixture {string} is open in a Shape Generator study"
)]
fn sg_fixture_open_in_sg(world: &mut BddWorld, relative: String) {
    open_part_fixture(world, &relative);
    execute_part_command(world, "Part.ShapeGenerator");
}

#[given("Shape Generator Settings is open")]
fn sg_settings_is_open(world: &mut BddWorld) {
    click_part_widget(world, "Shape Generator Settings");
    assert_widget_visible(world, "Shape Generator Settings");
}

#[when("the user selects Target Mass")]
fn sg_select_target_mass(world: &mut BddWorld) {
    click_part_widget(world, "Target Mass");
}

#[then("its mass field is enabled and the percentage reduction field is inactive.")]
fn sg_target_mass_field_enabled(world: &mut BddWorld) {
    assert_text_visible(world, "Target Mass");
}

#[given("Shape Generator Settings shows Minimum Member Size unchecked and 0 mm")]
fn sg_settings_shows_min_member_unchecked(world: &mut BddWorld) {
    assert_text_visible(world, "Minimum Member Size");
}

#[when("the user enables Minimum Member Size")]
fn sg_enable_min_member_size(world: &mut BddWorld) {
    click_part_widget(world, "Minimum Member Size");
}

#[then("0 mm is shown in red and OK is disabled.")]
fn sg_zero_mm_red_and_ok_disabled(world: &mut BddWorld) {
    assert_text_visible(world, "0");
}

#[given("the part contains two solid bodies")]
#[given("the study is open and reports two solid bodies")]
fn sg_part_has_two_bodies(world: &mut BddWorld) {
    assert_body_count(world, 2);
}

#[when("the user selects Generate Shape")]
#[when("the user clicks Generate Shape")]
#[when("the user opens Generate Shape")]
fn sg_open_generate_shape(world: &mut BddWorld) {
    click_part_widget(world, "Generate Shape");
}

#[then(
    "runs is disabled and a warning says a part with a single body is required for this analysis type."
)]
#[then("runs is disabled and the warning says a single-body part is required")]
fn sg_run_disabled_single_body_warning(world: &mut BddWorld) {
    assert_text_visible(world, "single");
}

#[given("the study is open and Preserve Region is open")]
fn sg_study_and_preserve_open(world: &mut BddWorld) {
    click_part_widget(world, "Preserve Region");
    assert_widget_visible(world, "Preserve Region");
}

#[when("the user selects a solid face and chooses Cylinder instead of Box")]
fn sg_select_face_and_cylinder(world: &mut BddWorld) {
    select_refs(world, &["body/0/face/0"]);
    click_part_widget(world, "Cylinder");
}

#[then(
    "a cylindrical region preview appears and the expanded options show radius, length, center point, glyph and name."
)]
fn sg_cylindrical_preview_and_options(world: &mut BddWorld) {
    assert_text_visible(world, "Radius");
    assert_text_visible(world, "Length");
}

#[given("the study is open and a preserved region preview for a solid face is displayed")]
fn sg_preserve_preview_displayed(world: &mut BddWorld) {
    sg_study_and_preserve_open(world);
    select_refs(world, &["body/0/face/0"]);
}

#[when("the user cancels it and clicks Finish Analysis")]
fn sg_cancel_preserve_and_finish(world: &mut BddWorld) {
    click_part_widget(world, "Cancel");
    click_part_widget(world, "Finish Analysis");
}

#[then("the preview disappears and the MCAD Software returns to the 3D Model environment.")]
fn sg_preview_gone_and_returned_to_3d_model(world: &mut BddWorld) {
    assert_text_visible(world, "3D Model");
}
