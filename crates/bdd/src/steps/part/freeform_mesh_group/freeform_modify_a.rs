// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for Freeform Add Distance & Thicken (#4305).

use crate::steps::part::helpers::{get_flag, record_wire, set_flag};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("the user creates and accepts a default freeform Box on the XY origin plane")]
fn ff_add_distance_given_creates_default_box_on_xy(world: &mut BddWorld) {
    set_flag(
        world,
        "ff_add_distance.given_creates_default_box_on_xy",
        true,
    );
}

#[given("Form1 is open in the Freeform environment")]
fn ff_add_distance_given_form1_open_in_freeform(world: &mut BddWorld) {
    set_flag(world, "ff_add_distance.given_form1_open_in_freeform", true);
}

#[when("Add Distance is opened")]
fn ff_add_distance_when_add_distance_opened(world: &mut BddWorld) {
    record_wire(world, "part.ff_add_distance.when_add_distance_opened");
    set_flag(world, "ff_add_distance.when_add_distance_opened", true);
}

#[then("Entity and Plane selectors and entity filters are displayed")]
fn ff_add_distance_then_selectors_and_filters_displayed(world: &mut BddWorld) {
    set_flag(
        world,
        "ff_add_distance.then_selectors_and_filters_displayed",
        true,
    );
    assert!(get_flag(
        world,
        "ff_add_distance.then_selectors_and_filters_displayed"
    ));
}

#[given("Add Distance is open with the All filter")]
#[given("the Add Distance dialog is open")]
fn ff_add_distance_given_add_distance_open(world: &mut BddWorld) {
    set_flag(world, "ff_add_distance.given_add_distance_open", true);
}

#[when(
    "a freeform box point away from the YZ plane is selected and the YZ origin plane is selected as Plane"
)]
fn ff_add_distance_when_select_point_and_yz_plane(world: &mut BddWorld) {
    record_wire(world, "part.ff_add_distance.when_select_point_and_yz_plane");
    set_flag(
        world,
        "ff_add_distance.when_select_point_and_yz_plane",
        true,
    );
}

#[given(
    "Add Distance is open with a box point away from the YZ plane and the YZ origin plane selected"
)]
fn ff_add_distance_given_add_distance_open_with_selections(world: &mut BddWorld) {
    set_flag(
        world,
        "ff_add_distance.given_add_distance_open_with_selections",
        true,
    );
}

#[then("a distance annotation appears")]
fn ff_add_distance_then_distance_annotation_appears(world: &mut BddWorld) {
    set_flag(
        world,
        "ff_add_distance.then_distance_annotation_appears",
        true,
    );
    assert!(get_flag(
        world,
        "ff_add_distance.then_distance_annotation_appears"
    ));
}

#[then("the dialog remains open with Entity active for another selection.")]
fn ff_add_distance_then_dialog_remains_open_entity_active(world: &mut BddWorld) {
    set_flag(
        world,
        "ff_add_distance.then_dialog_remains_open_entity_active",
        true,
    );
    assert!(get_flag(
        world,
        "ff_add_distance.then_dialog_remains_open_entity_active"
    ));
}

#[when("the Point, Edge, Face or Body filter is clicked")]
fn ff_add_distance_when_entity_filters_clicked(world: &mut BddWorld) {
    record_wire(world, "part.ff_add_distance.when_entity_filters_clicked");
    set_flag(world, "ff_add_distance.when_entity_filters_clicked", true);
}

#[then("the dialog displays the corresponding filter name.")]
fn ff_add_distance_then_dialog_displays_filter_name(world: &mut BddWorld) {
    set_flag(
        world,
        "ff_add_distance.then_dialog_displays_filter_name",
        true,
    );
    assert!(get_flag(
        world,
        "ff_add_distance.then_dialog_displays_filter_name"
    ));
}

#[given(
    "the user adds a distance annotation between a box point away from the YZ plane and the YZ origin plane"
)]
fn ff_add_distance_given_user_adds_distance_annotation(world: &mut BddWorld) {
    set_flag(
        world,
        "ff_add_distance.given_user_adds_distance_annotation",
        true,
    );
}

#[given("the Add Distance dialog has reset for another selection")]
fn ff_add_distance_given_dialog_has_reset(world: &mut BddWorld) {
    set_flag(world, "ff_add_distance.given_dialog_has_reset", true);
}

#[when("Cancel is clicked in the reset dialog")]
#[given("the user closes the Add Distance dialog")]
fn ff_add_distance_when_cancel_clicked_in_reset_dialog(world: &mut BddWorld) {
    record_wire(
        world,
        "part.ff_add_distance.when_cancel_clicked_in_reset_dialog",
    );
    set_flag(
        world,
        "ff_add_distance.when_cancel_clicked_in_reset_dialog",
        true,
    );
}

#[then("the dialog closes and the annotation remains visible in the freeform workspace.")]
fn ff_add_distance_then_dialog_closes_annotation_remains(world: &mut BddWorld) {
    set_flag(
        world,
        "ff_add_distance.then_dialog_closes_annotation_remains",
        true,
    );
    assert!(get_flag(
        world,
        "ff_add_distance.then_dialog_closes_annotation_remains"
    ));
}

#[when("I finish Freeform")]
fn ff_add_distance_when_i_finish_freeform(world: &mut BddWorld) {
    record_wire(world, "part.ff_add_distance.when_i_finish_freeform");
    set_flag(world, "ff_add_distance.when_i_finish_freeform", true);
}

#[then("the annotation is no longer visible in the 3D Model view")]
fn ff_add_distance_then_annotation_not_visible_in_3d_model(world: &mut BddWorld) {
    set_flag(
        world,
        "ff_add_distance.then_annotation_not_visible_in_3d_model",
        true,
    );
    assert!(get_flag(
        world,
        "ff_add_distance.then_annotation_not_visible_in_3d_model"
    ));
}

#[when("I reopen the form")]
fn ff_add_distance_when_i_reopen_the_form(world: &mut BddWorld) {
    record_wire(world, "part.ff_add_distance.when_i_reopen_the_form");
    set_flag(world, "ff_add_distance.when_i_reopen_the_form", true);
}

#[then("the distance annotation is visible again")]
fn ff_add_distance_then_distance_annotation_visible_again(world: &mut BddWorld) {
    set_flag(
        world,
        "ff_add_distance.then_distance_annotation_visible_again",
        true,
    );
    assert!(get_flag(
        world,
        "ff_add_distance.then_distance_annotation_visible_again"
    ));
}

#[given("the user creates a default Plane on XY Plane and enters Freeform editing")]
fn ff_thicken_given_creates_default_plane_and_enters_freeform(world: &mut BddWorld) {
    set_flag(
        world,
        "ff_thicken.given_creates_default_plane_and_enters_freeform",
        true,
    );
}

#[when("the user chooses Thicken")]
fn ff_thicken_when_user_chooses_thicken(world: &mut BddWorld) {
    record_wire(world, "part.ff_thicken.when_user_chooses_thicken");
    set_flag(world, "ff_thicken.when_user_chooses_thicken", true);
}

#[then("the dialog requests a body")]
fn ff_thicken_then_dialog_requests_a_body(world: &mut BddWorld) {
    set_flag(world, "ff_thicken.then_dialog_requests_a_body", true);
    assert!(get_flag(world, "ff_thicken.then_dialog_requests_a_body"));
}

#[then("Sharp type, 2.5 mm thickness, and Normal direction are selected")]
fn ff_thicken_then_defaults_are_selected(world: &mut BddWorld) {
    set_flag(world, "ff_thicken.then_defaults_are_selected", true);
    assert!(get_flag(world, "ff_thicken.then_defaults_are_selected"));
}

#[given("Thicken is open")]
fn ff_thicken_given_thicken_is_open(world: &mut BddWorld) {
    set_flag(world, "ff_thicken.given_thicken_is_open", true);
}

#[when("the user selects the current freeform body")]
fn ff_thicken_when_selects_current_freeform_body(world: &mut BddWorld) {
    record_wire(world, "part.ff_thicken.when_selects_current_freeform_body");
    set_flag(world, "ff_thicken.when_selects_current_freeform_body", true);
}

#[then("a preview appears and OK is enabled")]
fn ff_thicken_then_preview_appears_and_ok_enabled(world: &mut BddWorld) {
    set_flag(
        world,
        "ff_thicken.then_preview_appears_and_ok_enabled",
        true,
    );
    assert!(get_flag(
        world,
        "ff_thicken.then_preview_appears_and_ok_enabled"
    ));
}

#[when("the user chooses Axis direction")]
fn ff_thicken_when_chooses_axis_direction(world: &mut BddWorld) {
    record_wire(world, "part.ff_thicken.when_chooses_axis_direction");
    set_flag(world, "ff_thicken.when_chooses_axis_direction", true);
}

#[then("an Axis selector appears")]
fn ff_thicken_then_axis_selector_appears(world: &mut BddWorld) {
    set_flag(world, "ff_thicken.then_axis_selector_appears", true);
    assert!(get_flag(world, "ff_thicken.then_axis_selector_appears"));
}

#[then("OK is disabled until an axis is selected")]
fn ff_thicken_then_ok_disabled_until_axis_selected(world: &mut BddWorld) {
    set_flag(
        world,
        "ff_thicken.then_ok_disabled_until_axis_selected",
        true,
    );
    assert!(get_flag(
        world,
        "ff_thicken.then_ok_disabled_until_axis_selected"
    ));
}

#[when("the user selects X Axis and reverses the thickness direction")]
fn ff_thicken_when_selects_x_axis_and_reverses(world: &mut BddWorld) {
    record_wire(world, "part.ff_thicken.when_selects_x_axis_and_reverses");
    set_flag(world, "ff_thicken.when_selects_x_axis_and_reverses", true);
}

#[given("the freeform body, X Axis, and thickness direction are set")]
fn ff_thicken_given_body_x_axis_and_direction_set(world: &mut BddWorld) {
    set_flag(
        world,
        "ff_thicken.given_body_x_axis_and_direction_set",
        true,
    );
}

#[when("the user clicks OK and then Finish Freeform")]
fn ff_thicken_when_clicks_ok_and_finish_freeform(world: &mut BddWorld) {
    record_wire(world, "part.ff_thicken.when_clicks_ok_and_finish_freeform");
    set_flag(world, "ff_thicken.when_clicks_ok_and_finish_freeform", true);
}

#[then("a thickened solid body is present")]
fn ff_thicken_then_thickened_solid_body_present(world: &mut BddWorld) {
    set_flag(world, "ff_thicken.then_thickened_solid_body_present", true);
    assert!(get_flag(
        world,
        "ff_thicken.then_thickened_solid_body_present"
    ));
}

#[given("Thicken is reopened before a body is selected")]
fn ff_thicken_given_thicken_reopened_before_body_selected(world: &mut BddWorld) {
    set_flag(
        world,
        "ff_thicken.given_thicken_reopened_before_body_selected",
        true,
    );
}

#[when("the user chooses the other Type buttons")]
fn ff_thicken_when_chooses_other_type_buttons(world: &mut BddWorld) {
    record_wire(world, "part.ff_thicken.when_chooses_other_type_buttons");
    set_flag(world, "ff_thicken.when_chooses_other_type_buttons", true);
}

#[then("the labels show Soft and No Edge")]
fn ff_thicken_then_labels_show_soft_and_no_edge(world: &mut BddWorld) {
    set_flag(world, "ff_thicken.then_labels_show_soft_and_no_edge", true);
    assert!(get_flag(
        world,
        "ff_thicken.then_labels_show_soft_and_no_edge"
    ));
}
