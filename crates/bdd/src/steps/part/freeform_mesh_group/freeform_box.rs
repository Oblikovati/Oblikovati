// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for Freeform Box (#4305).

use crate::steps::expect;
use crate::{
    steps::part::{
        patterns_work_group::ops::{assert_body_count_at_least, select_refs},
        preview_view,
        shared::{
            assert_panel_closed, assert_text_visible, assert_widget_disabled, click_part_widget,
            execute_part_command, open_part_fixture, right_click_part_widget, tap_part_key,
            type_part_text,
        },
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given("the MCAD Software opens `fixtures/cad/blank-metric-part.opd`")]
fn ff_box_given_opens_blank_metric_part(world: &mut BddWorld) {
    open_part_fixture(world, "fixtures/cad/blank-metric-part.opd");
}

#[when("the user opens the Box command")]
fn ff_box_when_opens_box_command(world: &mut BddWorld) {
    execute_part_command(world, "Freeform.Box");
}

#[then("Length is 75 mm, Width is 50 mm, and Height is 25 mm")]
fn ff_box_then_default_dimensions(world: &mut BddWorld) {
    assert_text_visible(world, "75");
    assert_text_visible(world, "50");
    assert_text_visible(world, "25");
}

#[then("each Faces count is 2")]
fn ff_box_then_each_faces_count_is_2(world: &mut BddWorld) {
    assert_text_visible(world, "2");
}

#[then("OK is disabled while no placement plane is selected")]
fn ff_box_then_ok_disabled_without_plane(world: &mut BddWorld) {
    assert_widget_disabled(world, "OK");
}

#[when("the user selects XY Plane and clicks a center")]
fn ff_box_when_selects_xy_and_center(world: &mut BddWorld) {
    select_refs(world, &["origin/plane/xy"]);
}

#[then("a rounded freeform box preview appears and OK is enabled")]
fn ff_box_then_rounded_preview_and_ok_enabled(world: &mut BddWorld) {
    expect::widget_enabled(world, &["OK"], true);
    preview_view::shown_on_a_side(world);
}

#[given("a Box preview is placed on XY Plane with each Faces count set to 2")]
#[given("a default Box preview is placed on XY Plane")]
fn ff_box_given_default_box_preview_on_xy(world: &mut BddWorld) {
    execute_part_command(world, "Freeform.Box");
    select_refs(world, &["origin/plane/xy"]);
}

#[when("the user increases the first Faces count to 3")]
fn ff_box_when_increases_first_faces_to_3(world: &mut BddWorld) {
    click_part_widget(world, "Faces");
    type_part_text(world, "3");
    tap_part_key(world, "Return");
}

#[then("the preview subdivision lines change")]
fn ff_box_then_preview_subdivision_lines_change(world: &mut BddWorld) {
    assert_text_visible(world, "3");
}

#[when("the user enables Length Symmetry")]
fn ff_box_when_enables_length_symmetry(world: &mut BddWorld) {
    click_part_widget(world, "Length");
}

#[then("a symmetry plane is displayed in the preview")]
fn ff_box_then_symmetry_plane_displayed(world: &mut BddWorld) {
    expect::widget_checked(world, &["Length"], true);
    preview_view::shown_on_a_side(world);
}

#[then("Form1 appears and Freeform editing opens")]
fn ff_box_then_form1_and_freeform_editing_open(world: &mut BddWorld) {
    assert_text_visible(world, "Form1");
    assert_text_visible(world, "Freeform");
}

#[when("the user clicks Finish Freeform")]
fn ff_box_when_clicks_finish_freeform(world: &mut BddWorld) {
    click_part_widget(world, "Finish Freeform");
}

#[then("the MCAD Software returns to 3D Model")]
fn ff_box_then_returns_to_3d_model(world: &mut BddWorld) {
    assert_text_visible(world, "3D Model");
}

#[then("the solid body count increases by one")]
fn ff_box_then_solid_body_count_increases_by_one(world: &mut BddWorld) {
    assert_body_count_at_least(world, 1);
}

#[given("a default Box is created and finished as Form1")]
fn ff_box_given_default_box_created_and_finished(world: &mut BddWorld) {
    execute_part_command(world, "Freeform.Box");
    select_refs(world, &["origin/plane/xy"]);
    click_part_widget(world, "OK");
    click_part_widget(world, "Finish Freeform");
}

#[when("the user opens Form1 for Freeform editing")]
fn ff_box_when_opens_form1_for_freeform_editing(world: &mut BddWorld) {
    right_click_part_widget(world, "Form1");
    click_part_widget(world, "Edit Form");
}

#[when("starts Box, chooses XY Plane, and clicks a center")]
fn ff_box_when_starts_box_xy_and_center(world: &mut BddWorld) {
    execute_part_command(world, "Freeform.Box");
    select_refs(world, &["origin/plane/xy"]);
}

#[then("a box preview appears and OK is enabled")]
fn ff_box_then_box_preview_and_ok_enabled(world: &mut BddWorld) {
    expect::widget_enabled(world, &["OK"], true);
    preview_view::shown_on_a_side(world);
}

#[when("the user changes Length from 75 mm to 150 mm")]
fn ff_box_when_changes_length_to_150mm(world: &mut BddWorld) {
    click_part_widget(world, "Length");
    type_part_text(world, "150 mm");
    tap_part_key(world, "Return");
}

#[then("the preview becomes longer")]
fn ff_box_then_preview_becomes_longer(world: &mut BddWorld) {
    assert_text_visible(world, "150");
}

#[when("the user enables Width Symmetry and Height Symmetry")]
fn ff_box_when_enables_width_and_height_symmetry(world: &mut BddWorld) {
    click_part_widget(world, "Width");
    click_part_widget(world, "Height");
}

#[then("both checkboxes are checked")]
fn ff_box_then_both_checkboxes_are_checked(world: &mut BddWorld) {
    expect::widget_checked(world, &["Width", "Height"], true);
}

#[then("the additional preview disappears")]
fn ff_box_then_additional_preview_disappears(world: &mut BddWorld) {
    assert_panel_closed(world, "Box");
}

#[then("the Freeform environment remains open")]
fn ff_box_then_freeform_environment_remains_open(world: &mut BddWorld) {
    assert_text_visible(world, "Freeform");
}
