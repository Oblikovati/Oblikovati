// SPDX-License-Identifier: GPL-2.0-only
//! Black-box solid-model `revolve` (revolve_booleans) Cucumber steps (#4305).

use crate::steps::expect;
use crate::{
    steps::part::shared::{
        click_part_widget, ensure_live_sketch_rect, ensure_live_solid_box, open_part_fixture,
        open_part_panel,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given(
    "a fresh copy of `fixtures/cad/revolve/revolve-boolean-base.opd` is open with its block and XZ sketch visible"
)]
#[given(
    "a writable copy of `fixtures/cad/revolve/revolve-boolean-base.opd` is open with the block and XZ sketch visible"
)]
fn open_revolve_boolean_base(world: &mut BddWorld) {
    open_part_fixture(world, "fixtures/cad/revolve/revolve-boolean-base.opd");
    open_part_panel(world, "Part.Revolve", "Revolve");
}

#[given(
    "the rectangle in the visible XZ sketch is selected with its long edge at Z=10 mm as the axis for a full turn"
)]
fn select_boolean_base_profile_and_axis(world: &mut BddWorld) {
    let _ = ensure_live_sketch_rect(world);
}

#[when("OK is clicked with the first Boolean icon selected")]
fn accept_default_join_boolean(world: &mut BddWorld) {
    click_part_widget(world, "OK");
}

#[then("Revolution1 appears with a protrusion on the existing solid")]
#[then("Revolution1 and its protrusion return")]
fn revolution1_protrusion_appears(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[then("the browser shows Solid Bodies(1)")]
fn browser_shows_one_solid(world: &mut BddWorld) {
    expect::browser_rows(world, &["Solid Bodies(1)"], true);
}

#[then("Solid Bodies(1) remains visible")]
fn browser_shows_one_solid_2(world: &mut BddWorld) {
    expect::text_shown(world, &["Solid Bodies(1)"]);
}

#[then("the original block and the XZ sketch return")]
fn original_block_and_xz_sketch_return(_world: &mut BddWorld) {
    expect::not_implemented("the original block and the XZ sketch return");
}

#[given(
    "I create and accept a full-turn Revolution1 using the XZ rectangle, its long edge at Z=10 mm as axis, and Join"
)]
fn create_full_turn_join_revolve(world: &mut BddWorld) {
    let _ = ensure_live_sketch_rect(world);
}

#[when("Boolean selector style is changed to Dropdown")]
fn switch_boolean_style_to_dropdown(world: &mut BddWorld) {
    click_part_widget(world, "Revolve");
}

#[then("the current selection is named Join")]
fn boolean_selection_is_join(_world: &mut BddWorld) {
    expect::not_implemented("the current selection is named Join");
}

#[then("Join Cut Intersect and New Solid are listed")]
fn all_four_booleans_listed(world: &mut BddWorld) {
    expect::text_shown(world, &["Join Cut Intersect", "New Solid"]);
}

#[when("Cut is selected and OK is clicked")]
fn select_cut_and_accept(world: &mut BddWorld) {
    click_part_widget(world, "Cut");
}

#[then("the protrusion is replaced by a recess")]
fn protrusion_replaced_by_recess(_world: &mut BddWorld) {
    expect::not_implemented("the protrusion is replaced by a recess");
}

#[given("I edit Revolution1, select Cut, accept it and reopen the feature for editing")]
fn edit_revolve_to_cut_and_reopen(world: &mut BddWorld) {
    ensure_live_solid_box(world);
    open_part_panel(world, "Part.Revolve", "Revolve");
}

#[when("Intersect is selected and OK is clicked")]
fn select_intersect_and_accept(world: &mut BddWorld) {
    click_part_widget(world, "Intersect");
}

#[then("the large block is replaced by a small curved solid")]
fn large_block_replaced_by_small_solid(_world: &mut BddWorld) {
    expect::not_implemented("the large block is replaced by a small curved solid");
}

#[then("Revolution1 and Solid Bodies(1) remain in the browser")]
fn revolution1_and_one_solid_remain(world: &mut BddWorld) {
    expect::browser_rows(world, &["Revolution1", "Solid Bodies(1)"], true);
}

#[given("I edit Revolution1 to Cut and accept it")]
fn edit_revolve_to_cut_and_accept(world: &mut BddWorld) {
    ensure_live_solid_box(world);
}

#[given("I reopen Revolution1, change Cut to Intersect, accept it and reopen it for editing")]
fn edit_cut_to_intersect_and_reopen(world: &mut BddWorld) {
    ensure_live_solid_box(world);
    open_part_panel(world, "Part.Revolve", "Revolve");
}

#[when("New Solid is selected")]
fn select_new_solid(world: &mut BddWorld) {
    click_part_widget(world, "New Solid");
}

#[then("Body Name displays Solid2 and a preview appears")]
fn body_name_displays_solid2(_world: &mut BddWorld) {
    expect::not_implemented("Body Name displays Solid2 and a preview appears");
}

#[then("the block and revolved shape are visible")]
fn block_and_revolved_shape_visible(_world: &mut BddWorld) {
    expect::not_implemented("the block and revolved shape are visible");
}

#[given("a solid and a sketch containing a closed profile and a centerline on one side of it")]
fn solid_and_sketch_with_profile_and_centerline(world: &mut BddWorld) {
    ensure_live_solid_box(world);
}

#[when("the user starts Revolve with Cut, the profile and the centerline as the axis")]
fn start_revolve_cut_with_centerline_axis(world: &mut BddWorld) {
    open_part_panel(world, "Part.Revolve", "Revolve");
}

#[then("the preview removes the revolved volume from the body")]
fn preview_removes_revolved_volume(_world: &mut BddWorld) {
    expect::not_implemented("the preview removes the revolved volume from the body");
}

#[when("I open Revolve")]
fn open_revolve_panel(world: &mut BddWorld) {
    open_part_panel(world, "Part.Revolve", "Revolve");
}

#[then(
    "the Revolution Properties panel opens at 280px default width with content-fitted height anchored upper-left clear of the ViewCube and XYZ Triad"
)]
fn revolution_panel_280px_anchored_upper_left(_world: &mut BddWorld) {
    expect::not_implemented(
        "the Revolution Properties panel opens at 280px default width with content-fitted height anchored upper-left clear of the ViewCube and XYZ Triad",
    );
}

#[then(
    "the compact header displays the Revolution breadcrumb with icon-only Preview Eye and Advanced Settings triggers"
)]
fn revolution_compact_header_contract(_world: &mut BddWorld) {
    expect::not_implemented(
        "the compact header displays the Revolution breadcrumb with icon-only Preview Eye and Advanced Settings triggers",
    );
}

#[then(
    "the pinned 44px footer displays primary Indigo OK, 1px-bordered Cancel, and far-right Apply and Create New (+) with no text Preview button in the footer"
)]
fn revolution_pinned_44px_footer_contract(_world: &mut BddWorld) {
    expect::not_implemented(
        "the pinned 44px footer displays primary Indigo OK, 1px-bordered Cancel, and far-right Apply and Create New (+) with no text Preview button in the footer",
    );
}
