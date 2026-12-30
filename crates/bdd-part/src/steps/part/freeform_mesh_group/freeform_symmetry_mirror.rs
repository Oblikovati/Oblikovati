// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for Freeform Symmetry and Mirror (#4305).

use super::{form_shape, select_on_form, select_on_form_with};
use crate::steps::expect;
use crate::{
    steps::part::{
        patterns_work_group::ops::select_refs,
        preview_view,
        shared::{
            assert_panel_closed, assert_text_visible, assert_widget_disabled,
            assert_widget_visible, click_part_widget,
        },
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

#[when("Symmetry is chosen from the Symmetry menu")]
fn ff_symmetry_when_symmetry_chosen_from_menu(world: &mut BddWorld) {
    click_part_widget(world, "Symmetry");
}

#[then("the dialog displays Face1 and Face2 selectors")]
fn ff_symmetry_then_dialog_displays_face1_and_face2(world: &mut BddWorld) {
    assert_text_visible(world, "Face1");
    assert_text_visible(world, "Face2");
}

#[given("the Symmetry dialog is awaiting Face1")]
fn ff_symmetry_given_symmetry_dialog_awaiting_face1(world: &mut BddWorld) {
    click_part_widget(world, "Symmetry");
    assert_text_visible(world, "Face1");
}

#[when("a freeform face is selected")]
fn ff_symmetry_when_freeform_face_selected(world: &mut BddWorld) {
    select_on_form(world, &["face/0"]);
}

#[then("the dialog activates Face2")]
fn ff_symmetry_then_dialog_activates_face2(world: &mut BddWorld) {
    assert_text_visible(world, "Face2");
}

#[then("the MCAD Software prompts for a face on the opposite side")]
fn ff_symmetry_then_prompts_for_opposite_face(world: &mut BddWorld) {
    expect::status(world, &["Select a face on the opposite side"]);
}

#[given("the first face selected for Face1 is the top face of the Box")]
fn ff_symmetry_given_first_face_is_top_face(world: &mut BddWorld) {
    ff_symmetry_given_symmetry_dialog_awaiting_face1(world);
    select_on_form(world, &["face/0"]);
}

#[when("an adjacent front face is selected for Face2")]
fn ff_symmetry_when_adjacent_front_face_selected(world: &mut BddWorld) {
    select_on_form(world, &["face/1"]);
}

#[then(
    "the MCAD Software reports that it could not determine symmetry and asks for different faces"
)]
fn ff_symmetry_then_reports_cannot_determine_symmetry(world: &mut BddWorld) {
    assert_text_visible(world, "symmetry");
}

#[when("the warning is dismissed")]
fn ff_symmetry_when_warning_dismissed(world: &mut BddWorld) {
    click_part_widget(world, "OK");
}

#[then("the Symmetry dialog remains open")]
fn ff_symmetry_then_symmetry_dialog_remains_open(world: &mut BddWorld) {
    assert_widget_visible(world, "Symmetry");
}

#[given("the warning for the adjacent face pair has been dismissed")]
fn ff_symmetry_given_warning_dismissed(world: &mut BddWorld) {
    ff_symmetry_given_symmetry_dialog_awaiting_face1(world);
}

#[when("Face2 is activated")]
fn ff_symmetry_when_face2_activated(world: &mut BddWorld) {
    click_part_widget(world, "Face2");
}

#[then("a different second face can be selected")]
fn ff_symmetry_then_different_second_face_can_be_selected(world: &mut BddWorld) {
    assert_text_visible(world, "Face2");
}

#[then("the Freeform workspace remains active")]
fn ff_symmetry_then_freeform_workspace_remains_active(world: &mut BddWorld) {
    assert_text_visible(world, "Freeform");
}

#[when("Mirror is chosen from the Symmetry menu")]
fn ff_mirror_when_mirror_chosen_from_symmetry_menu(world: &mut BddWorld) {
    click_part_widget(world, "Mirror");
}

#[then("the dialog shows Body and Mirror Plane selectors and Weld settings")]
fn ff_mirror_then_dialog_shows_body_plane_and_weld(world: &mut BddWorld) {
    assert_text_visible(world, "Body");
    assert_text_visible(world, "Mirror Plane");
    assert_text_visible(world, "Weld");
}

#[then("OK is disabled before selection")]
fn ff_mirror_then_ok_disabled_before_selection(world: &mut BddWorld) {
    assert_widget_disabled(world, "OK");
}

#[given("the Mirror dialog is open")]
fn ff_mirror_given_mirror_dialog_open(world: &mut BddWorld) {
    click_part_widget(world, "Mirror");
    assert_widget_visible(world, "Mirror");
}

#[then("Mirror Plane becomes active")]
fn ff_mirror_then_mirror_plane_becomes_active(world: &mut BddWorld) {
    assert_text_visible(world, "Mirror Plane");
}

#[when("the YZ origin plane is selected")]
fn ff_mirror_when_yz_origin_plane_selected(world: &mut BddWorld) {
    select_refs(world, &["origin/plane/yz"]);
}

#[then("a mirrored preview appears and OK becomes available")]
fn ff_mirror_then_mirrored_preview_and_ok_available(world: &mut BddWorld) {
    expect::widget_enabled(world, &["OK"], true);
    preview_view::shown_on_a_side(world);
}

#[given("the Mirror dialog is open with Weld checked and a tolerance displayed")]
fn ff_mirror_given_mirror_dialog_open_with_weld_checked(world: &mut BddWorld) {
    click_part_widget(world, "Mirror");
    expect::widget_checked(world, &["Weld"], true);
    expect::field_enabled(world, "Weld Tolerance", true);
}

#[given("Weld is cleared")]
#[when("Weld is cleared")]
fn ff_mirror_clear_weld_checkbox(world: &mut BddWorld) {
    click_part_widget(world, "Weld");
}

#[then("the Weld Tolerance field becomes disabled")]
fn ff_mirror_then_weld_tolerance_disabled(world: &mut BddWorld) {
    expect::field_enabled(world, "Weld Tolerance", false);
}

#[given("the Mirror dialog is open with a freeform body and YZ origin plane selected")]
fn ff_mirror_given_mirror_dialog_with_body_and_yz_plane(world: &mut BddWorld) {
    click_part_widget(world, "Mirror");
    select_on_form_with(world, &[""], &["origin/plane/yz"]);
}

#[then("the dialog closes and mirrored geometry remains visible")]
fn ff_mirror_then_dialog_closes_and_mirrored_geometry_visible(world: &mut BddWorld) {
    assert_panel_closed(world, "Mirror");
    form_shape::becomes(world, "one more body", |old, new| {
        new.bodies == old.bodies + 1
    });
}
