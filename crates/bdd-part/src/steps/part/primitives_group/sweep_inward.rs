// SPDX-License-Identifier: GPL-2.0-only
//! Black-box solid-model `sweep` inward cut/intersect, preview eye, and guided surface steps
//! (#4305, #4432).

use super::sweep_core::{
    BOOLEAN, GUIDE, ORIENTATION, SOLID, SURFACE, TITLE, accept_solid, create_inward_cut,
    open_with_sketches, reopen_solid,
};
use crate::{
    steps::{
        expect,
        part::{
            panel,
            patterns_work_group::ops::{body_volume_cm3, face_keys, planar_faces},
            preview_view,
            shared::undo_part_wire,
            solid_pick,
        },
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given(
    "the cylindrical solid has a smaller circular profile on its top and a straight inward path"
)]
fn cylinder_has_inward_profile_and_path(world: &mut BddWorld) {
    expect::solid_count(world, 1);
    expect::browser_rows(world, &["Sketch2", "Sketch3"], true);
    world.part.last_volume_cm3 = Some(body_volume_cm3(world, 0));
}

#[when("Sweep is invoked with Cut and accepted")]
fn invoke_sweep_cut_and_accept(world: &mut BddWorld) {
    open_with_sketches(world, "Sketch2", "Sketch3");
    panel::choose(world, BOOLEAN, "Cut");
    accept_solid(world);
}

#[then("Sweep1 appears and a circular opening is visible in the cylindrical solid")]
fn sweep1_cut_reduces_cylinder_volume(world: &mut BddWorld) {
    expect::browser_rows(world, &[SOLID], true);
    let before = world.part.last_volume_cm3.expect("initial cylinder volume");
    let after = body_volume_cm3(world, 0);
    assert!(
        after < before,
        "expected Cut sweep to remove material (before={before}, after={after})"
    );
}

#[given("the user creates Sweep1 as a Cut along the smaller circular profile and inward path")]
fn given_inward_cut_sweep(world: &mut BddWorld) {
    create_inward_cut(world);
}

#[when("Sweep1 is edited to Intersect and accepted")]
fn edit_sweep1_to_intersect(world: &mut BddWorld) {
    let cut_vol = body_volume_cm3(world, 0);
    world.part.last_volume_cm3 = Some(cut_vol);
    reopen_solid(world);
    panel::choose(world, BOOLEAN, "Intersect");
    accept_solid(world);
}

#[then("a small cylindrical solid remains in the swept region")]
fn small_cylinder_remains_in_swept_region(world: &mut BddWorld) {
    expect::solid_count(world, 1);
    let cut_vol = world.part.last_volume_cm3.expect("cut volume");
    let intersect_vol = body_volume_cm3(world, 0);
    assert!(
        intersect_vol > 0.0 && intersect_vol < cut_vol,
        "expected Intersect volume ({intersect_vol}) smaller than Cut volume ({cut_vol})"
    );
}

#[then("the surrounding body is no longer visible")]
fn surrounding_body_removed_by_intersect(world: &mut BddWorld) {
    expect::browser_rows(world, &[SOLID, "Solid Bodies(1)"], true);
}

#[when("the edit is undone")]
fn undo_sweep_edit(world: &mut BddWorld) {
    undo_part_wire(world);
}

#[then("the surrounding body and circular Cut opening return")]
fn cut_opening_returns_after_undo(world: &mut BddWorld) {
    expect::solid_count(world, 1);
    let cut_vol = world.part.last_volume_cm3.expect("cut volume");
    panel::volume_near(world, cut_vol);
}

#[given("Sweep1 is edited with a valid Cut preview")]
fn sweep1_edited_with_cut_preview(world: &mut BddWorld) {
    reopen_solid(world);
    panel::choice_is(world, BOOLEAN, "Cut");
    // Only the opening of the cut is outside the cylinder, and it is small in the first view.
    let [lowest, highest] = solid_pick::body_box(world, 0);
    let middle = |i: usize| f64::midpoint(lowest[i], highest[i]);
    solid_pick::zoom_in_on(world, [middle(0), middle(1), highest[2]], 6);
    preview_view::shown(world);
}

#[when("the eye control is clicked")]
#[when("the eye control is clicked again")]
fn toggle_preview_eye(world: &mut BddWorld) {
    panel::press(world, "Preview", "check box");
}

#[then("the swept-volume outline disappears while the selected inputs remain")]
fn preview_hidden_inputs_remain(world: &mut BddWorld) {
    preview_view::absent(world);
    panel::field_holds(world, "Profile", "1/1");
    panel::field_holds(world, "Path", "1");
}

#[then("the swept-volume outline returns")]
fn preview_outline_returns(world: &mut BddWorld) {
    preview_view::shown(world);
}

#[given("the part contains a joined cylindrical boss and surface SweepSrf1")]
fn part_has_boss_and_sweep_srf1(world: &mut BddWorld) {
    expect::solid_count(world, 1);
    expect::browser_rows(world, &[SOLID, SURFACE], true);
}

#[given("the boss uses the 6 mm radius profile in Sketch2 and the 10 mm outward path in Sketch3")]
fn boss_uses_sketch2_and_sketch3(world: &mut BddWorld) {
    expect::browser_rows(world, &["Sketch2", "Sketch3"], true);
}

#[given(
    "the surface uses the reconstructed 2.5 mm radius profile in Sketch4 and the 10 mm inward path in Sketch5"
)]
fn surface_uses_sketch4_and_sketch5(world: &mut BddWorld) {
    expect::browser_rows(world, &["Sketch4", "Sketch5"], true);
}

#[given("the user reopens SweepSrf1 for editing")]
fn reopen_sweep_srf1(world: &mut BddWorld) {
    panel::reopen(world, SURFACE, TITLE);
}

#[when("Guide orientation is selected")]
fn select_guide_orientation(world: &mut BddWorld) {
    panel::choose(world, ORIENTATION, GUIDE);
}

#[when("the cylindrical boss face is selected as the guide")]
fn pick_boss_face_as_guide(world: &mut BddWorld) {
    let side = highest_round_face(world);
    panel::press(world, GUIDE, "button");
    solid_pick::click_face(world, 0, &side);
    panel::field_holds(world, GUIDE, "1/1");
}

/// The boss is on the end of the base along Z, thus its side is the highest face that is not flat.
fn highest_round_face(world: &BddWorld) -> String {
    let flat: Vec<_> = planar_faces(world, 0)
        .into_iter()
        .map(|it| it.key)
        .collect();
    let round = face_keys(world, 0)
        .into_iter()
        .filter(|key| !flat.contains(key));
    let height = |key: &String| solid_pick::face_middle(world, 0, key)[2];
    round
        .max_by(|a, b| height(a).total_cmp(&height(b)))
        .expect("a face that is not flat")
}

#[then("Guide shows 1 Surface and OK is enabled")]
fn guide_shows_one_surface_and_ok_enabled(world: &mut BddWorld) {
    expect::field_value(world, GUIDE, "1/1");
    expect::widget_enabled(world, &["OK"], true);
}

#[then("an Edit Sweep Feature failure is displayed")]
fn edit_sweep_failure_displayed(world: &mut BddWorld) {
    panel::refused(world, TITLE);
}

#[then("expanded details report that the Sweep could not be built")]
fn sweep_failure_reports_unsupported_guide(world: &mut BddWorld) {
    expect::text_shown(world, &["sweep"]);
}

#[then("the failed edit is dismissed")]
fn failed_edit_dismissed(world: &mut BddWorld) {
    expect::dialog_open(world, false);
    expect::browser_rows(world, &[SURFACE], true);
}
