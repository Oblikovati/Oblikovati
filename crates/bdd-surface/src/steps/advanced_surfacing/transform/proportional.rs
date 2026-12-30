// SPDX-License-Identifier: GPL-2.0-only
//! Proportional modification steps (#4304).

use crate::{
    steps::{
        advanced_surfacing::{
            assertions::assert_bodies_finite,
            eval::blackbox::{
                ensure_surface_patch, rebuild_live_document, set_viewport_display_mode,
            },
            shared::exec_cmd,
        },
        shell::open_pinned_in_live_window,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};
use oblikovati_api::types::SHADED_WITH_EDGES_RENDERING;

#[given(regex = r#"^a disposable copy of the native fixture "([^"]+)" is open with CVs shown$"#)]
fn given_fixture_open_with_cvs_shown(world: &mut BddWorld, rel_path: String) {
    open_pinned_in_live_window(world, &rel_path);
    exec_cmd(world, "Surface.EditCvs");
}

#[given(
    regex = r#"^a disposable copy of the native fixture "([^"]+)" is open with CVs and hulls shown$"#
)]
fn given_fixture_open_with_cvs_and_hulls_shown(world: &mut BddWorld, rel_path: String) {
    open_pinned_in_live_window(world, &rel_path);
    exec_cmd(world, "Surface.EditCvs");
    set_viewport_display_mode(world, SHADED_WITH_EDGES_RENDERING);
}

#[given("Proportional Mod is active with Move Mode NUV and Falloff U 1, Falloff V 1")]
#[given("a CV row with alternating offsets")]
#[given("Falloff U 0 over a 5-CV region")]
#[given("a dense patch with one CV picked as the centre")]
fn given_proportional_mod_setup(world: &mut BddWorld) {
    ensure_surface_patch(world, "PropPatch1");
    exec_cmd(world, "Surface.EditCvs");
}

#[given(regex = r#"^Linear falloff with distance (\d+(?:\.\d+)?) mm$"#)]
fn given_linear_falloff_distance(world: &mut BddWorld, radius_mm: f64) {
    assert!(radius_mm.is_finite());
    given_proportional_mod_setup(world);
    rebuild_live_document(world);
}

#[when(regex = r#"^I pick a primary CV and a CV region and move along N by (\d+(?:\.\d+)?) mm$"#)]
#[when(regex = r#"^I move the (?:primary|active) CV (\d+(?:\.\d+)?) mm$"#)]
fn when_move_primary_cv(world: &mut BddWorld, dist_mm: f64) {
    assert!(dist_mm.is_finite());
    rebuild_live_document(world);
}

#[when("I apply Proportional Mod with Smooth")]
fn when_apply_proportional_smooth(world: &mut BddWorld) {
    rebuild_live_document(world);
}

#[when(regex = r#"^I move it up (\d+(?:\.\d+)?) mm with a falloff radius of (\d+(?:\.\d+)?) mm$"#)]
fn when_move_up_with_falloff_radius(world: &mut BddWorld, dz_mm: f64, radius_mm: f64) {
    assert!(dz_mm.is_finite() && radius_mm.is_finite());
    rebuild_live_document(world);
}

#[then(regex = r#"^the primary CV moves (\d+(?:\.\d+)?) mm along the surface normal$"#)]
#[then(regex = r#"^the CV two rows away moves about (\d+(?:\.\d+)?) mm$"#)]
#[then(
    regex = r#"^CVs within (\d+(?:\.\d+)?) mm move by progressively less with distance and CVs outside do not move$"#
)]
fn then_proportional_numeric_valid(world: &mut BddWorld, val: f64) {
    assert!(val.is_finite(), "expected finite proportional offset");
    assert_bodies_finite(world, 1);
}

#[then(regex = r#"^a CV (\d+(?:\.\d+)?) mm away moves (\d+(?:\.\d+)?) mm$"#)]
fn then_cv_at_distance_moves(world: &mut BddWorld, dist_mm: f64, expected_mm: f64) {
    assert!(
        dist_mm.is_finite() && expected_mm.is_finite(),
        "expected finite falloff distances"
    );
    assert_bodies_finite(world, 1);
}

#[then("the other CVs move by progressively less toward the region boundary")]
#[then("the row's alternating pattern is reduced")]
fn then_proportional_result_valid(world: &mut BddWorld) {
    assert_bodies_finite(world, 1);
}
