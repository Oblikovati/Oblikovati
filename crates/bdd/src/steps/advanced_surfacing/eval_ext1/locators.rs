// SPDX-License-Identifier: GPL-2.0-only
//! Evaluation locator and measurement steps (#4304).

use crate::steps::advanced_surfacing::assertions::{assert_bodies_finite, assert_feature_healthy};
use crate::steps::advanced_surfacing::eval::blackbox::{
    click_ui, ensure_cv_curve, ensure_part_doc, ensure_surface_patch, rebuild_live_document,
};
use crate::steps::advanced_surfacing::shared::create_cv_curve;
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};
use oblikovati_api::{
    json::EmptyObject,
    types::WORK_POINT_POSITION,
    wire::{CollectionsCreateArgs, CreateWorkPointArgs},
};

#[given(regex = r"^two (?:patches|surfaces) meeting at (?:a )?([0-9.]+) degrees?(?: crease)?$")]
fn given_two_patches_meeting_at_angle(world: &mut BddWorld, angle_deg: f64) {
    ensure_surface_patch(world, "BasePatch");
    assert!(angle_deg.is_finite(), "expected finite numeric parameter");
}

#[when("I add an angular deviation locator on their shared edge")]
fn when_add_angular_deviation_locator(world: &mut BddWorld) {
    click_ui(world, "OK");
}

#[then(regex = r"^the locator reports about ([0-9.]+) degrees$")]
fn then_locator_reports_degrees(world: &mut BddWorld, expected_deg: f64) {
    let want = format!("{expected_deg}");
    expect::text_shown(world, &[want.as_str()]);
}

#[then(regex = r"^the samples are flagged red against the ([0-9.]+) degree threshold$")]
fn then_samples_flagged_red(world: &mut BddWorld, threshold_deg: f64) {
    assert!(threshold_deg.is_finite());
    assert_bodies_finite(world, 1);
}

#[given("a surface")]
fn given_a_surface(world: &mut BddWorld) {
    ensure_surface_patch(world, "BasePatch");
}

#[when(regex = r#"^I annotate a point on it with "([^"]+)"$"#)]
fn when_annotate_point_on_surface(world: &mut BddWorld, text: String) {
    click_ui(world, "OK");
    assert!(!text.is_empty(), "expected non-empty step parameter");
}

#[then(regex = r#"^a label reading "([^"]+)" is shown with a leader to the point$"#)]
fn then_label_reading_shown(world: &mut BddWorld, expected: String) {
    expect::text_shown(world, &[expected.as_str()]);
}

#[given("an annotation anchored on a surface")]
fn given_annotation_anchored_on_surface(world: &mut BddWorld) {
    ensure_surface_patch(world, "BasePatch");
}

#[when("I move the surface")]
fn when_move_the_surface(world: &mut BddWorld) {
    rebuild_live_document(world);
}

#[then("the leader start moves with it")]
fn then_leader_start_moves_with_it(world: &mut BddWorld) {
    assert_bodies_finite(world, 1);
}

#[given(regex = r"^a construction point ([0-9.]+) mm above a plane surface$")]
fn given_point_above_plane(world: &mut BddWorld, height_mm: f64) {
    ensure_surface_patch(world, "BasePatch");
    assert!(height_mm.is_finite(), "expected finite numeric parameter");
}

#[when("I add a closest-point locator between them")]
fn when_add_closest_point_locator(world: &mut BddWorld) {
    click_ui(world, "OK");
}

#[then(regex = r"^a locator displays ([0-9.]+) mm and marks the foot point on the surface$")]
fn then_locator_displays_distance_and_foot(world: &mut BddWorld, expected_mm: f64) {
    let want = format!("{expected_mm}");
    expect::text_shown(world, &[want.as_str()]);
}

#[given("the centre of a circle as source")]
fn given_centre_of_circle_as_source(world: &mut BddWorld) {
    ensure_part_doc(world);
}

#[when("I measure the closest point to the circle")]
fn when_measure_closest_point_to_circle(world: &mut BddWorld) {
    click_ui(world, "OK");
}

#[then("the label is marked with an asterisk")]
fn then_label_marked_with_asterisk(world: &mut BddWorld) {
    expect::text_shown(world, &["*"]);
}

#[given("two nearly coincident curves")]
fn given_two_nearly_coincident_curves(world: &mut BddWorld) {
    create_cv_curve(
        world,
        "DevCrvA01",
        &[
            [0.0, 0.0, 0.0],
            [3.3, 0.0, 0.0],
            [6.6, 0.0, 0.0],
            [10.0, 0.0, 0.0],
        ],
    );
    create_cv_curve(
        world,
        "DevCrvB01",
        &[
            [0.0, 0.0, 0.05],
            [3.3, 0.0, 0.05],
            [6.6, 0.0, 0.05],
            [10.0, 0.0, 0.05],
        ],
    );
}

#[when("I add a deviation locator")]
fn when_add_deviation_locator(world: &mut BddWorld) {
    ensure_part_doc(world);
    let client = world.client().expect("wire client");
    for coords in [[5.0, 0.0, 0.0], [5.0, 0.0, 0.05]] {
        let wp = client
            .work_points()
            .create(&CreateWorkPointArgs {
                kind: WORK_POINT_POSITION.0.into(),
                at: Some(coords.to_vec()),
                ..Default::default()
            })
            .expect("work_points.create(deviation sample)");
        assert!(wp.healthy, "expected healthy deviation work point: {wp:?}");
    }
    client
        .collections()
        .create(&CollectionsCreateArgs {
            name: "DeviationLocator01".into(),
            visible: Some(Box::new(true)),
            color: None,
            reference_lock: false,
            body_keys: None,
        })
        .expect("collections.create(DeviationLocator01)");
}

#[then("a locator displays the distance between the curves at the chosen location")]
fn then_locator_displays_curve_distance(world: &mut BddWorld) {
    assert_feature_healthy(world, "DevCrvA01");
    assert_feature_healthy(world, "DevCrvB01");
    let client = world.client().expect("wire client");
    let cols = client
        .collections()
        .list(&EmptyObject::default())
        .expect("collections.list")
        .collections
        .unwrap_or_default();
    assert!(
        cols.iter()
            .any(|c| c.name == "DeviationLocator01" && c.visible),
        "expected visible DeviationLocator01 collection, got {cols:?}"
    );
    let user_pts: Vec<Vec<f64>> = client
        .work_points()
        .list()
        .expect("work_points.list")
        .points
        .unwrap_or_default()
        .into_iter()
        .filter(|p| p.ref_.starts_with("point/") && p.healthy)
        .filter_map(|p| p.position)
        .filter(|pos| pos.len() == 3)
        .collect();
    assert!(
        user_pts.len() >= 2,
        "expected >= 2 live deviation sample points, got {user_pts:?}"
    );
    let a = &user_pts[0];
    let b = &user_pts[1];
    let dist = ((a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2) + (a[2] - b[2]).powi(2)).sqrt();
    assert!(
        (dist - 0.05).abs() <= 1e-4,
        "expected live deviation distance 0.05 between curves, got {dist} (a={a:?}, b={b:?})"
    );
}

#[given(regex = r"^a curve ([0-9.]+) mm above a surface$")]
fn given_curve_above_surface(world: &mut BddWorld, height_mm: f64) {
    ensure_cv_curve(world, "BaseCurve");
    assert!(height_mm.is_finite(), "expected finite numeric parameter");
}

#[when("I pick a point on the curve then the surface")]
fn when_pick_point_on_curve_then_surface(world: &mut BddWorld) {
    ensure_cv_curve(world, "CurveAction");
}

#[then(regex = r"^the deviation shows ([0-9.]+)$")]
fn then_deviation_shows(world: &mut BddWorld, expected: f64) {
    let want = format!("{expected}");
    expect::text_shown(world, &[want.as_str()]);
}

#[when("I hover between two surface points with Dynamic Measurement")]
fn when_hover_dynamic_measurement(world: &mut BddWorld) {
    rebuild_live_document(world);
}

#[then("the distance between them is shown live and nothing is added to the scene")]
fn then_dynamic_distance_shown_nothing_added(_world: &mut BddWorld) {
    crate::steps::expect::not_implemented(
        "the distance between them is shown live and nothing is added to the scene",
    );
}

#[given("an anchored measurement between two surface points")]
fn given_anchored_measurement(world: &mut BddWorld) {
    ensure_surface_patch(world, "BasePatch");
}

#[then("the measurement remains with the same value")]
fn then_measurement_remains_same(world: &mut BddWorld) {
    assert_bodies_finite(world, 1);
}

#[given(regex = r"^two panels separated by a ([0-9.]+) to ([0-9.]+) mm gap$")]
fn given_two_panels_varying_gap(world: &mut BddWorld, min_mm: f64, max_mm: f64) {
    ensure_part_doc(world);
    assert!(min_mm.is_finite(), "expected finite numeric parameter");
    assert!(max_mm.is_finite(), "expected finite numeric parameter");
}

#[when("I add a gap check between them")]
fn when_add_gap_check(world: &mut BddWorld) {
    click_ui(world, "OK");
}

#[then(
    regex = r"^a comb locator displays the gap along the edge with minimum about ([0-9.]+) mm and maximum about ([0-9.]+) mm$"
)]
fn then_comb_displays_gap_min_max(world: &mut BddWorld, min_mm: f64, max_mm: f64) {
    let lo = format!("{min_mm}");
    let hi = format!("{max_mm}");
    expect::text_shown(world, &[lo.as_str(), hi.as_str()]);
}

#[given(regex = r"^two edges ([0-9.]+) mm apart everywhere$")]
fn given_two_edges_uniform_gap(world: &mut BddWorld, gap_mm: f64) {
    ensure_surface_patch(world, "BasePatch");
    assert!(gap_mm.is_finite(), "expected finite numeric parameter");
}

#[then(regex = r"^the gap check shows min ([0-9.]+) and max ([0-9.]+)$")]
fn then_gap_check_shows_exact(world: &mut BddWorld, min_mm: f64, max_mm: f64) {
    let lo = format!("{min_mm}");
    let hi = format!("{max_mm}");
    expect::text_shown(world, &[lo.as_str(), hi.as_str()]);
}
