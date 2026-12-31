// SPDX-License-Identifier: GPL-2.0-only
//! Trim a curve at a second curve through the panel of Edit Curve (#4405).
use crate::{
    steps::{
        advanced_surfacing::{
            assertions::live_bodies,
            domain_checks::create_keypoint_line,
            edit_panel::set_open_choice,
            geometry_probe::{
                Point3, SAME_POINT_CM, distance, edge_samples, edit_arguments, eval_edge, gaps,
                largest,
            },
            shared::{click_ui_widget, create_cv_curve},
            tool_picks::{accept, begin, made, pick_edge_near},
        },
        expect,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};
use oblikovati_api::wire::EDGE_EVAL_POINT;
use serde_json::json;

const FIRST: &str = "FirstCurve";
const CUTTER: &str = "CuttingCurve";
const SECOND_CUTTER: &str = "SecondCuttingCurve";
/// The first curve; its X grows in proportion to its parameter.
const CVS: [Point3; 4] = [[0.0; 3], [4.0, 3.0, 0.0], [8.0, 3.0, 0.0], [12.0, 0.0, 0.0]];
const QUARTER: f64 = 0.25;
const MOVED_TO: f64 = 0.5;

/// An upright line that crosses the first curve at the fraction `at` of its parameters.
fn cutter_at(at: f64) -> [Point3; 2] {
    let x = 12.0 * at;
    [[x, -2.0, 0.0], [x, 5.0, 0.0]]
}

fn create_first_and_cutter(world: &mut BddWorld, at: f64) {
    create_cv_curve(world, FIRST, &CVS);
    let [low, high] = cutter_at(at);
    create_keypoint_line(world, CUTTER, low, high);
}

#[given("two crossing curves")]
fn given_two_crossing_curves(world: &mut BddWorld) {
    create_first_and_cutter(world, MOVED_TO);
}

#[given("a curve crossed by a cutting curve at a quarter of its parameter range")]
fn given_curve_crossed_at_quarter(world: &mut BddWorld) {
    create_first_and_cutter(world, QUARTER);
}

#[given("a curve trimmed by a cutting curve, with the part from its start to the crossing kept")]
fn given_trimmed_curve(world: &mut BddWorld) {
    create_first_and_cutter(world, QUARTER);
    when_keep_start(world);
}

/// Open the trim, and pick both curves where they are far from each other.
fn pick_curves(world: &mut BddWorld) {
    begin(world, "Surface.EditCurve");
    set_open_choice(world, "Operation", "Trim");
    pick_edge_near(world, "Curve", [9.0, 2.0, 0.0]);
    let below = edge_samples(world, CUTTER, 0, 9)[1];
    pick_edge_near(world, "Cutting Curve", below);
    expect::field_value(world, "Keep", "Start");
}

#[when("I trim the curve by the cutting curve and keep the part from its start to the crossing")]
fn when_keep_start(world: &mut BddWorld) {
    pick_curves(world);
    accept(world);
}

/// The original stays with the default options, and its right part would then stay too.
#[when("I trim the first curve by the second and keep the left part")]
fn when_keep_left(world: &mut BddWorld) {
    pick_curves(world);
    click_ui_widget(world, "Keep Originals");
    accept(world);
}

/// `name` is the first curve from its start to the fraction `end` of its parameters.
fn assert_starts_and_ends(world: &BddWorld, name: &str, end: f64) {
    let read = edge_samples(world, name, 0, 21);
    let part = |i: u32| cubic(f64::from(i) / 20.0 * end);
    let wanted: Vec<Point3> = (0..=20).map(part).collect();
    let gap = largest(&gaps(&read, &wanted));
    assert!(
        gap <= SAME_POINT_CM,
        "{name}: {gap} cm from the first curve up to {end}"
    );
}

fn cubic(t: f64) -> Point3 {
    crate::steps::advanced_surfacing::geometry_probe::cubic_point(&CVS, t)
}

#[then("the first curve ends at the intersection point and the right part is removed")]
fn then_right_part_removed(world: &mut BddWorld) {
    let kept = made(world);
    assert_starts_and_ends(world, &kept, MOVED_TO);
    let mut shown: Vec<_> = live_bodies(world)
        .into_iter()
        .map(|body| body.feature_name)
        .collect();
    shown.sort();
    let mut wanted = [CUTTER.to_owned(), kept];
    wanted.sort();
    assert_eq!(shown, wanted, "the cutter and the left part only");
}

#[then("the result curve covers the first quarter of the parameter range of the original")]
fn then_covers_first_quarter(world: &mut BddWorld) {
    let range = |name: &str| eval_edge(world, name, 0, EDGE_EVAL_POINT, Vec::new()).param_range;
    let kept = made(world);
    let ([start, end], [first, last]) = (range(FIRST), range(&kept));
    let quarter = start + QUARTER * (end - start);
    let is_quarter = (first - start).abs() < 1e-6 && (last - quarter).abs() < 1e-6;
    assert!(
        is_quarter,
        "{first}..{last}: expected {start}..{quarter} of {start}..{end}"
    );
    assert_starts_and_ends(world, &kept, QUARTER);
}

#[when("I move the cutting curve along the trimmed curve and rebuild")]
fn when_move_cutter(world: &mut BddWorld) {
    edit_arguments(world, CUTTER, &json!({ "points": cutter_at(MOVED_TO) }));
    let line = edge_samples(world, CUTTER, 0, 2);
    assert!(
        distance(line[0], cutter_at(MOVED_TO)[0]) <= SAME_POINT_CM,
        "{line:?}"
    );
}

#[then("the result still runs from the start of the original to the new crossing")]
fn then_follows_cutter(world: &mut BddWorld) {
    assert_starts_and_ends(world, &made(world), MOVED_TO);
}

#[given("a curve crossed by two cutting curves showing three pieces")]
fn given_three_pieces(world: &mut BddWorld) {
    create_first_and_cutter(world, QUARTER);
    let [low, high] = cutter_at(0.75);
    create_keypoint_line(world, SECOND_CUTTER, low, high);
}

/// The trim has a list for the kept part, and no marks on the pieces in the view.
#[when("I click the middle piece's indicator")]
fn when_click_indicator(world: &mut BddWorld) {
    pick_curves(world);
    expect::not_implemented("a keep or discard indicator on each piece of a trimmed curve");
}

#[then("it switches between keep and discard")]
fn then_piece_is_discarded(world: &mut BddWorld) {
    expect::text_shown(world, &["Discard"]);
}
