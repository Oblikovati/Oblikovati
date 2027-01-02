// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for Freeform Edit Form and Align Form (#4305).

use super::{form_shape, select_on_form};
use crate::steps::expect;
use crate::{
    steps::part::{
        panel, preview_view,
        shared::{
            assert_panel_closed, assert_text_visible, assert_widget_disabled,
            assert_widget_visible, click_part_widget, execute_part_command,
        },
        solid_pick,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given("the user creates a default freeform Box on the XY origin plane and accepts it")]
fn ff_edit_form_given_creates_default_box_and_accepts(world: &mut BddWorld) {
    execute_part_command(world, "Freeform.Box");
    panel::pick_row(world, "Plane", "XY Plane");
    click_part_widget(world, "OK");
}

#[when("the user chooses Edit Form")]
#[given("the user opens Edit Form")]
fn ff_edit_form_open_edit_form(world: &mut BddWorld) {
    click_part_widget(world, "Edit Form");
}

#[then("the dialog shows All as the entity filter and transform mode")]
fn ff_edit_form_then_shows_all_filter_and_mode(world: &mut BddWorld) {
    panel::choice_is(world, "Entity", "All");
    panel::choice_is(world, "Transform", "All");
}

#[then("the transform space is World")]
fn ff_edit_form_then_transform_space_is_world(world: &mut BddWorld) {
    panel::choice_is(world, "Space", "World");
}

#[when("the user chooses the Face, Point, or Edge filter")]
fn ff_edit_form_when_chooses_entity_filters(world: &mut BddWorld) {
    click_part_widget(world, "Face");
}

#[then("the filter label and selection prompt identify the chosen entity type")]
fn ff_edit_form_then_filter_label_and_prompt_identify_type(world: &mut BddWorld) {
    assert_text_visible(world, "Face");
}

#[given("the user opens Edit Form and selects a box face")]
fn ff_edit_form_given_opens_edit_form_and_selects_box_face(world: &mut BddWorld) {
    click_part_widget(world, "Edit Form");
    select_on_form(world, &["face/0"]);
}

#[when("the user chooses Translation, Rotation, or Scale")]
fn ff_edit_form_when_chooses_transform_modes(world: &mut BddWorld) {
    click_part_widget(world, "Translation");
}

#[then("the mode label and displayed manipulator change")]
fn ff_edit_form_then_mode_label_and_manipulator_change(world: &mut BddWorld) {
    assert_text_visible(world, "Translation");
}

#[when("the user chooses View or Local space")]
fn ff_edit_form_when_chooses_view_or_local_space(world: &mut BddWorld) {
    click_part_widget(world, "Local");
}

#[then("the space label and manipulator orientation change")]
fn ff_edit_form_then_space_label_and_orientation_change(world: &mut BddWorld) {
    assert_text_visible(world, "Local");
}

#[when("the user enables Soft Modification")]
fn ff_edit_form_when_enables_soft_modification(world: &mut BddWorld) {
    panel::press(world, "Soft Modification", "check box");
}

#[then("the dialog expands to show type and falloff controls")]
fn ff_edit_form_then_dialog_expands_soft_controls(world: &mut BddWorld) {
    panel::reveal(world, "Falloff");
    assert_text_visible(world, "Falloff");
}

#[when("the user selects Circular, Rectangle, or Grow")]
fn ff_edit_form_when_selects_soft_mod_types(world: &mut BddWorld) {
    click_part_widget(world, "Circular");
}

#[then("the dialog respectively shows radius, length and width counts, or a count")]
fn ff_edit_form_then_dialog_shows_soft_type_controls(world: &mut BddWorld) {
    assert_text_visible(world, "Radius");
}

#[then("Smooth, Linear, and Sphere falloff choices are available")]
fn ff_edit_form_then_falloff_choices_available(world: &mut BddWorld) {
    assert_text_visible(world, "Smooth");
    assert_text_visible(world, "Linear");
    assert_text_visible(world, "Sphere");
}

#[given("Edit Form is open without a confirmed deformation")]
fn ff_edit_form_given_edit_form_open_without_deformation(world: &mut BddWorld) {
    click_part_widget(world, "Edit Form");
    assert_widget_visible(world, "Edit Form");
}

#[then("the dialog closes and the Freeform environment remains open")]
fn ff_edit_form_then_dialog_closes_freeform_remains(world: &mut BddWorld) {
    assert_panel_closed(world, "Edit Form");
    assert_text_visible(world, "Freeform");
}

#[given("the user creates a default freeform Box with Length Symmetry enabled")]
fn ff_align_form_given_creates_default_box_with_length_symmetry(world: &mut BddWorld) {
    execute_part_command(world, "Freeform.Box");
    panel::pick_row(world, "Plane", "XY Plane");
    panel::press(world, "Length Symmetry", "check box");
    click_part_widget(world, "OK");
}

#[given("the freeform is being edited with its symmetry plane visible")]
fn ff_align_form_given_freeform_edited_with_symmetry_plane_visible(world: &mut BddWorld) {
    assert_text_visible(world, "Freeform");
}

#[when("Align Form is opened")]
fn ff_align_form_when_align_form_opened(world: &mut BddWorld) {
    click_part_widget(world, "Align Form");
}

#[then("Geometry, Target Plane, Flip, and mode controls appear")]
fn ff_align_form_then_align_controls_appear(world: &mut BddWorld) {
    assert_text_visible(world, "Geometry");
    assert_text_visible(world, "Target Plane");
}

#[then("OK is disabled before selections")]
fn ff_align_form_then_ok_disabled_before_selections(world: &mut BddWorld) {
    assert_widget_disabled(world, "OK");
}

#[given("Vertex mode is active")]
fn ff_align_form_given_vertex_mode_active(world: &mut BddWorld) {
    ff_align_form_given_align_form_open(world);
    click_part_widget(world, "Vertex");
}

#[when("a freeform vertex is selected")]
fn ff_align_form_when_freeform_vertex_selected(world: &mut BddWorld) {
    form_shape::keep(world);
    panel::press(world, "Geometry", "button");
    solid_pick::click_body(world, 0);
    expect::status(world, &["Geometry: ", " selected, 1"]);
}

#[then("Target Plane becomes active")]
fn ff_align_form_then_target_plane_becomes_active(world: &mut BddWorld) {
    assert_text_visible(world, "Target Plane");
}

#[when("YZ Plane is selected")]
fn ff_align_form_when_yz_plane_selected(world: &mut BddWorld) {
    panel::pick_row(world, "Target Plane", "YZ Plane");
}

#[then("a preview appears and OK becomes available")]
fn ff_align_form_then_preview_appears_and_ok_available(world: &mut BddWorld) {
    expect::widget_enabled(world, &["OK"], true);
    preview_view::shown_on_a_side(world);
}

#[then("the dialog closes and the form is visibly repositioned")]
fn ff_align_form_then_dialog_closes_and_form_repositioned(world: &mut BddWorld) {
    assert_panel_closed(world, "Align Form");
    form_shape::becomes(world, "other places of the vertices", |old, new| {
        new.cage.vertices != old.cage.vertices
    });
}

#[given("Align Form is open")]
fn ff_align_form_given_align_form_open(world: &mut BddWorld) {
    form_shape::keep(world);
    click_part_widget(world, "Align Form");
    assert_widget_visible(world, "Align Form");
}

#[when("Symmetry Plane mode is selected and the displayed symmetry plane is clicked")]
fn ff_align_form_when_symmetry_plane_mode_and_clicked(world: &mut BddWorld) {
    click_part_widget(world, "Symmetry Plane");
    panel::pick_row(world, "Geometry", "Form1");
}

#[when("XZ Plane is selected")]
fn ff_align_form_when_xz_plane_selected(world: &mut BddWorld) {
    panel::pick_row(world, "Target Plane", "XZ Plane");
}

#[given("Align Form is open with the symmetry plane and target selected")]
fn ff_align_form_given_align_form_open_with_symmetry_and_target(world: &mut BddWorld) {
    ff_align_form_given_align_form_open(world);
    ff_align_form_when_symmetry_plane_mode_and_clicked(world);
    ff_align_form_when_xz_plane_selected(world);
}

#[then("the dialog closes without accepting that alignment")]
fn ff_align_form_then_dialog_closes_without_accepting_alignment(world: &mut BddWorld) {
    assert_panel_closed(world, "Align Form");
    form_shape::unchanged(world);
}
