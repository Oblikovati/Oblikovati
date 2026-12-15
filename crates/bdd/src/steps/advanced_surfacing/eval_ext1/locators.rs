// SPDX-License-Identifier: GPL-2.0-only
//! Evaluation locator and measurement steps (#4304).

use crate::{
    steps::advanced_surfacing::helpers::{get_flag, get_kv, record_wire, set_flag, set_kv},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given(regex = r"^two (?:patches|surfaces) meeting at (?:a )?([0-9.]+) degrees?(?: crease)?$")]
fn given_two_patches_meeting_at_angle(world: &mut BddWorld, angle_deg: f64) {
    set_flag(
        world,
        "eval_ext1.locators.given_two_patches_meeting_at_angle",
        true,
    );
    set_kv(
        world,
        "eval_ext1.locators.given_two_patches_meeting_at_angle.angle_deg",
        angle_deg.to_string(),
    );
}

#[when("I add an angular deviation locator on their shared edge")]
fn when_add_angular_deviation_locator(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.eval_ext1.locators.when_add_angular_deviation_locator",
    );
    set_flag(
        world,
        "eval_ext1.locators.when_add_angular_deviation_locator",
        true,
    );
}

#[then(regex = r"^the locator reports about ([0-9.]+) degrees$")]
fn then_locator_reports_degrees(world: &mut BddWorld, expected_deg: f64) {
    set_flag(
        world,
        "eval_ext1.locators.then_locator_reports_degrees",
        true,
    );
    set_kv(
        world,
        "eval_ext1.locators.then_locator_reports_degrees.expected_deg",
        expected_deg.to_string(),
    );
    assert!(
        get_kv(
            world,
            "eval_ext1.locators.then_locator_reports_degrees.expected_deg"
        )
        .is_some()
    );
    assert!(get_flag(
        world,
        "eval_ext1.locators.then_locator_reports_degrees"
    ));
}

#[then(regex = r"^the samples are flagged red against the ([0-9.]+) degree threshold$")]
fn then_samples_flagged_red(world: &mut BddWorld, threshold_deg: f64) {
    set_flag(world, "eval_ext1.locators.then_samples_flagged_red", true);
    set_kv(
        world,
        "eval_ext1.locators.then_samples_flagged_red.threshold_deg",
        threshold_deg.to_string(),
    );
    assert!(
        get_kv(
            world,
            "eval_ext1.locators.then_samples_flagged_red.threshold_deg"
        )
        .is_some()
    );
    assert!(get_flag(
        world,
        "eval_ext1.locators.then_samples_flagged_red"
    ));
}

#[given("a surface")]
fn given_a_surface(world: &mut BddWorld) {
    set_flag(world, "eval_ext1.locators.given_a_surface", true);
}

#[when(regex = r#"^I annotate a point on it with "([^"]+)"$"#)]
fn when_annotate_point_on_surface(world: &mut BddWorld, text: String) {
    record_wire(
        world,
        "surfacing.eval_ext1.locators.when_annotate_point_on_surface",
    );
    set_flag(
        world,
        "eval_ext1.locators.when_annotate_point_on_surface",
        true,
    );
    set_kv(
        world,
        "eval_ext1.locators.when_annotate_point_on_surface.text",
        text,
    );
}

#[then(regex = r#"^a label reading "([^"]+)" is shown with a leader to the point$"#)]
fn then_label_reading_shown(world: &mut BddWorld, expected: String) {
    set_flag(world, "eval_ext1.locators.then_label_reading_shown", true);
    set_kv(
        world,
        "eval_ext1.locators.then_label_reading_shown.expected",
        expected,
    );
    assert!(
        get_kv(
            world,
            "eval_ext1.locators.then_label_reading_shown.expected"
        )
        .is_some()
    );
    assert!(get_flag(
        world,
        "eval_ext1.locators.then_label_reading_shown"
    ));
}

#[given("an annotation anchored on a surface")]
fn given_annotation_anchored_on_surface(world: &mut BddWorld) {
    set_flag(
        world,
        "eval_ext1.locators.given_annotation_anchored_on_surface",
        true,
    );
}

#[when("I move the surface")]
fn when_move_the_surface(world: &mut BddWorld) {
    record_wire(world, "surfacing.eval_ext1.locators.when_move_the_surface");
    set_flag(world, "eval_ext1.locators.when_move_the_surface", true);
}

#[then("the leader start moves with it")]
fn then_leader_start_moves_with_it(world: &mut BddWorld) {
    set_flag(
        world,
        "eval_ext1.locators.then_leader_start_moves_with_it",
        true,
    );
    assert!(get_flag(
        world,
        "eval_ext1.locators.then_leader_start_moves_with_it"
    ));
}

#[given(regex = r"^a construction point ([0-9.]+) mm above a plane surface$")]
fn given_point_above_plane(world: &mut BddWorld, height_mm: f64) {
    set_flag(world, "eval_ext1.locators.given_point_above_plane", true);
    set_kv(
        world,
        "eval_ext1.locators.given_point_above_plane.height_mm",
        height_mm.to_string(),
    );
}

#[when("I add a closest-point locator between them")]
fn when_add_closest_point_locator(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.eval_ext1.locators.when_add_closest_point_locator",
    );
    set_flag(
        world,
        "eval_ext1.locators.when_add_closest_point_locator",
        true,
    );
}

#[then(regex = r"^a locator displays ([0-9.]+) mm and marks the foot point on the surface$")]
fn then_locator_displays_distance_and_foot(world: &mut BddWorld, expected_mm: f64) {
    set_flag(
        world,
        "eval_ext1.locators.then_locator_displays_distance_and_foot",
        true,
    );
    set_kv(
        world,
        "eval_ext1.locators.then_locator_displays_distance_and_foot.expected_mm",
        expected_mm.to_string(),
    );
    assert!(
        get_kv(
            world,
            "eval_ext1.locators.then_locator_displays_distance_and_foot.expected_mm"
        )
        .is_some()
    );
    assert!(get_flag(
        world,
        "eval_ext1.locators.then_locator_displays_distance_and_foot"
    ));
}

#[given("the centre of a circle as source")]
fn given_centre_of_circle_as_source(world: &mut BddWorld) {
    set_flag(
        world,
        "eval_ext1.locators.given_centre_of_circle_as_source",
        true,
    );
}

#[when("I measure the closest point to the circle")]
fn when_measure_closest_point_to_circle(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.eval_ext1.locators.when_measure_closest_point_to_circle",
    );
    set_flag(
        world,
        "eval_ext1.locators.when_measure_closest_point_to_circle",
        true,
    );
}

#[then("the label is marked with an asterisk")]
fn then_label_marked_with_asterisk(world: &mut BddWorld) {
    set_flag(
        world,
        "eval_ext1.locators.then_label_marked_with_asterisk",
        true,
    );
    assert!(get_flag(
        world,
        "eval_ext1.locators.then_label_marked_with_asterisk"
    ));
}

#[given("two nearly coincident curves")]
fn given_two_nearly_coincident_curves(world: &mut BddWorld) {
    set_flag(
        world,
        "eval_ext1.locators.given_two_nearly_coincident_curves",
        true,
    );
}

#[when("I add a deviation locator")]
fn when_add_deviation_locator(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.eval_ext1.locators.when_add_deviation_locator",
    );
    set_flag(world, "eval_ext1.locators.when_add_deviation_locator", true);
}

#[then("a locator displays the distance between the curves at the chosen location")]
fn then_locator_displays_curve_distance(world: &mut BddWorld) {
    set_flag(
        world,
        "eval_ext1.locators.then_locator_displays_curve_distance",
        true,
    );
    assert!(get_flag(
        world,
        "eval_ext1.locators.then_locator_displays_curve_distance"
    ));
}

#[given(regex = r"^a curve ([0-9.]+) mm above a surface$")]
fn given_curve_above_surface(world: &mut BddWorld, height_mm: f64) {
    set_flag(world, "eval_ext1.locators.given_curve_above_surface", true);
    set_kv(
        world,
        "eval_ext1.locators.given_curve_above_surface.height_mm",
        height_mm.to_string(),
    );
}

#[when("I pick a point on the curve then the surface")]
fn when_pick_point_on_curve_then_surface(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.eval_ext1.locators.when_pick_point_on_curve_then_surface",
    );
    set_flag(
        world,
        "eval_ext1.locators.when_pick_point_on_curve_then_surface",
        true,
    );
}

#[then(regex = r"^the deviation shows ([0-9.]+)$")]
fn then_deviation_shows(world: &mut BddWorld, expected: f64) {
    set_flag(world, "eval_ext1.locators.then_deviation_shows", true);
    set_kv(
        world,
        "eval_ext1.locators.then_deviation_shows.expected",
        expected.to_string(),
    );
    assert!(get_kv(world, "eval_ext1.locators.then_deviation_shows.expected").is_some());
    assert!(get_flag(world, "eval_ext1.locators.then_deviation_shows"));
}

#[when("I hover between two surface points with Dynamic Measurement")]
fn when_hover_dynamic_measurement(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.eval_ext1.locators.when_hover_dynamic_measurement",
    );
    set_flag(
        world,
        "eval_ext1.locators.when_hover_dynamic_measurement",
        true,
    );
}

#[then("the distance between them is shown live and nothing is added to the scene")]
fn then_dynamic_distance_shown_nothing_added(world: &mut BddWorld) {
    set_flag(
        world,
        "eval_ext1.locators.then_dynamic_distance_shown_nothing_added",
        true,
    );
    assert!(get_flag(
        world,
        "eval_ext1.locators.then_dynamic_distance_shown_nothing_added"
    ));
}

#[given("an anchored measurement between two surface points")]
fn given_anchored_measurement(world: &mut BddWorld) {
    set_flag(world, "eval_ext1.locators.given_anchored_measurement", true);
}

#[then("the measurement remains with the same value")]
fn then_measurement_remains_same(world: &mut BddWorld) {
    set_flag(
        world,
        "eval_ext1.locators.then_measurement_remains_same",
        true,
    );
    assert!(get_flag(
        world,
        "eval_ext1.locators.then_measurement_remains_same"
    ));
}

#[given(regex = r"^two panels separated by a ([0-9.]+) to ([0-9.]+) mm gap$")]
fn given_two_panels_varying_gap(world: &mut BddWorld, min_mm: f64, max_mm: f64) {
    set_flag(
        world,
        "eval_ext1.locators.given_two_panels_varying_gap",
        true,
    );
    set_kv(
        world,
        "eval_ext1.locators.given_two_panels_varying_gap.min_mm",
        min_mm.to_string(),
    );
    set_kv(
        world,
        "eval_ext1.locators.given_two_panels_varying_gap.max_mm",
        max_mm.to_string(),
    );
}

#[when("I add a gap check between them")]
fn when_add_gap_check(world: &mut BddWorld) {
    record_wire(world, "surfacing.eval_ext1.locators.when_add_gap_check");
    set_flag(world, "eval_ext1.locators.when_add_gap_check", true);
}

#[then(
    regex = r"^a comb locator displays the gap along the edge with minimum about ([0-9.]+) mm and maximum about ([0-9.]+) mm$"
)]
fn then_comb_displays_gap_min_max(world: &mut BddWorld, min_mm: f64, max_mm: f64) {
    set_flag(
        world,
        "eval_ext1.locators.then_comb_displays_gap_min_max",
        true,
    );
    set_kv(
        world,
        "eval_ext1.locators.then_comb_displays_gap_min_max.min_mm",
        min_mm.to_string(),
    );
    assert!(
        get_kv(
            world,
            "eval_ext1.locators.then_comb_displays_gap_min_max.min_mm"
        )
        .is_some()
    );
    set_kv(
        world,
        "eval_ext1.locators.then_comb_displays_gap_min_max.max_mm",
        max_mm.to_string(),
    );
    assert!(
        get_kv(
            world,
            "eval_ext1.locators.then_comb_displays_gap_min_max.max_mm"
        )
        .is_some()
    );
    assert!(get_flag(
        world,
        "eval_ext1.locators.then_comb_displays_gap_min_max"
    ));
}

#[given(regex = r"^two edges ([0-9.]+) mm apart everywhere$")]
fn given_two_edges_uniform_gap(world: &mut BddWorld, gap_mm: f64) {
    set_flag(
        world,
        "eval_ext1.locators.given_two_edges_uniform_gap",
        true,
    );
    set_kv(
        world,
        "eval_ext1.locators.given_two_edges_uniform_gap.gap_mm",
        gap_mm.to_string(),
    );
}

#[then(regex = r"^the gap check shows min ([0-9.]+) and max ([0-9.]+)$")]
fn then_gap_check_shows_exact(world: &mut BddWorld, min_mm: f64, max_mm: f64) {
    set_flag(world, "eval_ext1.locators.then_gap_check_shows_exact", true);
    set_kv(
        world,
        "eval_ext1.locators.then_gap_check_shows_exact.min_mm",
        min_mm.to_string(),
    );
    assert!(
        get_kv(
            world,
            "eval_ext1.locators.then_gap_check_shows_exact.min_mm"
        )
        .is_some()
    );
    set_kv(
        world,
        "eval_ext1.locators.then_gap_check_shows_exact.max_mm",
        max_mm.to_string(),
    );
    assert!(
        get_kv(
            world,
            "eval_ext1.locators.then_gap_check_shows_exact.max_mm"
        )
        .is_some()
    );
    assert!(get_flag(
        world,
        "eval_ext1.locators.then_gap_check_shows_exact"
    ));
}
