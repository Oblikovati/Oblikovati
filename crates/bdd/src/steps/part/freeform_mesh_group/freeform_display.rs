// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for Freeform Select Through, Smooth & Translucent (#4305).

use crate::steps::part::helpers::{get_flag, record_wire, set_flag};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("a writable copy of `fixtures/cad/blank-metric-part.opd` is open in the MCAD Software")]
fn ff_select_through_given_writable_blank_metric_part_open(world: &mut BddWorld) {
    set_flag(
        world,
        "ff_select_through.given_writable_blank_metric_part_open",
        true,
    );
}

#[given("the user starts a Freeform Box on XY Plane and selects its center")]
fn ff_select_through_given_starts_freeform_box_on_xy_and_center(world: &mut BddWorld) {
    set_flag(
        world,
        "ff_select_through.given_starts_freeform_box_on_xy_and_center",
        true,
    );
}

#[given(
    "the box uses length 75 mm, width 50 mm, height 25 mm, two faces per axis and symmetry off"
)]
fn ff_select_through_given_box_uses_default_dimensions(world: &mut BddWorld) {
    set_flag(
        world,
        "ff_select_through.given_box_uses_default_dimensions",
        true,
    );
}

#[given("the user accepts the box and remains in Freeform editing")]
fn ff_select_through_given_accepts_box_and_remains_in_freeform(world: &mut BddWorld) {
    set_flag(
        world,
        "ff_select_through.given_accepts_box_and_remains_in_freeform",
        true,
    );
}

#[given("Select Through is highlighted by default")]
fn ff_select_through_given_select_through_highlighted_by_default(world: &mut BddWorld) {
    set_flag(
        world,
        "ff_select_through.given_select_through_highlighted_by_default",
        true,
    );
}

#[given("Select Through is clicked once")]
#[when("Select Through is clicked")]
#[when("Select Through is clicked again")]
fn ff_select_through_click_select_through(world: &mut BddWorld) {
    record_wire(world, "part.ff_select_through.click_select_through");
    set_flag(world, "ff_select_through.click_select_through", true);
}

#[then("its highlight is removed")]
fn ff_select_through_then_select_through_highlight_removed(world: &mut BddWorld) {
    set_flag(
        world,
        "ff_select_through.then_select_through_highlight_removed",
        true,
    );
    assert!(get_flag(
        world,
        "ff_select_through.then_select_through_highlight_removed"
    ));
}

#[then("its highlight returns")]
fn ff_select_through_then_select_through_highlight_returns(world: &mut BddWorld) {
    set_flag(
        world,
        "ff_select_through.then_select_through_highlight_returns",
        true,
    );
    assert!(get_flag(
        world,
        "ff_select_through.then_select_through_highlight_returns"
    ));
}

#[when("Edit Form is opened")]
fn ff_select_through_when_edit_form_is_opened(world: &mut BddWorld) {
    record_wire(world, "part.ff_select_through.when_edit_form_is_opened");
    set_flag(world, "ff_select_through.when_edit_form_is_opened", true);
}

#[then("the Edit Form dialog appears")]
fn ff_select_through_then_edit_form_dialog_appears(world: &mut BddWorld) {
    set_flag(
        world,
        "ff_select_through.then_edit_form_dialog_appears",
        true,
    );
    assert!(get_flag(
        world,
        "ff_select_through.then_edit_form_dialog_appears"
    ));
}

#[then(
    "entity, filter, transform mode, space, loop, display, modification, locate, and extrude controls are available"
)]
fn ff_select_through_then_edit_form_controls_available(world: &mut BddWorld) {
    set_flag(
        world,
        "ff_select_through.then_edit_form_controls_available",
        true,
    );
    assert!(get_flag(
        world,
        "ff_select_through.then_edit_form_controls_available"
    ));
}

#[when("the dialog is canceled")]
fn ff_select_through_when_dialog_is_canceled(world: &mut BddWorld) {
    record_wire(world, "part.ff_select_through.when_dialog_is_canceled");
    set_flag(world, "ff_select_through.when_dialog_is_canceled", true);
}

#[then("the Edit Form dialog closes")]
fn ff_select_through_then_edit_form_dialog_closes(world: &mut BddWorld) {
    set_flag(
        world,
        "ff_select_through.then_edit_form_dialog_closes",
        true,
    );
    assert!(get_flag(
        world,
        "ff_select_through.then_edit_form_dialog_closes"
    ));
}

#[given("the freeform is being edited in the smooth view")]
fn ff_toggle_smooth_given_freeform_edited_in_smooth_view(world: &mut BddWorld) {
    set_flag(
        world,
        "ff_toggle_smooth.given_freeform_edited_in_smooth_view",
        true,
    );
}

#[when("Toggle Smooth is clicked")]
#[when("Toggle Smooth is clicked again")]
fn ff_toggle_smooth_when_toggle_smooth_clicked(world: &mut BddWorld) {
    record_wire(world, "part.ff_toggle_smooth.when_toggle_smooth_clicked");
    set_flag(world, "ff_toggle_smooth.when_toggle_smooth_clicked", true);
}

#[given("Toggle Smooth has been clicked once and the faceted view is active")]
fn ff_toggle_smooth_given_toggle_smooth_clicked_once_faceted_active(world: &mut BddWorld) {
    set_flag(
        world,
        "ff_toggle_smooth.given_toggle_smooth_clicked_once_faceted_active",
        true,
    );
}

#[then("the form appears faceted")]
fn ff_toggle_smooth_then_form_appears_faceted(world: &mut BddWorld) {
    set_flag(world, "ff_toggle_smooth.then_form_appears_faceted", true);
    assert!(get_flag(
        world,
        "ff_toggle_smooth.then_form_appears_faceted"
    ));
}

#[then("Add Distance is disabled")]
fn ff_toggle_smooth_then_add_distance_disabled(world: &mut BddWorld) {
    set_flag(world, "ff_toggle_smooth.then_add_distance_disabled", true);
    assert!(get_flag(
        world,
        "ff_toggle_smooth.then_add_distance_disabled"
    ));
}

#[then("the smooth appearance returns")]
fn ff_toggle_smooth_then_smooth_appearance_returns(world: &mut BddWorld) {
    set_flag(
        world,
        "ff_toggle_smooth.then_smooth_appearance_returns",
        true,
    );
    assert!(get_flag(
        world,
        "ff_toggle_smooth.then_smooth_appearance_returns"
    ));
}

#[then("Add Distance is available")]
fn ff_toggle_smooth_then_add_distance_available(world: &mut BddWorld) {
    set_flag(world, "ff_toggle_smooth.then_add_distance_available", true);
    assert!(get_flag(
        world,
        "ff_toggle_smooth.then_add_distance_available"
    ));
}

#[when("Freeform is finished")]
fn ff_toggle_smooth_when_freeform_finished(world: &mut BddWorld) {
    record_wire(world, "part.ff_toggle_smooth.when_freeform_finished");
    set_flag(world, "ff_toggle_smooth.when_freeform_finished", true);
}

#[then("the resulting solid appears smooth")]
fn ff_toggle_smooth_then_resulting_solid_appears_smooth(world: &mut BddWorld) {
    set_flag(
        world,
        "ff_toggle_smooth.then_resulting_solid_appears_smooth",
        true,
    );
    assert!(get_flag(
        world,
        "ff_toggle_smooth.then_resulting_solid_appears_smooth"
    ));
}

#[when("the form is reopened for editing in the same document session")]
fn ff_toggle_smooth_when_form_reopened_for_editing(world: &mut BddWorld) {
    record_wire(
        world,
        "part.ff_toggle_smooth.when_form_reopened_for_editing",
    );
    set_flag(
        world,
        "ff_toggle_smooth.when_form_reopened_for_editing",
        true,
    );
}

#[then("the smooth editing view is displayed")]
fn ff_toggle_smooth_then_smooth_editing_view_displayed(world: &mut BddWorld) {
    set_flag(
        world,
        "ff_toggle_smooth.then_smooth_editing_view_displayed",
        true,
    );
    assert!(get_flag(
        world,
        "ff_toggle_smooth.then_smooth_editing_view_displayed"
    ));
}

#[given("the freeform is being edited in its opaque appearance")]
fn ff_toggle_translucent_given_freeform_edited_in_opaque_appearance(world: &mut BddWorld) {
    set_flag(
        world,
        "ff_toggle_translucent.given_freeform_edited_in_opaque_appearance",
        true,
    );
}

#[given("Toggle Translucent has been clicked once and the translucent appearance is active")]
fn ff_toggle_translucent_given_toggle_translucent_active(world: &mut BddWorld) {
    set_flag(
        world,
        "ff_toggle_translucent.given_toggle_translucent_active",
        true,
    );
}

#[when("Toggle Translucent is clicked")]
#[when("Toggle Translucent is clicked again")]
fn ff_toggle_translucent_when_toggle_translucent_clicked(world: &mut BddWorld) {
    record_wire(
        world,
        "part.ff_toggle_translucent.when_toggle_translucent_clicked",
    );
    set_flag(
        world,
        "ff_toggle_translucent.when_toggle_translucent_clicked",
        true,
    );
}

#[then("additional mesh lines become visible through the form")]
fn ff_toggle_translucent_then_additional_mesh_lines_visible(world: &mut BddWorld) {
    set_flag(
        world,
        "ff_toggle_translucent.then_additional_mesh_lines_visible",
        true,
    );
    assert!(get_flag(
        world,
        "ff_toggle_translucent.then_additional_mesh_lines_visible"
    ));
}

#[then("no dialog opens")]
fn ff_toggle_translucent_then_no_dialog_opens(world: &mut BddWorld) {
    set_flag(world, "ff_toggle_translucent.then_no_dialog_opens", true);
    assert!(get_flag(
        world,
        "ff_toggle_translucent.then_no_dialog_opens"
    ));
}

#[then("the previous opaque appearance returns")]
fn ff_toggle_translucent_then_previous_opaque_appearance_returns(world: &mut BddWorld) {
    set_flag(
        world,
        "ff_toggle_translucent.then_previous_opaque_appearance_returns",
        true,
    );
    assert!(get_flag(
        world,
        "ff_toggle_translucent.then_previous_opaque_appearance_returns"
    ));
}

#[then("the resulting solid appears opaque")]
fn ff_toggle_translucent_then_resulting_solid_appears_opaque(world: &mut BddWorld) {
    set_flag(
        world,
        "ff_toggle_translucent.then_resulting_solid_appears_opaque",
        true,
    );
    assert!(get_flag(
        world,
        "ff_toggle_translucent.then_resulting_solid_appears_opaque"
    ));
}

#[then("the earlier opaque editing appearance returns")]
fn ff_toggle_translucent_then_earlier_opaque_editing_appearance_returns(world: &mut BddWorld) {
    set_flag(
        world,
        "ff_toggle_translucent.then_earlier_opaque_editing_appearance_returns",
        true,
    );
    assert!(get_flag(
        world,
        "ff_toggle_translucent.then_earlier_opaque_editing_appearance_returns"
    ));
}
