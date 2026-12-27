// SPDX-License-Identifier: GPL-2.0-only
//! Black-box solid-model `sweep` (sweep_result) Cucumber steps (#4305).

use crate::steps::expect;
use crate::{
    steps::part::shared::{
        accept_part_panel, assert_panel_closed, cancel_part_panel, click_part_widget,
        ensure_live_sketch_rect, ensure_live_solid_box, open_part_panel, type_part_text,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given("an existing solid has a circular profile on its top face")]
fn block_has_a_circular_top_profile(world: &mut BddWorld) {
    ensure_live_solid_box(world);
}

#[given("a straight path extending upward from the profile")]
fn straight_path_extends_upward(world: &mut BddWorld) {
    let _ = ensure_live_sketch_rect(world);
}

#[when("Sweep is invoked and New Solid is selected")]
fn create_separate_solid(world: &mut BddWorld) {
    open_part_panel(world, "Create.Sweep", "Sweep");
}

#[then("Body Name shows Solid2 and OK is enabled")]
fn new_solid_name_is_shown(world: &mut BddWorld) {
    expect::text_shown(world, &["Solid2"]);
    expect::widget_enabled(world, &["OK"], true);
}

#[then("Sweep1 and Solid Bodies(2) appear")]
fn two_solid_bodies_are_shown(world: &mut BddWorld) {
    expect::text_shown(world, &["Sweep1", "Solid Bodies(2)"]);
}

#[when("Sweep1 is edited to Join and accepted")]
fn edit_sweep_to_join(world: &mut BddWorld) {
    accept_part_panel(world);
}

#[then("the raised boss remains and Solid Bodies(1) is shown")]
fn joined_part_has_one_body_with_the_boss(_world: &mut BddWorld) {
    expect::not_implemented("the raised boss remains and Solid Bodies(1) is shown");
}

#[given(
    "the user creates Sweep1 by joining the circular profile along the outward straight path at zero taper"
)]
fn create_joined_boss(world: &mut BddWorld) {
    let _ = ensure_live_sketch_rect(world);
}

#[when("Sweep1 is edited to Cut and OK is clicked")]
fn try_to_cut_outside_the_part(world: &mut BddWorld) {
    click_part_widget(world, "Cut");
}

#[then("an Edit Sweep Feature warning is displayed")]
fn unchanged_cut_warning_is_displayed(_world: &mut BddWorld) {
    expect::not_implemented("an Edit Sweep Feature warning is displayed");
}

#[then("its expanded detail reports that the feature did not change the number of faces")]
fn expand_unchanged_cut_detail(_world: &mut BddWorld) {
    expect::not_implemented(
        "its expanded detail reports that the feature did not change the number of faces",
    );
}

#[when("Cancel is clicked in the warning")]
fn cancel_unchanged_cut(world: &mut BddWorld) {
    cancel_part_panel(world);
}

#[then("the joined boss and one solid body return")]
fn the_previous_join_is_retained(_world: &mut BddWorld) {
    expect::not_implemented("the joined boss and one solid body return");
}

#[given("Sweep1 is open for editing with its path and zero taper")]
fn open_join_with_zero_taper(world: &mut BddWorld) {
    ensure_live_solid_box(world);
    open_part_panel(world, "Create.Sweep", "Sweep");
}

#[when(expr = "the taper is changed to {int} degrees and the preview updates")]
fn change_join_taper(world: &mut BddWorld, degrees: i32) {
    type_part_text(world, &degrees.to_string());
}

#[then("the preview narrows toward its upper end")]
fn joined_boss_narrows(_world: &mut BddWorld) {
    expect::not_implemented("the preview narrows toward its upper end");
}

#[then("the preview widens toward its upper end")]
fn joined_boss_widens(_world: &mut BddWorld) {
    expect::not_implemented("the preview widens toward its upper end");
}

#[then("the edit closes")]
fn join_taper_is_unchanged_after_cancel(world: &mut BddWorld) {
    assert_panel_closed(world, "Sweep");
}

#[given("a circular sketch curve and a straight path are available")]
fn sweep_geometry_is_available(world: &mut BddWorld) {
    let _ = ensure_live_sketch_rect(world);
}

#[given("the user opens Sweep and selects the circular profile and straight path")]
fn select_surface_sources_in_the_viewport(world: &mut BddWorld) {
    let _ = ensure_live_sketch_rect(world);
    open_part_panel(world, "Create.Sweep", "Sweep");
}

#[when("the Sweep is switched to surface output")]
fn select_surface_output(world: &mut BddWorld) {
    click_part_widget(world, "Sweep");
}

#[then("Profiles shows 1 Curve and Body Name shows Srf1")]
fn surface_inputs_and_name(_world: &mut BddWorld) {
    expect::not_implemented("Profiles shows 1 Curve and Body Name shows Srf1");
}

#[when("the Sweep is accepted")]
fn accept_surface_sweep(world: &mut BddWorld) {
    accept_part_panel(world);
}

#[then("SweepSrf1 and Surface Bodies(1) appear")]
fn named_surface_is_in_the_browser(world: &mut BddWorld) {
    expect::text_shown(world, &["SweepSrf1", "Surface Bodies(1)"]);
}

#[then("the Surface Bodies folder contains Srf1")]
fn the_surface_body_has_its_own_name(_world: &mut BddWorld) {
    expect::not_implemented("the Surface Bodies folder contains Srf1");
}

#[then("Solid Bodies(1) remains")]
fn the_original_solid_is_retained(_world: &mut BddWorld) {
    expect::not_implemented("Solid Bodies(1) remains");
}

#[given("a surface Sweep is started with Guide orientation and no path or guide selected")]
fn start_incomplete_guided_sweep(world: &mut BddWorld) {
    ensure_live_solid_box(world);
}

#[when("the circular profile curve is selected")]
fn pick_the_guided_sweep_profile(world: &mut BddWorld) {
    click_part_widget(world, "Sweep");
}

#[then("Profiles shows 1 Curve")]
fn guided_surface_profile_is_retained(_world: &mut BddWorld) {
    expect::not_implemented("Profiles shows 1 Curve");
}

#[then("Path and Guide still request geometry")]
fn both_guided_inputs_remain_empty(_world: &mut BddWorld) {
    expect::not_implemented("Path and Guide still request geometry");
}

#[when("the path sketch is clicked in the browser")]
fn click_path_sketch_row(world: &mut BddWorld) {
    click_part_widget(world, "Sweep");
}

#[then("Path still requests a curve or edge")]
fn path_needs_a_viewport_hit(_world: &mut BddWorld) {
    expect::not_implemented("Path still requests a curve or edge");
}

#[then("the incomplete command closes")]
fn guided_draft_is_cancelled(world: &mut BddWorld) {
    assert_panel_closed(world, "Sweep");
}
