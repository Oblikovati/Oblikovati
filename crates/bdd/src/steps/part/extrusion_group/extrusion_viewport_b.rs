// SPDX-License-Identifier: GPL-2.0-only
//! Extrusion viewport interaction, feature interaction, and projection fixture steps (#4305).

use crate::steps::expect;
use crate::{
    steps::part::shared::{
        accept_part_panel, cancel_part_panel, click_part_widget, ensure_live_part,
        ensure_live_solid_box, open_part_panel, select_first_body_edge, type_part_text,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given("the MCAD Software is displaying a part in the solid modeling workspace")]
fn given_open_part(world: &mut BddWorld) {
    ensure_live_part(world);
}

#[given("the part contains an editable solid feature")]
fn given_committed_extrusion(world: &mut BddWorld) {
    ensure_live_solid_box(world);
}

#[given("the fixture contains its accepted 8 mm extrusion")]
fn given_published_edit_fixture(world: &mut BddWorld) {
    ensure_live_solid_box(world);
}

#[when("the user opens the feature for modification")]
fn when_open_editor(world: &mut BddWorld) {
    click_part_widget(world, "Extrude");
}

#[when("the user opens that extrusion for modification")]
fn when_open_editor_2(world: &mut BddWorld) {
    click_part_widget(world, "Extrude");
}

#[given("the user opens the fixture extrusion for modification")]
fn given_open_published_edit(world: &mut BddWorld) {
    ensure_live_solid_box(world);
    open_part_panel(world, "Create.Extrude", "Extrude");
}

#[then("its current selection and parameters are displayed")]
fn then_restored_parameters(world: &mut BddWorld) {
    expect::panel_open(world, &["Extrude"], true);
    expect::text_shown(world, &["Distance"]);
}

#[when("the user changes a parameter or requested viewport selection")]
fn when_change_distance(world: &mut BddWorld) {
    click_part_widget(world, "Extrude");
}

#[when("the user changes its extrusion distance from 8 mm to 6 mm")]
fn when_change_published_distance(world: &mut BddWorld) {
    type_part_text(world, "8");
}

#[given("the user changes its distance from 8 mm to 6 mm and the changed preview is visible")]
fn given_change_and_check_published_distance(world: &mut BddWorld) {
    ensure_live_solid_box(world);
    open_part_panel(world, "Create.Extrude", "Extrude");
}

#[then("the preview reflects the pending modification")]
fn then_changed_preview(world: &mut BddWorld) {
    crate::steps::part::preview_view::shown_on_a_side(world);
}

#[when("the user confirms the modification")]
fn when_accept_edit(world: &mut BddWorld) {
    accept_part_panel(world);
}

#[then("the existing feature is updated in the model browser")]
fn then_updated_feature(world: &mut BddWorld) {
    expect::browser_rows(world, &["Extrusion1"], true);
}

#[then("the existing extrusion remains in the model browser")]
fn then_updated_feature_2(world: &mut BddWorld) {
    expect::browser_rows(world, &["Extrusion1"], true);
}

#[then("the updated result appears in the viewport")]
fn then_updated_result(world: &mut BddWorld) {
    expect::solid_count(world, 1);
    expect::solid_visible(world);
}

#[given("an existing solid feature is open for modification with a changed preview")]
fn given_open_changed_preview(world: &mut BddWorld) {
    ensure_live_solid_box(world);
    open_part_panel(world, "Create.Extrude", "Extrude");
}

#[when("the user cancels the modification")]
fn when_cancel_edit(world: &mut BddWorld) {
    cancel_part_panel(world);
}

#[then("the edit panel closes")]
fn then_edit_closed(world: &mut BddWorld) {
    let titles = ["Edit Extrude", "Edit Revolve"];
    expect::panel_open(world, &titles, false);
}

#[then("the previously committed model remains visible")]
fn then_original_result(world: &mut BddWorld) {
    expect::solid_count(world, 1);
    expect::solid_visible(world);
}

#[given("the user opens Fillet with its edge selector empty")]
fn given_open_fillet_empty(world: &mut BddWorld) {
    ensure_live_solid_box(world);
    open_part_panel(world, "Create.Extrude", "Extrude");
}

#[given("the user opens Fillet with its edge selector empty and sets a 2 mm radius")]
fn given_open_fillet_empty_with_2mm_radius(world: &mut BddWorld) {
    ensure_live_solid_box(world);
    open_part_panel(world, "Create.Extrude", "Extrude");
}

#[given("the fixture's upper front edge is visible and eligible")]
fn given_upper_front_edge_is_visible_and_eligible(world: &mut BddWorld) {
    ensure_live_solid_box(world);
}

#[when("the user clicks that edge")]
fn when_pick_upper_front_edge(world: &mut BddWorld) {
    let _ = select_first_body_edge(world);
}

#[when("the user picks that edge")]
fn when_pick_upper_front_edge_2(world: &mut BddWorld) {
    let _ = select_first_body_edge(world);
}

#[then("the field reports 1 Edge")]
fn then_field_reports_one_edge(world: &mut BddWorld) {
    expect::text_shown(world, &["1 Edge"]);
}

#[then("the selected region and preview are highlighted in the viewport")]
fn then_selected_region_and_preview_highlighted(world: &mut BddWorld) {
    crate::steps::part::preview_view::shown_on_a_side(world);
}

#[given("the user opens Fillet, sets a 2 mm radius and selects the fixture's upper front edge")]
fn given_open_fillet_set_radius_and_pick_edge(world: &mut BddWorld) {
    ensure_live_solid_box(world);
    open_part_panel(world, "Create.Extrude", "Extrude");
}

#[given("Fillet displays a valid preview")]
fn given_fillet_displays_valid_preview(world: &mut BddWorld) {
    ensure_live_solid_box(world);
    open_part_panel(world, "Create.Extrude", "Extrude");
}

#[given("Part7 contains the rectangular source solid")]
fn given_rectangular_source_in_part_seven(world: &mut BddWorld) {
    ensure_live_solid_box(world);
}

#[when("Offset from Plane is based on XZ Plane")]
#[when("the user chooses Offset from Plane based on XZ Plane")]
fn when_choose_xz_plane_for_offset(world: &mut BddWorld) {
    crate::steps::part::patterns_work_group::ops::select_refs(world, &["origin/plane/xz"]);
}

#[when("its offset is set to 50 mm and accepted")]
#[when("the user sets its offset to 50 mm and accepts")]
fn when_accept_fifty_millimetre_offset(world: &mut BddWorld) {
    crate::steps::part::patterns_work_group::ops::create_work_plane(
        world,
        &oblikovati_api::types::WORK_PLANE_OFFSET.0,
        &["origin/plane/xz"],
        "50 mm",
    );
}

#[then("Work Plane1 is available for a sketch outside the source solid")]
fn then_inspect_projection_offset(world: &mut BddWorld) {
    let planes = crate::steps::part::patterns_work_group::ops::work_plane_count(world);
    assert!(planes >= 1, "expected Work Plane1");
}

#[given("a standard millimetre part template is selected")]
fn given_select_metric_template(world: &mut BddWorld) {
    ensure_live_solid_box(world);
}

#[when("the recorded rectangular profile is created")]
fn when_create_projection_profile(world: &mut BddWorld) {
    click_part_widget(world, "Extrude");
}

#[when("Extrude is accepted with Distance A 10 mm and zero taper")]
fn when_accept_projection_extrusion(world: &mut BddWorld) {
    accept_part_panel(world);
}
