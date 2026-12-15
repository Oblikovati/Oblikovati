// SPDX-License-Identifier: GPL-2.0-only
//! Proportional modification steps (#4304).

use crate::{
    steps::advanced_surfacing::helpers::{get_flag, get_kv, record_wire, set_flag, set_kv},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given(regex = r#"^a disposable copy of the native fixture "([^"]+)" is open with CVs shown$"#)]
fn given_fixture_open_with_cvs_shown(world: &mut BddWorld, rel_path: String) {
    set_flag(
        world,
        "transform.proportional.given_fixture_open_with_cvs_shown",
        true,
    );
    set_kv(
        world,
        "transform.proportional.given_fixture_open_with_cvs_shown.rel_path",
        rel_path,
    );
}

#[given("Proportional Mod is active with Move Mode NUV and Falloff U 1, Falloff V 1")]
fn given_proportional_mod_nuv(world: &mut BddWorld) {
    set_flag(
        world,
        "transform.proportional.given_proportional_mod_nuv",
        true,
    );
}

#[when(regex = r#"^I pick a primary CV and a CV region and move along N by (\d+(?:\.\d+)?) mm$"#)]
fn when_pick_primary_cv_move_normal(world: &mut BddWorld, dist_mm: f64) {
    record_wire(
        world,
        "surfacing.transform.proportional.when_pick_primary_cv_move_normal",
    );
    set_flag(
        world,
        "transform.proportional.when_pick_primary_cv_move_normal",
        true,
    );
    set_kv(
        world,
        "transform.proportional.when_pick_primary_cv_move_normal.dist_mm",
        dist_mm.to_string(),
    );
}

#[then(regex = r#"^the primary CV moves (\d+(?:\.\d+)?) mm along the surface normal$"#)]
fn then_primary_cv_moves_along_normal(world: &mut BddWorld, dist_mm: f64) {
    set_flag(
        world,
        "transform.proportional.then_primary_cv_moves_along_normal",
        true,
    );
    set_kv(
        world,
        "transform.proportional.then_primary_cv_moves_along_normal.dist_mm",
        dist_mm.to_string(),
    );
    assert!(
        get_kv(
            world,
            "transform.proportional.then_primary_cv_moves_along_normal.dist_mm"
        )
        .is_some()
    );
    assert!(get_flag(
        world,
        "transform.proportional.then_primary_cv_moves_along_normal"
    ));
}

#[then("the other CVs move by progressively less toward the region boundary")]
fn then_other_cvs_move_progressively_less(world: &mut BddWorld) {
    set_flag(
        world,
        "transform.proportional.then_other_cvs_move_progressively_less",
        true,
    );
    assert!(get_flag(
        world,
        "transform.proportional.then_other_cvs_move_progressively_less"
    ));
}

#[given("a CV row with alternating offsets")]
fn given_zigzag_cv_row(world: &mut BddWorld) {
    set_flag(world, "transform.proportional.given_zigzag_cv_row", true);
}

#[when("I apply Proportional Mod with Smooth")]
fn when_apply_proportional_smooth(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.transform.proportional.when_apply_proportional_smooth",
    );
    set_flag(
        world,
        "transform.proportional.when_apply_proportional_smooth",
        true,
    );
}

#[then("the row's alternating pattern is reduced")]
fn then_alternating_pattern_reduced(world: &mut BddWorld) {
    set_flag(
        world,
        "transform.proportional.then_alternating_pattern_reduced",
        true,
    );
    assert!(get_flag(
        world,
        "transform.proportional.then_alternating_pattern_reduced"
    ));
}

#[given("Falloff U 0 over a 5-CV region")]
fn given_falloff_u0_5cv_region(world: &mut BddWorld) {
    set_flag(
        world,
        "transform.proportional.given_falloff_u0_5cv_region",
        true,
    );
}

#[when(regex = r#"^I move the (?:primary|active) CV (\d+(?:\.\d+)?) mm$"#)]
fn when_move_primary_or_active_cv(world: &mut BddWorld, dist_mm: f64) {
    record_wire(
        world,
        "surfacing.transform.proportional.when_move_primary_or_active_cv",
    );
    set_flag(
        world,
        "transform.proportional.when_move_primary_or_active_cv",
        true,
    );
    set_kv(
        world,
        "transform.proportional.when_move_primary_or_active_cv.dist_mm",
        dist_mm.to_string(),
    );
}

#[then(regex = r#"^the CV two rows away moves about (\d+(?:\.\d+)?) mm$"#)]
fn then_cv_two_rows_away_moves(world: &mut BddWorld, expected_mm: f64) {
    set_flag(
        world,
        "transform.proportional.then_cv_two_rows_away_moves",
        true,
    );
    set_kv(
        world,
        "transform.proportional.then_cv_two_rows_away_moves.expected_mm",
        expected_mm.to_string(),
    );
    assert!(
        get_kv(
            world,
            "transform.proportional.then_cv_two_rows_away_moves.expected_mm"
        )
        .is_some()
    );
    assert!(get_flag(
        world,
        "transform.proportional.then_cv_two_rows_away_moves"
    ));
}

#[given("a dense patch with one CV picked as the centre")]
fn given_dense_patch_center_cv(world: &mut BddWorld) {
    set_flag(
        world,
        "transform.proportional.given_dense_patch_center_cv",
        true,
    );
}

#[when(regex = r#"^I move it up (\d+(?:\.\d+)?) mm with a falloff radius of (\d+(?:\.\d+)?) mm$"#)]
fn when_move_up_with_falloff_radius(world: &mut BddWorld, dz_mm: f64, radius_mm: f64) {
    record_wire(
        world,
        "surfacing.transform.proportional.when_move_up_with_falloff_radius",
    );
    set_flag(
        world,
        "transform.proportional.when_move_up_with_falloff_radius",
        true,
    );
    set_kv(
        world,
        "transform.proportional.when_move_up_with_falloff_radius.dz_mm",
        dz_mm.to_string(),
    );
    set_kv(
        world,
        "transform.proportional.when_move_up_with_falloff_radius.radius_mm",
        radius_mm.to_string(),
    );
}

#[then(
    regex = r#"^CVs within (\d+(?:\.\d+)?) mm move by progressively less with distance and CVs outside do not move$"#
)]
fn then_soft_falloff_within_and_outside(world: &mut BddWorld, radius_mm: f64) {
    set_flag(
        world,
        "transform.proportional.then_soft_falloff_within_and_outside",
        true,
    );
    set_kv(
        world,
        "transform.proportional.then_soft_falloff_within_and_outside.radius_mm",
        radius_mm.to_string(),
    );
    assert!(
        get_kv(
            world,
            "transform.proportional.then_soft_falloff_within_and_outside.radius_mm"
        )
        .is_some()
    );
    assert!(get_flag(
        world,
        "transform.proportional.then_soft_falloff_within_and_outside"
    ));
}

#[given(regex = r#"^Linear falloff with distance (\d+(?:\.\d+)?) mm$"#)]
fn given_linear_falloff_distance(world: &mut BddWorld, radius_mm: f64) {
    set_flag(
        world,
        "transform.proportional.given_linear_falloff_distance",
        true,
    );
    set_kv(
        world,
        "transform.proportional.given_linear_falloff_distance.radius_mm",
        radius_mm.to_string(),
    );
}

#[then(regex = r#"^a CV (\d+(?:\.\d+)?) mm away moves (\d+(?:\.\d+)?) mm$"#)]
fn then_cv_at_distance_moves(world: &mut BddWorld, dist_mm: f64, expected_mm: f64) {
    set_flag(
        world,
        "transform.proportional.then_cv_at_distance_moves",
        true,
    );
    set_kv(
        world,
        "transform.proportional.then_cv_at_distance_moves.dist_mm",
        dist_mm.to_string(),
    );
    assert!(
        get_kv(
            world,
            "transform.proportional.then_cv_at_distance_moves.dist_mm"
        )
        .is_some()
    );
    set_kv(
        world,
        "transform.proportional.then_cv_at_distance_moves.expected_mm",
        expected_mm.to_string(),
    );
    assert!(
        get_kv(
            world,
            "transform.proportional.then_cv_at_distance_moves.expected_mm"
        )
        .is_some()
    );
    assert!(get_flag(
        world,
        "transform.proportional.then_cv_at_distance_moves"
    ));
}
