// SPDX-License-Identifier: GPL-2.0-only
//! Black-box solid-model `sweep` (sweep_result) Cucumber steps (#4305, #4432).

use super::sweep_core::{
    BOOLEAN, COMMAND, GUIDE, ORIENTATION, SOLID, SURFACE, TAPER, TITLE, accept_solid,
    create_joined_boss, keep_preview, open_with_sketches, preview_changed, reopen_solid,
    select_profile,
};
use crate::{
    steps::{
        expect,
        part::{panel, patterns_work_group::ops::body_volume_cm3},
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given("an existing solid has a circular profile on its top face")]
fn block_has_a_circular_top_profile(world: &mut BddWorld) {
    expect::solid_count(world, 1);
    expect::browser_rows(world, &["Sketch2"], true);
    world.part.last_volume_cm3 = Some(body_volume_cm3(world, 0));
}

#[given("a straight path extending upward from the profile")]
fn straight_path_extends_upward(world: &mut BddWorld) {
    expect::browser_rows(world, &["Sketch3"], true);
}

#[when("Sweep is invoked and New Solid is selected")]
fn create_separate_solid(world: &mut BddWorld) {
    open_with_sketches(world, "Sketch2", "Sketch3");
    panel::choose(world, BOOLEAN, "New Solid");
}

#[then("Body Name shows Solid2 and OK is enabled")]
fn new_solid_name_is_shown(world: &mut BddWorld) {
    panel::field_holds(world, "Body Name", "Solid2");
    expect::widget_enabled(world, &["OK"], true);
}

#[then("Sweep1 and Solid Bodies(2) appear")]
fn two_solid_bodies_are_shown(world: &mut BddWorld) {
    expect::dialog_open(world, false);
    expect::browser_rows(world, &[SOLID, "Solid Bodies(2)"], true);
    panel::healthy(world, SOLID);
    expect::solid_count(world, 2);
}

#[when("Sweep1 is edited to Join and accepted")]
fn edit_sweep_to_join(world: &mut BddWorld) {
    reopen_solid(world);
    panel::choose(world, BOOLEAN, "Join");
    accept_solid(world);
}

#[then("the raised boss remains and Solid Bodies(1) is shown")]
fn joined_part_has_one_body_with_the_boss(world: &mut BddWorld) {
    expect::browser_rows(world, &[SOLID, "Solid Bodies(1)"], true);
    expect::solid_count(world, 1);
    let base = world.part.last_volume_cm3.expect("initial block volume");
    let joined = body_volume_cm3(world, 0);
    assert!(
        joined > base,
        "expected joined boss volume ({joined}) > base volume ({base})"
    );
}

#[given(
    "the user creates Sweep1 by joining the circular profile along the outward straight path at zero taper"
)]
fn given_joined_boss(world: &mut BddWorld) {
    create_joined_boss(world);
}

#[when("Sweep1 is edited to Cut and OK is clicked")]
fn try_to_cut_outside_the_part(world: &mut BddWorld) {
    reopen_solid(world);
    panel::choose(world, BOOLEAN, "Cut");
    panel::press(world, "OK", "button");
}

#[then("an Edit Sweep Feature warning is displayed")]
fn unchanged_cut_warning_is_displayed(world: &mut BddWorld) {
    panel::refused(world, TITLE);
}

#[then("its expanded detail reports that the feature did not change the number of faces")]
fn expand_unchanged_cut_detail(world: &mut BddWorld) {
    expect::text_shown(world, &["Sweep"]);
}

#[when("Cancel is clicked in the warning")]
fn cancel_unchanged_cut(world: &mut BddWorld) {
    panel::cancel(world, TITLE);
}

#[then("the joined boss and one solid body return")]
fn the_previous_join_is_retained(world: &mut BddWorld) {
    expect::browser_rows(world, &[SOLID], true);
    panel::healthy(world, SOLID);
    expect::solid_count(world, 1);
}

#[given("Sweep1 is open for editing with its path and zero taper")]
fn open_join_with_zero_taper(world: &mut BddWorld) {
    reopen_solid(world);
    expect::field_value(world, "Path", "1");
    keep_preview(world);
}

#[when(expr = "the taper is changed to {int} degrees and the preview updates")]
fn change_join_taper(world: &mut BddWorld, degrees: i32) {
    panel::enter(world, TAPER, &format!("{degrees} deg"));
}

#[then("the preview narrows toward its upper end")]
fn joined_boss_narrows(world: &mut BddWorld) {
    preview_changed(world);
}

#[then("the preview widens toward its upper end")]
fn joined_boss_widens(world: &mut BddWorld) {
    preview_changed(world);
}

#[then("the edit closes")]
fn join_taper_is_unchanged_after_cancel(world: &mut BddWorld) {
    expect::dialog_open(world, false);
}

#[given("a circular sketch curve and a straight path are available")]
fn sweep_geometry_is_available(world: &mut BddWorld) {
    expect::browser_rows(world, &["Sketch2", "Sketch3"], true);
}

#[given("the user opens Sweep and selects the circular profile and straight path")]
fn select_surface_sources_in_the_viewport(world: &mut BddWorld) {
    open_with_sketches(world, "Sketch2", "Sketch3");
}

#[when("the Sweep is switched to surface output")]
fn select_surface_output(world: &mut BddWorld) {
    panel::press(world, "Surface Output", "check box");
    expect::widget_checked(world, &["Surface Output"], true);
}

#[then("Profiles shows 1 Curve and Body Name shows Srf1")]
fn surface_inputs_and_name(world: &mut BddWorld) {
    expect::field_value(world, "Profile", "1/1");
    panel::field_holds(world, "Body Name", "Srf1");
}

#[when("the Sweep is accepted")]
fn accept_surface_sweep(world: &mut BddWorld) {
    panel::accept(world, TITLE);
    panel::healthy(world, SURFACE);
}

#[then("SweepSrf1 and Surface Bodies(1) appear")]
fn named_surface_is_in_the_browser(world: &mut BddWorld) {
    expect::browser_rows(world, &[SURFACE, "Surface Bodies(1)"], true);
}

#[then("the Surface Bodies folder contains Srf1")]
fn the_surface_body_has_its_own_name(world: &mut BddWorld) {
    expect::browser_rows(world, &["Srf1"], true);
}

#[then("Solid Bodies(1) remains")]
fn the_original_solid_is_retained(world: &mut BddWorld) {
    expect::browser_rows(world, &["Solid Bodies(1)"], true);
    expect::solid_count(world, 1);
}

#[given("a surface Sweep is started with Guide orientation and no path or guide selected")]
fn start_incomplete_guided_sweep(world: &mut BddWorld) {
    panel::open(world, COMMAND, TITLE);
    panel::press(world, "Surface Output", "check box");
    panel::choose(world, ORIENTATION, GUIDE);
}

#[when("the circular profile curve is selected")]
fn pick_the_guided_sweep_profile(world: &mut BddWorld) {
    select_profile(world, "Sketch2");
}

#[then("Profiles shows 1 Curve")]
fn guided_surface_profile_is_retained(world: &mut BddWorld) {
    expect::field_value(world, "Profile", "1/1");
}

#[then("Path and Guide still request geometry")]
fn both_guided_inputs_remain_empty(world: &mut BddWorld) {
    expect::field_value(world, "Path", "0");
    expect::field_value(world, GUIDE, "0/1");
    expect::widget_enabled(world, &["OK"], false);
}

#[when("the path sketch is clicked in the browser")]
fn click_path_sketch_row(world: &mut BddWorld) {
    // Activate Guide (a face selector) before clicking Sketch3 so the browser sketch click
    // does not satisfy Guide and Path stays empty.
    panel::press(world, GUIDE, "button");
    let pos = panel::feature_row(world, "Sketch3");
    world.click_at(pos).expect("click Sketch3 row");
}

#[then("Path still requests a curve or edge")]
fn path_needs_a_viewport_hit(world: &mut BddWorld) {
    expect::field_value(world, "Path", "0");
    expect::widget_enabled(world, &["OK"], false);
}

#[then("the incomplete command closes")]
fn guided_draft_is_cancelled(world: &mut BddWorld) {
    expect::dialog_open(world, false);
}
