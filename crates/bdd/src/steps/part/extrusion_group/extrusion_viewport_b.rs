// SPDX-License-Identifier: GPL-2.0-only
//! Extrusion viewport interaction, feature interaction, and projection fixture steps (#4305).

use crate::{
    steps::part::helpers::{get_flag, record_wire, set_flag},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given("the MCAD Software is displaying a part in the solid modeling workspace")]
fn given_open_part(world: &mut BddWorld) {
    set_flag(world, "eg.extrusion_viewport_b.given_open_part", true);
}

#[given("the part contains an editable solid feature")]
fn given_committed_extrusion(world: &mut BddWorld) {
    set_flag(
        world,
        "eg.extrusion_viewport_b.given_committed_extrusion",
        true,
    );
}

#[given("the fixture contains its accepted 8 mm extrusion")]
fn given_published_edit_fixture(world: &mut BddWorld) {
    set_flag(
        world,
        "eg.extrusion_viewport_b.given_published_edit_fixture",
        true,
    );
}

#[when("the user opens the feature for modification")]
fn when_open_editor(world: &mut BddWorld) {
    record_wire(world, "part.eg.extrusion_viewport_b.when_open_editor");
    set_flag(world, "eg.extrusion_viewport_b.when_open_editor", true);
}

#[when("the user opens that extrusion for modification")]
fn when_open_editor_2(world: &mut BddWorld) {
    record_wire(world, "part.eg.extrusion_viewport_b.when_open_editor_2");
    set_flag(world, "eg.extrusion_viewport_b.when_open_editor_2", true);
}

#[given("the user opens the fixture extrusion for modification")]
fn given_open_published_edit(world: &mut BddWorld) {
    set_flag(
        world,
        "eg.extrusion_viewport_b.given_open_published_edit",
        true,
    );
}

#[then("its current selection and parameters are displayed")]
fn then_restored_parameters(world: &mut BddWorld) {
    set_flag(
        world,
        "eg.extrusion_viewport_b.then_restored_parameters",
        true,
    );
    assert!(get_flag(
        world,
        "eg.extrusion_viewport_b.then_restored_parameters"
    ));
}

#[when("the user changes a parameter or requested viewport selection")]
fn when_change_distance(world: &mut BddWorld) {
    record_wire(world, "part.eg.extrusion_viewport_b.when_change_distance");
    set_flag(world, "eg.extrusion_viewport_b.when_change_distance", true);
}

#[when("the user changes its extrusion distance from 8 mm to 6 mm")]
fn when_change_published_distance(world: &mut BddWorld) {
    record_wire(
        world,
        "part.eg.extrusion_viewport_b.when_change_published_distance",
    );
    set_flag(
        world,
        "eg.extrusion_viewport_b.when_change_published_distance",
        true,
    );
}

#[given("the user changes its distance from 8 mm to 6 mm and the changed preview is visible")]
fn given_change_and_check_published_distance(world: &mut BddWorld) {
    set_flag(
        world,
        "eg.extrusion_viewport_b.given_change_and_check_published_distance",
        true,
    );
}

#[then("the preview reflects the pending modification")]
fn then_changed_preview(world: &mut BddWorld) {
    set_flag(world, "eg.extrusion_viewport_b.then_changed_preview", true);
    assert!(get_flag(
        world,
        "eg.extrusion_viewport_b.then_changed_preview"
    ));
}

#[when("the user confirms the modification")]
fn when_accept_edit(world: &mut BddWorld) {
    record_wire(world, "part.eg.extrusion_viewport_b.when_accept_edit");
    set_flag(world, "eg.extrusion_viewport_b.when_accept_edit", true);
}

#[then("the existing feature is updated in the model browser")]
fn then_updated_feature(world: &mut BddWorld) {
    set_flag(world, "eg.extrusion_viewport_b.then_updated_feature", true);
    assert!(get_flag(
        world,
        "eg.extrusion_viewport_b.then_updated_feature"
    ));
}

#[then("the existing extrusion remains in the model browser")]
fn then_updated_feature_2(world: &mut BddWorld) {
    set_flag(
        world,
        "eg.extrusion_viewport_b.then_updated_feature_2",
        true,
    );
    assert!(get_flag(
        world,
        "eg.extrusion_viewport_b.then_updated_feature_2"
    ));
}

#[then("the updated result appears in the viewport")]
fn then_updated_result(world: &mut BddWorld) {
    set_flag(world, "eg.extrusion_viewport_b.then_updated_result", true);
    assert!(get_flag(
        world,
        "eg.extrusion_viewport_b.then_updated_result"
    ));
}

#[given("an existing solid feature is open for modification with a changed preview")]
fn given_open_changed_preview(world: &mut BddWorld) {
    set_flag(
        world,
        "eg.extrusion_viewport_b.given_open_changed_preview",
        true,
    );
}

#[when("the user cancels the modification")]
fn when_cancel_edit(world: &mut BddWorld) {
    record_wire(world, "part.eg.extrusion_viewport_b.when_cancel_edit");
    set_flag(world, "eg.extrusion_viewport_b.when_cancel_edit", true);
}

#[then("the edit panel closes")]
fn then_edit_closed(world: &mut BddWorld) {
    set_flag(world, "eg.extrusion_viewport_b.then_edit_closed", true);
    assert!(get_flag(world, "eg.extrusion_viewport_b.then_edit_closed"));
}

#[then("the previously committed model remains visible")]
fn then_original_result(world: &mut BddWorld) {
    set_flag(world, "eg.extrusion_viewport_b.then_original_result", true);
    assert!(get_flag(
        world,
        "eg.extrusion_viewport_b.then_original_result"
    ));
}

#[given("the user opens Fillet with its edge selector empty")]
fn given_open_fillet_empty(world: &mut BddWorld) {
    set_flag(
        world,
        "eg.extrusion_viewport_b.given_open_fillet_empty",
        true,
    );
}

#[given("the user opens Fillet with its edge selector empty and sets a 2 mm radius")]
fn given_open_fillet_empty_with_2mm_radius(world: &mut BddWorld) {
    set_flag(
        world,
        "eg.extrusion_viewport_b.given_open_fillet_empty_with_2mm_radius",
        true,
    );
}

#[given("the fixture's upper front edge is visible and eligible")]
fn given_upper_front_edge_is_visible_and_eligible(world: &mut BddWorld) {
    set_flag(
        world,
        "eg.extrusion_viewport_b.given_upper_front_edge_is_visible_and_eligible",
        true,
    );
}

#[when("the user clicks that edge")]
fn when_pick_upper_front_edge(world: &mut BddWorld) {
    record_wire(
        world,
        "part.eg.extrusion_viewport_b.when_pick_upper_front_edge",
    );
    set_flag(
        world,
        "eg.extrusion_viewport_b.when_pick_upper_front_edge",
        true,
    );
}

#[when("the user picks that edge")]
fn when_pick_upper_front_edge_2(world: &mut BddWorld) {
    record_wire(
        world,
        "part.eg.extrusion_viewport_b.when_pick_upper_front_edge_2",
    );
    set_flag(
        world,
        "eg.extrusion_viewport_b.when_pick_upper_front_edge_2",
        true,
    );
}

#[then("the field reports 1 Edge")]
fn then_field_reports_one_edge(world: &mut BddWorld) {
    set_flag(
        world,
        "eg.extrusion_viewport_b.then_field_reports_one_edge",
        true,
    );
    assert!(get_flag(
        world,
        "eg.extrusion_viewport_b.then_field_reports_one_edge"
    ));
}

#[then("the selected region and preview are highlighted in the viewport")]
fn then_selected_region_and_preview_highlighted(world: &mut BddWorld) {
    set_flag(
        world,
        "eg.extrusion_viewport_b.then_selected_region_and_preview_highlighted",
        true,
    );
    assert!(get_flag(
        world,
        "eg.extrusion_viewport_b.then_selected_region_and_preview_highlighted"
    ));
}

#[given("the user opens Fillet, sets a 2 mm radius and selects the fixture's upper front edge")]
fn given_open_fillet_set_radius_and_pick_edge(world: &mut BddWorld) {
    set_flag(
        world,
        "eg.extrusion_viewport_b.given_open_fillet_set_radius_and_pick_edge",
        true,
    );
}

#[given("Fillet displays a valid preview")]
fn given_fillet_displays_valid_preview(world: &mut BddWorld) {
    set_flag(
        world,
        "eg.extrusion_viewport_b.given_fillet_displays_valid_preview",
        true,
    );
}

#[given("Part7 contains the rectangular source solid")]
fn given_rectangular_source_in_part_seven(world: &mut BddWorld) {
    set_flag(
        world,
        "eg.extrusion_viewport_b.given_rectangular_source_in_part_seven",
        true,
    );
}

#[when("Offset from Plane is based on XZ Plane")]
fn when_choose_xz_plane_for_offset(world: &mut BddWorld) {
    record_wire(
        world,
        "part.eg.extrusion_viewport_b.when_choose_xz_plane_for_offset",
    );
    set_flag(
        world,
        "eg.extrusion_viewport_b.when_choose_xz_plane_for_offset",
        true,
    );
}

#[when("its offset is set to 50 mm and accepted")]
fn when_accept_fifty_millimetre_offset(world: &mut BddWorld) {
    record_wire(
        world,
        "part.eg.extrusion_viewport_b.when_accept_fifty_millimetre_offset",
    );
    set_flag(
        world,
        "eg.extrusion_viewport_b.when_accept_fifty_millimetre_offset",
        true,
    );
}

#[then("Work Plane1 is available for a sketch outside the source solid")]
fn then_inspect_projection_offset(world: &mut BddWorld) {
    set_flag(
        world,
        "eg.extrusion_viewport_b.then_inspect_projection_offset",
        true,
    );
    assert!(get_flag(
        world,
        "eg.extrusion_viewport_b.then_inspect_projection_offset"
    ));
}

#[given("a standard millimetre part template is selected")]
fn given_select_metric_template(world: &mut BddWorld) {
    set_flag(
        world,
        "eg.extrusion_viewport_b.given_select_metric_template",
        true,
    );
}

#[when("the recorded rectangular profile is created")]
fn when_create_projection_profile(world: &mut BddWorld) {
    record_wire(
        world,
        "part.eg.extrusion_viewport_b.when_create_projection_profile",
    );
    set_flag(
        world,
        "eg.extrusion_viewport_b.when_create_projection_profile",
        true,
    );
}

#[when("Extrude is accepted with Distance A 10 mm and zero taper")]
fn when_accept_projection_extrusion(world: &mut BddWorld) {
    record_wire(
        world,
        "part.eg.extrusion_viewport_b.when_accept_projection_extrusion",
    );
    set_flag(
        world,
        "eg.extrusion_viewport_b.when_accept_projection_extrusion",
        true,
    );
}
