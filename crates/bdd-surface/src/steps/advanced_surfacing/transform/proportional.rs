// SPDX-License-Identifier: GPL-2.0-only
//! Proportional modification steps (#4304).

use super::known_patch::{CvMotion, flat_patch, middle, motions, shaped_patch};
use crate::{
    steps::{
        advanced_surfacing::{
            edit_panel::set_open_choice,
            eval::blackbox::set_viewport_display_mode,
            geometry_probe::distance,
            shared::{click_ui_widget, exec_cmd},
            tool_picks::{accept, begin, pick_at},
            tool_windows::{fill_field, open_tool},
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

/// The CV that the user moves is on the diagonal, thus U and V have the same number.
fn sculpt(world: &mut BddWorld, index: usize, height_mm: f64, falloff: [&str; 2]) {
    let at = middle(world);
    begin(world, "Surface.CvSculpt");
    pick_at(world, "Target Surface", at);
    fill_field(world, "Control Vertex U", &index.to_string());
    fill_field(world, "Control Vertex V", &index.to_string());
    fill_field(world, "Along Normal", &format!("{height_mm} mm"));
    set_open_choice(world, "Falloff", falloff[0]);
    fill_field(world, "Falloff Radius", falloff[1]);
    accept(world);
}

/// Distance in mm of each CV from the CV that moved most, and its motion in mm, nearest first.
fn reach_and_motion(world: &BddWorld) -> Vec<[f64; 2]> {
    let moved = motions(world);
    let by_height = |a: &&CvMotion, b: &&CvMotion| a.by[2].total_cmp(&b.by[2]);
    let center = moved.iter().max_by(by_height).expect("a CV").start;
    let pair = |it: &CvMotion| [distance(it.start, center) * 10.0, it.by[2] * 10.0];
    let mut pairs: Vec<_> = moved.iter().map(pair).collect();
    pairs.sort_by(|a, b| a[0].total_cmp(&b[0]));
    pairs
}

fn is_same_mm(a: f64, b: f64) -> bool {
    (a - b).abs() < 1e-5
}

/// 100 points, 1 cm apart: some CVs are inside the falloff radius, and some are outside.
#[given("a dense patch with one CV picked as the centre")]
fn given_dense_patch(world: &mut BddWorld) {
    flat_patch(world, 10, 1.0, [0.0; 3]);
}

/// The CVs of a patch with four points in each direction are at these points, 15 mm apart.
#[given(regex = r"^Linear falloff with distance 30 mm$")]
fn given_linear_falloff(world: &mut BddWorld) {
    flat_patch(world, 4, 1.5, [0.0; 3]);
}

#[when(regex = r"^I move it up (\d+(?:\.\d+)?) mm with a falloff radius of (\d+(?:\.\d+)?) mm$")]
fn when_move_up_with_falloff_radius(world: &mut BddWorld, height: f64, radius: f64) {
    sculpt(world, 4, height, ["Smooth", &format!("{radius} mm")]);
}

#[when(regex = r"^I move the active CV (\d+(?:\.\d+)?) mm$")]
fn when_move_active_cv(world: &mut BddWorld, height: f64) {
    sculpt(world, 1, height, ["Linear", "30 mm"]);
}

#[then(
    regex = r"^CVs within (\d+(?:\.\d+)?) mm move by progressively less with distance and CVs outside do not move$"
)]
fn then_motion_falls_with_distance(world: &mut BddWorld, radius: f64) {
    let pairs = reach_and_motion(world);
    assert!(
        is_same_mm(pairs[0][1], 5.0),
        "the picked CV: expected 5 mm, got {pairs:?}"
    );
    let (inside, outside) = pairs.split_at(pairs.partition_point(|it| it[0] < radius));
    let falls = |pair: &[[f64; 2]]| {
        let is_same_ring = is_same_mm(pair[0][0], pair[1][0]);
        is_same_ring || pair[1][1] < pair[0][1]
    };
    assert!(
        inside.len() > 9 && inside.windows(2).all(falls),
        "{inside:?}"
    );
    assert!(inside.iter().all(|it| it[1] > 0.0), "{inside:?}");
    let is_still = outside.iter().all(|it| is_same_mm(it[1], 0.0));
    assert!(!outside.is_empty() && is_still, "{outside:?}");
}

#[then(regex = r"^a CV (\d+(?:\.\d+)?) mm away moves (\d+(?:\.\d+)?) mm$")]
fn then_cv_at_distance_moves(world: &mut BddWorld, away: f64, expected: f64) {
    let pairs = reach_and_motion(world);
    let ring: Vec<_> = pairs.iter().filter(|it| is_same_mm(it[0], away)).collect();
    let is_right = ring.iter().all(|it| is_same_mm(it[1], expected));
    assert!(
        !ring.is_empty() && is_right,
        "expected {expected} mm at {away} mm: {pairs:?}"
    );
}

/// The application has no Proportional Mod, thus the steps below stop here.
fn open_proportional_mod(world: &mut BddWorld, falloff: [&str; 2]) {
    open_tool(world, "Proportional Mod");
    fill_field(world, "Falloff U", falloff[0]);
    fill_field(world, "Falloff V", falloff[1]);
}

#[given("Proportional Mod is active with Move Mode NUV and Falloff U 1, Falloff V 1")]
fn given_proportional_mod_active(world: &mut BddWorld) {
    open_proportional_mod(world, ["1", "1"]);
    set_open_choice(world, "Move Mode", "NUV");
}

#[given("Falloff U 0 over a 5-CV region")]
fn given_zero_falloff(world: &mut BddWorld) {
    flat_patch(world, 5, 2.0, [0.0; 3]);
    open_proportional_mod(world, ["0", "0"]);
}

#[given("a CV row with alternating offsets")]
fn given_zig_zag_row(world: &mut BddWorld) {
    shaped_patch(world, 6, |x, y| {
        let height = if x % 2 == 0 { 0.2 } else { -0.2 };
        [2.0 * f64::from(x), 2.0 * f64::from(y), height]
    });
}

#[when(regex = r"^I pick a primary CV and a CV region and move along N by (\d+(?:\.\d+)?) mm$")]
#[when(regex = r"^I move the primary CV (\d+(?:\.\d+)?) mm$")]
fn when_move_primary_cv(world: &mut BddWorld, height: f64) {
    fill_field(world, "Normal", &format!("{height} mm"));
    accept(world);
}

#[when("I apply Proportional Mod with Smooth")]
fn when_apply_proportional_smooth(world: &mut BddWorld) {
    open_tool(world, "Proportional Mod");
    click_ui_widget(world, "Smooth");
    accept(world);
}

#[then(regex = r"^the primary CV moves (\d+(?:\.\d+)?) mm along the surface normal$")]
fn then_primary_cv_moves(world: &mut BddWorld, expected: f64) {
    let pairs = reach_and_motion(world);
    assert!(is_same_mm(pairs[0][1], expected), "{pairs:?}");
}

/// "About" is half of the last digit of the text.
#[then(regex = r"^the CV two rows away moves about (\d+(?:\.\d+)?) mm$")]
fn then_second_row_moves(world: &mut BddWorld, expected: f64) {
    let mut heights: Vec<_> = reach_and_motion(world).iter().map(|it| it[1]).collect();
    heights.dedup_by(|a, b| is_same_mm(*a, *b));
    let second = heights.get(2).copied();
    let is_near = second.is_some_and(|height| (height - expected).abs() < 0.5);
    assert!(
        is_near,
        "expected {expected} mm in the second row, got {heights:?}"
    );
}

#[then("the other CVs move by progressively less toward the region boundary")]
fn then_motion_falls_to_boundary(world: &mut BddWorld) {
    let pairs = reach_and_motion(world);
    let falls = pairs.windows(2).all(|pair| pair[1][1] <= pair[0][1]);
    assert!(falls && pairs[1][1] > 0.0, "{pairs:?}");
}

/// The height of the zig-zag is the largest step in Z between two CVs of a row.
#[then("the row's alternating pattern is reduced")]
fn then_zig_zag_is_smaller(world: &mut BddWorld) {
    let moved = motions(world);
    let span = |heights: Vec<f64>| {
        let steps = heights.windows(2).map(|pair| (pair[1] - pair[0]).abs());
        steps.fold(0.0, f64::max)
    };
    let before = span(moved.iter().map(|it| it.start[2]).collect());
    let after = span(moved.iter().map(|it| it.start[2] + it.by[2]).collect());
    assert!(
        after < before,
        "largest step: {before} cm before, {after} cm after"
    );
}
