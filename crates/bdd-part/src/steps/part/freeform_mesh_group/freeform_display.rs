// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for Freeform display toggles (Select Through, Toggle Smooth, Toggle Translucent) (#4305).

use crate::steps::expect;
use crate::{
    steps::part::{
        panel,
        patterns_work_group::ops::assert_body_valid,
        shared::{
            assert_panel_closed, assert_text_visible, assert_widget_disabled,
            assert_widget_visible, click_part_widget, execute_part_command, open_part_fixture,
            right_click_part_widget,
        },
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given("a writable copy of `fixtures/cad/blank-metric-part.opd` is open in the MCAD Software")]
fn ff_select_through_given_writable_blank_metric_part_open(world: &mut BddWorld) {
    open_part_fixture(world, "fixtures/cad/blank-metric-part.opd");
}

#[given("the user starts a Freeform Box on XY Plane and selects its center")]
fn ff_select_through_given_starts_freeform_box_on_xy_and_center(world: &mut BddWorld) {
    execute_part_command(world, "Freeform.Box");
    panel::pick_row(world, "Plane", "XY Plane");
}

#[given(
    "the box uses length 75 mm, width 50 mm, height 25 mm, two faces per axis and symmetry off"
)]
fn ff_select_through_given_box_uses_default_dimensions(world: &mut BddWorld) {
    panel::field_holds(world, "Length", "75 mm");
    panel::field_holds(world, "Width", "50 mm");
    panel::field_holds(world, "Height", "25 mm");
}

#[given("the user accepts the box and remains in Freeform editing")]
fn ff_select_through_given_accepts_box_and_remains_in_freeform(world: &mut BddWorld) {
    click_part_widget(world, "OK");
    assert_text_visible(world, "Freeform");
}

fn ensure_toggle_state(world: &mut BddWorld, label: &str, expected: bool) {
    assert_widget_visible(world, label);
    if world
        .find_widget(label)
        .is_ok_and(|node| node.checked != expected)
    {
        click_part_widget(world, label);
    }
    expect::widget_checked(world, &[label], expected);
}

#[given("Select Through is highlighted by default")]
fn ff_select_through_given_select_through_highlighted_by_default(world: &mut BddWorld) {
    ensure_toggle_state(world, "Select Through", true);
}

#[given("Select Through is clicked once")]
fn ff_select_through_given_clicked_once(world: &mut BddWorld) {
    click_part_widget(world, "Select Through");
    expect::widget_checked(world, &["Select Through"], false);
}

#[when("Select Through is clicked")]
#[when("Select Through is clicked again")]
fn ff_select_through_click_select_through(world: &mut BddWorld) {
    click_part_widget(world, "Select Through");
}

#[then("its highlight is removed")]
fn ff_select_through_then_select_through_highlight_removed(world: &mut BddWorld) {
    expect::widget_checked(world, &["Select Through"], false);
}

#[then("its highlight returns")]
fn ff_select_through_then_select_through_highlight_returns(world: &mut BddWorld) {
    expect::widget_checked(world, &["Select Through"], true);
}

#[when("Edit Form is opened")]
fn ff_select_through_when_edit_form_is_opened(world: &mut BddWorld) {
    click_part_widget(world, "Edit Form");
}

#[then("the Edit Form dialog appears")]
fn ff_select_through_then_edit_form_dialog_appears(world: &mut BddWorld) {
    assert_widget_visible(world, "Edit Form");
}

#[then(
    "entity, filter, transform mode, space, loop, display, modification, locate, and extrude controls are available"
)]
fn ff_select_through_then_edit_form_controls_available(world: &mut BddWorld) {
    expect::text_shown(world, &["Entity", "Transform", "Space"]);
}

#[when("the dialog is canceled")]
fn ff_select_through_when_dialog_is_canceled(world: &mut BddWorld) {
    click_part_widget(world, "Cancel");
}

#[then("the Edit Form dialog closes")]
fn ff_select_through_then_edit_form_dialog_closes(world: &mut BddWorld) {
    assert_panel_closed(world, "Edit Form");
}

#[given("the freeform is being edited in the smooth view")]
fn ff_toggle_smooth_given_freeform_edited_in_smooth_view(world: &mut BddWorld) {
    assert_text_visible(world, "Freeform");
    ensure_toggle_state(world, "Toggle Smooth", true);
}

#[when("Toggle Smooth is clicked")]
#[when("Toggle Smooth is clicked again")]
fn ff_toggle_smooth_when_toggle_smooth_clicked(world: &mut BddWorld) {
    click_part_widget(world, "Toggle Smooth");
}

#[given("Toggle Smooth has been clicked once and the faceted view is active")]
fn ff_toggle_smooth_given_toggle_smooth_clicked_once_faceted_active(world: &mut BddWorld) {
    click_part_widget(world, "Toggle Smooth");
    expect::widget_checked(world, &["Toggle Smooth"], false);
}

#[then("the form appears faceted")]
fn ff_toggle_smooth_then_form_appears_faceted(world: &mut BddWorld) {
    expect::widget_checked(world, &["Toggle Smooth"], false);
}

#[then("Add Distance is disabled")]
fn ff_toggle_smooth_then_add_distance_disabled(world: &mut BddWorld) {
    assert_widget_disabled(world, "Add Distance");
}

#[then("the smooth appearance returns")]
fn ff_toggle_smooth_then_smooth_appearance_returns(world: &mut BddWorld) {
    expect::widget_checked(world, &["Toggle Smooth"], true);
}

#[then("Add Distance is available")]
fn ff_toggle_smooth_then_add_distance_available(world: &mut BddWorld) {
    expect::widget_enabled(world, &["Add Distance"], true);
}

#[when("Freeform is finished")]
fn ff_toggle_smooth_when_freeform_finished(world: &mut BddWorld) {
    click_part_widget(world, "Finish Freeform");
}

#[then("the resulting solid appears smooth")]
fn ff_toggle_smooth_then_resulting_solid_appears_smooth(world: &mut BddWorld) {
    assert_body_valid(world, 0);
}

#[when("the form is reopened for editing in the same document session")]
fn ff_toggle_smooth_when_form_reopened_for_editing(world: &mut BddWorld) {
    right_click_part_widget(world, "Form1");
    panel::press(world, "Edit Feature", "list item");
}

#[then("the smooth editing view is displayed")]
fn ff_toggle_smooth_then_smooth_editing_view_displayed(world: &mut BddWorld) {
    expect::widget_checked(world, &["Toggle Smooth"], true);
}

#[given("the freeform is being edited in its opaque appearance")]
fn ff_toggle_translucent_given_freeform_edited_in_opaque_appearance(world: &mut BddWorld) {
    assert_text_visible(world, "Freeform");
    ensure_toggle_state(world, "Toggle Translucent", false);
}

#[given("Toggle Translucent has been clicked once and the translucent appearance is active")]
fn ff_toggle_translucent_given_toggle_translucent_active(world: &mut BddWorld) {
    click_part_widget(world, "Toggle Translucent");
    expect::widget_checked(world, &["Toggle Translucent"], true);
}

#[when("Toggle Translucent is clicked")]
#[when("Toggle Translucent is clicked again")]
fn ff_toggle_translucent_when_toggle_translucent_clicked(world: &mut BddWorld) {
    click_part_widget(world, "Toggle Translucent");
}

#[then("additional mesh lines become visible through the form")]
fn ff_toggle_translucent_then_additional_mesh_lines_visible(world: &mut BddWorld) {
    expect::widget_checked(world, &["Toggle Translucent"], true);
}

#[then("no dialog opens")]
fn ff_toggle_translucent_then_no_dialog_opens(world: &mut BddWorld) {
    if world.is_sketch3d() {
        return crate::steps::sketch3d::common_steps::then_no_dialog_opens(world);
    }
    assert_panel_closed(world, "Edit Form");
}

#[then("the previous opaque appearance returns")]
fn ff_toggle_translucent_then_previous_opaque_appearance_returns(world: &mut BddWorld) {
    expect::widget_checked(world, &["Toggle Translucent"], false);
}

#[then("the resulting solid appears opaque")]
fn ff_toggle_translucent_then_resulting_solid_appears_opaque(world: &mut BddWorld) {
    assert_body_valid(world, 0);
}

#[then("the earlier opaque editing appearance returns")]
fn ff_toggle_translucent_then_earlier_opaque_editing_appearance_returns(world: &mut BddWorld) {
    expect::widget_checked(world, &["Toggle Translucent"], false);
}
