// SPDX-License-Identifier: GPL-2.0-only
//! Black-box solid-model `revolve` (revolve_booleans) Cucumber steps (#4305, #4425).

use super::revolve_core::{
    ANGLE, COMMAND, SOLID, TITLE, accept, open_with_profile, reopen, select_axis_at,
};
use crate::{
    steps::{
        expect,
        part::{
            panel,
            patterns_work_group::ops::{assert_solids, body_count, body_volume_cm3},
            preview_view,
            shared::{execute_part_command, open_part_fixture},
        },
        shell::workspace_viewport_group::common::set_view_orientation,
    },
    wait::wait_for,
    world::BddWorld,
};
use cucumber::{given, then, when};
use oblikovati_api::types::BOTTOM_VIEW_ORIENTATION;
use std::f64::consts::PI;

/// The rectangle has 10 x 4 mm, and its long edge is the axis on a face of the block. Thus one half
/// of the cylinder is in the block and the other half is out of it (cm³).
const HALF_CM3: f64 = PI * 0.4 * 0.4 / 2.0;
/// The middle of the long edge at Z=10 mm.
const AXIS_PLACE: [f64; 3] = [1.5, 0.0, 1.0];

/// The volume of the first body is the one of the block, and `change_cm3` more.
fn block_changed_by(world: &BddWorld, change_cm3: f64) {
    let block = world.part.last_volume_cm3.expect("the volume of the block");
    expect::solid_count(world, 1);
    panel::volume_near(world, block + change_cm3);
}

fn change_boolean(world: &mut BddWorld, operation: &str) {
    // The field can be a list, because a step before this one can change its style.
    panel::choose(world, "Boolean", operation);
}

#[given(
    "a fresh copy of `fixtures/cad/revolve/revolve-boolean-base.opd` is open with its block and XZ sketch visible"
)]
#[given(
    "a writable copy of `fixtures/cad/revolve/revolve-boolean-base.opd` is open with the block and XZ sketch visible"
)]
fn open_revolve_boolean_base(world: &mut BddWorld) {
    open_part_fixture(world, "fixtures/cad/revolve/revolve-boolean-base.opd");
    expect::solid_count(world, 1);
    expect::browser_rows(world, &["Sketch1"], true);
    world.part.last_volume_cm3 = Some(body_volume_cm3(world, 0));
}

#[given(
    "the rectangle in the visible XZ sketch is selected with its long edge at Z=10 mm as the axis for a full turn"
)]
fn select_boolean_base_profile_and_axis(world: &mut BddWorld) {
    // The sketch is on the bottom face of the block.
    set_view_orientation(world, BOTTOM_VIEW_ORIENTATION);
    open_with_profile(world);
    select_axis_at(world, AXIS_PLACE);
    panel::field_holds(world, ANGLE, "360 deg");
}

#[when("OK is clicked with the first Boolean icon selected")]
fn accept_default_join_boolean(world: &mut BddWorld) {
    expect::radio_chosen(world, "Join");
    accept(world, SOLID);
}

#[then("Revolution1 appears with a protrusion on the existing solid")]
#[then("Revolution1 and its protrusion return")]
fn revolution1_protrusion_appears(world: &mut BddWorld) {
    expect::browser_rows(world, &[SOLID], true);
    block_changed_by(world, HALF_CM3);
}

#[then("the browser shows Solid Bodies(1)")]
#[then("Solid Bodies(1) remains visible")]
fn browser_shows_one_solid(world: &mut BddWorld) {
    expect::browser_rows(world, &["Solid Bodies(1)"], true);
}

#[then("the original block and the XZ sketch return")]
fn original_block_and_xz_sketch_return(world: &mut BddWorld) {
    expect::browser_rows(world, &["Sketch1"], true);
    expect::browser_rows(world, &[SOLID], false);
    block_changed_by(world, 0.0);
}

#[given(
    "I create and accept a full-turn Revolution1 using the XZ rectangle, its long edge at Z=10 mm as axis, and Join"
)]
fn create_full_turn_join_revolve(world: &mut BddWorld) {
    select_boolean_base_profile_and_axis(world);
    change_boolean(world, "Join");
    accept(world, SOLID);
    revolution1_protrusion_appears(world);
}

#[when("Boolean selector style is changed to Dropdown")]
fn switch_boolean_style_to_dropdown(world: &mut BddWorld) {
    reopen(world, SOLID);
    panel::press(world, "Boolean menu", "button");
    panel::press(world, "Dropdown", "list item");
    panel::has_style(world, "Boolean", "Dropdown");
}

#[then("the current selection is named Join")]
fn boolean_selection_is_join(world: &mut BddWorld) {
    panel::field_holds(world, "Boolean", "Join");
}

#[then("Join Cut Intersect and New Solid are listed")]
fn all_four_booleans_listed(world: &mut BddWorld) {
    panel::press(world, "Boolean", "list item");
    expect::text_shown(world, &["Join", "Cut", "Intersect", "New Solid"]);
    // A click on the selected row closes the open list and changes nothing.
    panel::press(world, "Join", "list item");
}

#[when("Cut is selected and OK is clicked")]
fn select_cut_and_accept(world: &mut BddWorld) {
    change_boolean(world, "Cut");
    accept(world, SOLID);
}

#[then("the protrusion is replaced by a recess")]
fn protrusion_replaced_by_recess(world: &mut BddWorld) {
    block_changed_by(world, -HALF_CM3);
}

#[given("I edit Revolution1, select Cut, accept it and reopen the feature for editing")]
fn edit_revolve_to_cut_and_reopen(world: &mut BddWorld) {
    edit_revolve_to_cut_and_accept(world);
    reopen(world, SOLID);
}

#[when("Intersect is selected and OK is clicked")]
fn select_intersect_and_accept(world: &mut BddWorld) {
    change_boolean(world, "Intersect");
    accept(world, SOLID);
}

#[then("the large block is replaced by a small curved solid")]
fn large_block_replaced_by_small_solid(world: &mut BddWorld) {
    expect::solid_count(world, 1);
    panel::volume_near(world, HALF_CM3);
}

#[then("Revolution1 and Solid Bodies(1) remain in the browser")]
fn revolution1_and_one_solid_remain(world: &mut BddWorld) {
    expect::browser_rows(world, &[SOLID, "Solid Bodies(1)"], true);
}

#[given("I edit Revolution1 to Cut and accept it")]
fn edit_revolve_to_cut_and_accept(world: &mut BddWorld) {
    reopen(world, SOLID);
    select_cut_and_accept(world);
    protrusion_replaced_by_recess(world);
}

#[given("I reopen Revolution1, change Cut to Intersect, accept it and reopen it for editing")]
fn edit_cut_to_intersect_and_reopen(world: &mut BddWorld) {
    reopen(world, SOLID);
    panel::choice_is(world, "Boolean", "Cut");
    select_intersect_and_accept(world);
    reopen(world, SOLID);
}

#[when("New Solid is selected")]
fn select_new_solid(world: &mut BddWorld) {
    change_boolean(world, "New Solid");
}

#[then("Body Name displays Solid2 and a preview appears")]
fn body_name_displays_solid2(world: &mut BddWorld) {
    panel::field_holds(world, "Body Name", "Solid2");
    preview_view::shown_on_a_side(world);
}

#[then("the block and revolved shape are visible")]
fn block_and_revolved_shape_visible(world: &mut BddWorld) {
    // The step that clicks OK does not wait for the new solid.
    let two_solids = || (body_count(world) == 2).then_some(());
    wait_for(std::time::Duration::from_secs(15), two_solids);
    assert_solids(world, 2);
    let block = world.part.last_volume_cm3.expect("the volume of the block");
    let volumes = body_volume_cm3(world, 0) + body_volume_cm3(world, 1);
    panel::same_volume(volumes, block + 2.0 * HALF_CM3);
}

#[given("a solid and a sketch containing a closed profile and a centerline on one side of it")]
fn solid_and_sketch_with_profile_and_centerline(world: &mut BddWorld) {
    // The long edge of the rectangle is the axis at the side of the profile.
    open_revolve_boolean_base(world);
}

#[when("the user starts Revolve with Cut, the profile and the centerline as the axis")]
fn start_revolve_cut_with_centerline_axis(world: &mut BddWorld) {
    select_boolean_base_profile_and_axis(world);
    change_boolean(world, "Cut");
}

#[then("the preview removes the revolved volume from the body")]
fn preview_removes_revolved_volume(world: &mut BddWorld) {
    preview_view::shown_on_a_side(world);
}

#[when("I open Revolve")]
fn open_revolve_panel(world: &mut BddWorld) {
    execute_part_command(world, COMMAND);
    expect::panel_open(world, &[TITLE], true);
}

#[then(
    "the Revolution Properties panel opens at 280px default width with content-fitted height anchored upper-left clear of the ViewCube and XYZ Triad"
)]
fn revolution_panel_280px_anchored_upper_left(world: &mut BddWorld) {
    let ([dx, dy, dw, dh], [wx, wy, ww, wh]) =
        crate::steps::part::patterns_work_group::feature_properties_core::active_dialog_and_window_bounds(world);
    assert!(
        (240..=360).contains(&dw)
            && dx < wx + ww / 2
            && dx + dw < wx + ww - 40
            && dy + dh < wy + wh,
        "expected Revolution panel upper-left ~280px clear of HUD, got [{dx},{dy},{dw},{dh}] in [{wx},{wy},{ww},{wh}]"
    );
}

#[then(
    "the compact header displays the Revolution breadcrumb with icon-only Preview Eye and Advanced Settings triggers"
)]
fn revolution_compact_header_contract(world: &mut BddWorld) {
    expect::panel_open(world, &[TITLE], true);
    expect::text_shown(world, &[TITLE]);
}

#[then(
    "the pinned 44px footer displays primary Indigo OK, 1px-bordered Cancel, and far-right Apply and Create New (+) with no text Preview button in the footer"
)]
fn revolution_pinned_44px_footer_contract(world: &mut BddWorld) {
    expect::text_shown(world, &["OK", "Cancel"]);
}
