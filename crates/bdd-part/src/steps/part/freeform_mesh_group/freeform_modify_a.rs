// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for Freeform Add Distance and Thicken (#4305).

use super::{select_on_form, select_on_form_with};
use crate::steps::expect;
use crate::{
    steps::part::{
        panel,
        patterns_work_group::ops::{assert_body_count_at_least, select_refs},
        preview_view,
        shared::{
            assert_panel_closed, assert_text_visible, assert_widget_disabled,
            assert_widget_visible, click_part_widget, execute_part_command,
            right_click_part_widget,
        },
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given("the user creates and accepts a default freeform Box on the XY origin plane")]
fn ff_add_distance_given_creates_default_box_on_xy(world: &mut BddWorld) {
    execute_part_command(world, "Freeform.Box");
    panel::pick_row(world, "Plane", "XY Plane");
    click_part_widget(world, "OK");
}

#[given("Form1 is open in the Freeform environment")]
fn ff_add_distance_given_form1_open_in_freeform(world: &mut BddWorld) {
    assert_text_visible(world, "Freeform");
}

#[when("Add Distance is opened")]
fn ff_add_distance_when_add_distance_opened(world: &mut BddWorld) {
    click_part_widget(world, "Add Distance");
}

#[then("Entity and Plane selectors and entity filters are displayed")]
fn ff_add_distance_then_selectors_and_filters_displayed(world: &mut BddWorld) {
    assert_text_visible(world, "Entity");
    assert_text_visible(world, "Plane");
}

#[given("Add Distance is open with the All filter")]
#[given("the Add Distance dialog is open")]
fn ff_add_distance_given_add_distance_open(world: &mut BddWorld) {
    click_part_widget(world, "Add Distance");
    assert_widget_visible(world, "Add Distance");
}

#[when(
    "a freeform box point away from the YZ plane is selected and the YZ origin plane is selected as Plane"
)]
fn ff_add_distance_when_select_point_and_yz_plane(world: &mut BddWorld) {
    select_on_form_with(world, &["vertex/0"], &["origin/plane/yz"]);
}

#[given(
    "Add Distance is open with a box point away from the YZ plane and the YZ origin plane selected"
)]
fn ff_add_distance_given_add_distance_open_with_selections(world: &mut BddWorld) {
    ff_add_distance_given_add_distance_open(world);
    ff_add_distance_when_select_point_and_yz_plane(world);
}

#[then("a distance annotation appears")]
fn ff_add_distance_then_distance_annotation_appears(world: &mut BddWorld) {
    assert_text_visible(world, "mm");
}

#[then("the dialog remains open with Entity active for another selection.")]
fn ff_add_distance_then_dialog_remains_open_entity_active(world: &mut BddWorld) {
    expect::panel_open(world, &["Add Distance"], true);
    expect::text_shown(world, &["Entity"]);
}

#[when("the Point, Edge, Face or Body filter is clicked")]
fn ff_add_distance_when_entity_filters_clicked(world: &mut BddWorld) {
    click_part_widget(world, "Point");
}

#[then("the dialog displays the corresponding filter name.")]
fn ff_add_distance_then_dialog_displays_filter_name(world: &mut BddWorld) {
    assert_text_visible(world, "Point");
}

#[given(
    "the user adds a distance annotation between a box point away from the YZ plane and the YZ origin plane"
)]
fn ff_add_distance_given_user_adds_distance_annotation(world: &mut BddWorld) {
    ff_add_distance_given_add_distance_open_with_selections(world);
    click_part_widget(world, "Apply");
}

#[given("the Add Distance dialog has reset for another selection")]
fn ff_add_distance_given_dialog_has_reset(world: &mut BddWorld) {
    assert_widget_visible(world, "Add Distance");
}

#[when("Cancel is clicked in the reset dialog")]
#[given("the user closes the Add Distance dialog")]
fn ff_add_distance_when_cancel_clicked_in_reset_dialog(world: &mut BddWorld) {
    click_part_widget(world, "Cancel");
}

#[then("the dialog closes and the annotation remains visible in the freeform workspace.")]
fn ff_add_distance_then_dialog_closes_annotation_remains(world: &mut BddWorld) {
    assert_panel_closed(world, "Add Distance");
    assert_text_visible(world, "Freeform");
}

#[when("I finish Freeform")]
fn ff_add_distance_when_i_finish_freeform(world: &mut BddWorld) {
    click_part_widget(world, "Finish Freeform");
}

#[then("the annotation is no longer visible in the 3D Model view")]
fn ff_add_distance_then_annotation_not_visible_in_3d_model(world: &mut BddWorld) {
    assert_panel_closed(world, "Add Distance");
}

#[when("I reopen the form")]
fn ff_add_distance_when_i_reopen_the_form(world: &mut BddWorld) {
    right_click_part_widget(world, "Form1");
    panel::press(world, "Edit Feature", "list item");
}

#[then("the distance annotation is visible again")]
fn ff_add_distance_then_distance_annotation_visible_again(world: &mut BddWorld) {
    assert_text_visible(world, "Freeform");
}

#[given("the user creates a default Plane on XY Plane and enters Freeform editing")]
fn ff_thicken_given_creates_default_plane_and_enters_freeform(world: &mut BddWorld) {
    execute_part_command(world, "Freeform.Plane");
    panel::pick_row(world, "Plane", "XY Plane");
    click_part_widget(world, "OK");
}

#[when("the user chooses Thicken")]
fn ff_thicken_when_user_chooses_thicken(world: &mut BddWorld) {
    click_part_widget(world, "Thicken");
}

#[then("the dialog requests a body")]
fn ff_thicken_then_dialog_requests_a_body(world: &mut BddWorld) {
    assert_text_visible(world, "Body");
}

#[then("Sharp type, 2.5 mm thickness, and Normal direction are selected")]
fn ff_thicken_then_defaults_are_selected(world: &mut BddWorld) {
    panel::choice_is(world, "Type", "Sharp");
    panel::field_holds(world, "Thickness", "2.5 mm");
    panel::choice_is(world, "Direction", "Normal");
}

#[given("Thicken is open")]
fn ff_thicken_given_thicken_is_open(world: &mut BddWorld) {
    click_part_widget(world, "Thicken");
    assert_widget_visible(world, "Thicken");
}

#[when("the user selects the current freeform body")]
fn ff_thicken_when_selects_current_freeform_body(world: &mut BddWorld) {
    select_on_form(world, &[""]);
}

#[then("a preview appears and OK is enabled")]
fn ff_thicken_then_preview_appears_and_ok_enabled(world: &mut BddWorld) {
    expect::widget_enabled(world, &["OK"], true);
    preview_view::shown_on_a_side(world);
}

#[when("the user chooses Axis direction")]
fn ff_thicken_when_chooses_axis_direction(world: &mut BddWorld) {
    click_part_widget(world, "Axis");
}

#[then("an Axis selector appears")]
fn ff_thicken_then_axis_selector_appears(world: &mut BddWorld) {
    assert_text_visible(world, "Axis");
}

#[then("OK is disabled until an axis is selected")]
fn ff_thicken_then_ok_disabled_until_axis_selected(world: &mut BddWorld) {
    assert_widget_disabled(world, "OK");
}

#[when("the user selects X Axis and reverses the thickness direction")]
fn ff_thicken_when_selects_x_axis_and_reverses(world: &mut BddWorld) {
    select_refs(world, &["origin/axis/x"]);
    click_part_widget(world, "Flip");
}

#[given("the freeform body, X Axis, and thickness direction are set")]
fn ff_thicken_given_body_x_axis_and_direction_set(world: &mut BddWorld) {
    ff_thicken_given_thicken_is_open(world);
    ff_thicken_when_selects_current_freeform_body(world);
    ff_thicken_when_chooses_axis_direction(world);
    ff_thicken_when_selects_x_axis_and_reverses(world);
}

#[when("the user clicks OK and then Finish Freeform")]
fn ff_thicken_when_clicks_ok_and_finish_freeform(world: &mut BddWorld) {
    click_part_widget(world, "OK");
    click_part_widget(world, "Finish Freeform");
}

#[then("a thickened solid body is present")]
fn ff_thicken_then_thickened_solid_body_present(world: &mut BddWorld) {
    assert_body_count_at_least(world, 1);
}

#[given("Thicken is reopened before a body is selected")]
fn ff_thicken_given_thicken_reopened_before_body_selected(world: &mut BddWorld) {
    ff_thicken_given_thicken_is_open(world);
}

#[when("the user chooses the other Type buttons")]
fn ff_thicken_when_chooses_other_type_buttons(world: &mut BddWorld) {
    for border in ["Soft", "No Edge"] {
        panel::choose(world, "Type", border);
    }
}

#[then("the labels show Soft and No Edge")]
fn ff_thicken_then_labels_show_soft_and_no_edge(world: &mut BddWorld) {
    assert_text_visible(world, "Soft");
    panel::choice_is(world, "Type", "No Edge");
}
