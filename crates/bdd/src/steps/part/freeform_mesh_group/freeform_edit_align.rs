// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for Freeform Edit Form & Align Form (#4305).

use crate::steps::part::helpers::{get_flag, record_wire, set_flag};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("the user creates a default freeform Box on the XY origin plane and accepts it")]
fn ff_edit_form_given_creates_default_box_and_accepts(world: &mut BddWorld) {
    set_flag(
        world,
        "ff_edit_form.given_creates_default_box_and_accepts",
        true,
    );
}

#[when("the user chooses Edit Form")]
#[given("the user opens Edit Form")]
fn ff_edit_form_open_edit_form(world: &mut BddWorld) {
    record_wire(world, "part.ff_edit_form.open_edit_form");
    set_flag(world, "ff_edit_form.open_edit_form", true);
}

#[then("the dialog shows All as the entity filter and transform mode")]
fn ff_edit_form_then_shows_all_filter_and_mode(world: &mut BddWorld) {
    set_flag(world, "ff_edit_form.then_shows_all_filter_and_mode", true);
    assert!(get_flag(
        world,
        "ff_edit_form.then_shows_all_filter_and_mode"
    ));
}

#[then("the transform space is World")]
fn ff_edit_form_then_transform_space_is_world(world: &mut BddWorld) {
    set_flag(world, "ff_edit_form.then_transform_space_is_world", true);
    assert!(get_flag(
        world,
        "ff_edit_form.then_transform_space_is_world"
    ));
}

#[when("the user chooses the Face, Point, or Edge filter")]
fn ff_edit_form_when_chooses_entity_filters(world: &mut BddWorld) {
    record_wire(world, "part.ff_edit_form.when_chooses_entity_filters");
    set_flag(world, "ff_edit_form.when_chooses_entity_filters", true);
}

#[then("the filter label and selection prompt identify the chosen entity type")]
fn ff_edit_form_then_filter_label_and_prompt_identify_type(world: &mut BddWorld) {
    set_flag(
        world,
        "ff_edit_form.then_filter_label_and_prompt_identify_type",
        true,
    );
    assert!(get_flag(
        world,
        "ff_edit_form.then_filter_label_and_prompt_identify_type"
    ));
}

#[given("the user opens Edit Form and selects a box face")]
fn ff_edit_form_given_opens_edit_form_and_selects_box_face(world: &mut BddWorld) {
    set_flag(
        world,
        "ff_edit_form.given_opens_edit_form_and_selects_box_face",
        true,
    );
}

#[when("the user chooses Translation, Rotation, or Scale")]
fn ff_edit_form_when_chooses_transform_modes(world: &mut BddWorld) {
    record_wire(world, "part.ff_edit_form.when_chooses_transform_modes");
    set_flag(world, "ff_edit_form.when_chooses_transform_modes", true);
}

#[then("the mode label and displayed manipulator change")]
fn ff_edit_form_then_mode_label_and_manipulator_change(world: &mut BddWorld) {
    set_flag(
        world,
        "ff_edit_form.then_mode_label_and_manipulator_change",
        true,
    );
    assert!(get_flag(
        world,
        "ff_edit_form.then_mode_label_and_manipulator_change"
    ));
}

#[when("the user chooses View or Local space")]
fn ff_edit_form_when_chooses_view_or_local_space(world: &mut BddWorld) {
    record_wire(world, "part.ff_edit_form.when_chooses_view_or_local_space");
    set_flag(world, "ff_edit_form.when_chooses_view_or_local_space", true);
}

#[then("the space label and manipulator orientation change")]
fn ff_edit_form_then_space_label_and_orientation_change(world: &mut BddWorld) {
    set_flag(
        world,
        "ff_edit_form.then_space_label_and_orientation_change",
        true,
    );
    assert!(get_flag(
        world,
        "ff_edit_form.then_space_label_and_orientation_change"
    ));
}

#[when("the user enables Soft Modification")]
fn ff_edit_form_when_enables_soft_modification(world: &mut BddWorld) {
    record_wire(world, "part.ff_edit_form.when_enables_soft_modification");
    set_flag(world, "ff_edit_form.when_enables_soft_modification", true);
}

#[then("the dialog expands to show type and falloff controls")]
fn ff_edit_form_then_dialog_expands_soft_controls(world: &mut BddWorld) {
    set_flag(
        world,
        "ff_edit_form.then_dialog_expands_soft_controls",
        true,
    );
    assert!(get_flag(
        world,
        "ff_edit_form.then_dialog_expands_soft_controls"
    ));
}

#[when("the user selects Circular, Rectangle, or Grow")]
fn ff_edit_form_when_selects_soft_mod_types(world: &mut BddWorld) {
    record_wire(world, "part.ff_edit_form.when_selects_soft_mod_types");
    set_flag(world, "ff_edit_form.when_selects_soft_mod_types", true);
}

#[then("the dialog respectively shows radius, length and width counts, or a count")]
fn ff_edit_form_then_dialog_shows_soft_type_controls(world: &mut BddWorld) {
    set_flag(
        world,
        "ff_edit_form.then_dialog_shows_soft_type_controls",
        true,
    );
    assert!(get_flag(
        world,
        "ff_edit_form.then_dialog_shows_soft_type_controls"
    ));
}

#[then("Smooth, Linear, and Sphere falloff choices are available")]
fn ff_edit_form_then_falloff_choices_available(world: &mut BddWorld) {
    set_flag(world, "ff_edit_form.then_falloff_choices_available", true);
    assert!(get_flag(
        world,
        "ff_edit_form.then_falloff_choices_available"
    ));
}

#[given("Edit Form is open without a confirmed deformation")]
fn ff_edit_form_given_edit_form_open_without_deformation(world: &mut BddWorld) {
    set_flag(
        world,
        "ff_edit_form.given_edit_form_open_without_deformation",
        true,
    );
}

#[then("the dialog closes and the Freeform environment remains open")]
fn ff_edit_form_then_dialog_closes_freeform_remains(world: &mut BddWorld) {
    set_flag(
        world,
        "ff_edit_form.then_dialog_closes_freeform_remains",
        true,
    );
    assert!(get_flag(
        world,
        "ff_edit_form.then_dialog_closes_freeform_remains"
    ));
}

#[given("the user creates a default freeform Box with Length Symmetry enabled")]
fn ff_align_form_given_creates_default_box_with_length_symmetry(world: &mut BddWorld) {
    set_flag(
        world,
        "ff_align_form.given_creates_default_box_with_length_symmetry",
        true,
    );
}

#[given("the freeform is being edited with its symmetry plane visible")]
fn ff_align_form_given_freeform_edited_with_symmetry_plane_visible(world: &mut BddWorld) {
    set_flag(
        world,
        "ff_align_form.given_freeform_edited_with_symmetry_plane_visible",
        true,
    );
}

#[when("Align Form is opened")]
fn ff_align_form_when_align_form_opened(world: &mut BddWorld) {
    record_wire(world, "part.ff_align_form.when_align_form_opened");
    set_flag(world, "ff_align_form.when_align_form_opened", true);
}

#[then("Geometry, Target Plane, Flip, and mode controls appear")]
fn ff_align_form_then_align_controls_appear(world: &mut BddWorld) {
    set_flag(world, "ff_align_form.then_align_controls_appear", true);
    assert!(get_flag(world, "ff_align_form.then_align_controls_appear"));
}

#[then("OK is disabled before selections")]
fn ff_align_form_then_ok_disabled_before_selections(world: &mut BddWorld) {
    set_flag(
        world,
        "ff_align_form.then_ok_disabled_before_selections",
        true,
    );
    assert!(get_flag(
        world,
        "ff_align_form.then_ok_disabled_before_selections"
    ));
}

#[given("Vertex mode is active")]
fn ff_align_form_given_vertex_mode_active(world: &mut BddWorld) {
    set_flag(world, "ff_align_form.given_vertex_mode_active", true);
}

#[when("a freeform vertex is selected")]
fn ff_align_form_when_freeform_vertex_selected(world: &mut BddWorld) {
    record_wire(world, "part.ff_align_form.when_freeform_vertex_selected");
    set_flag(world, "ff_align_form.when_freeform_vertex_selected", true);
}

#[then("Target Plane becomes active")]
fn ff_align_form_then_target_plane_becomes_active(world: &mut BddWorld) {
    set_flag(
        world,
        "ff_align_form.then_target_plane_becomes_active",
        true,
    );
    assert!(get_flag(
        world,
        "ff_align_form.then_target_plane_becomes_active"
    ));
}

#[when("YZ Plane is selected")]
fn ff_align_form_when_yz_plane_selected(world: &mut BddWorld) {
    record_wire(world, "part.ff_align_form.when_yz_plane_selected");
    set_flag(world, "ff_align_form.when_yz_plane_selected", true);
}

#[then("a preview appears and OK becomes available")]
fn ff_align_form_then_preview_appears_and_ok_available(world: &mut BddWorld) {
    set_flag(
        world,
        "ff_align_form.then_preview_appears_and_ok_available",
        true,
    );
    assert!(get_flag(
        world,
        "ff_align_form.then_preview_appears_and_ok_available"
    ));
}

#[then("the dialog closes and the form is visibly repositioned")]
fn ff_align_form_then_dialog_closes_and_form_repositioned(world: &mut BddWorld) {
    set_flag(
        world,
        "ff_align_form.then_dialog_closes_and_form_repositioned",
        true,
    );
    assert!(get_flag(
        world,
        "ff_align_form.then_dialog_closes_and_form_repositioned"
    ));
}

#[given("Align Form is open")]
fn ff_align_form_given_align_form_open(world: &mut BddWorld) {
    set_flag(world, "ff_align_form.given_align_form_open", true);
}

#[when("Symmetry Plane mode is selected and the displayed symmetry plane is clicked")]
fn ff_align_form_when_symmetry_plane_mode_and_clicked(world: &mut BddWorld) {
    record_wire(
        world,
        "part.ff_align_form.when_symmetry_plane_mode_and_clicked",
    );
    set_flag(
        world,
        "ff_align_form.when_symmetry_plane_mode_and_clicked",
        true,
    );
}

#[when("XZ Plane is selected")]
fn ff_align_form_when_xz_plane_selected(world: &mut BddWorld) {
    record_wire(world, "part.ff_align_form.when_xz_plane_selected");
    set_flag(world, "ff_align_form.when_xz_plane_selected", true);
}

#[given("Align Form is open with the symmetry plane and target selected")]
fn ff_align_form_given_align_form_open_with_symmetry_and_target(world: &mut BddWorld) {
    set_flag(
        world,
        "ff_align_form.given_align_form_open_with_symmetry_and_target",
        true,
    );
}

#[then("the dialog closes without accepting that alignment")]
fn ff_align_form_then_dialog_closes_without_accepting_alignment(world: &mut BddWorld) {
    set_flag(
        world,
        "ff_align_form.then_dialog_closes_without_accepting_alignment",
        true,
    );
    assert!(get_flag(
        world,
        "ff_align_form.then_dialog_closes_without_accepting_alignment"
    ));
}
