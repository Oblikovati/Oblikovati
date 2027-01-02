// SPDX-License-Identifier: GPL-2.0-only
//! The surface continuity locators in the view and in the file (#4405).

use super::{
    collections::add_flat_patch,
    drawn_panels::{click_place, look_down_at},
};
use crate::{
    steps::{
        advanced_surfacing::{
            domain_checks::save_close_and_reopen_active_part,
            edit_panel::set_open_choice,
            eval::align::PICKS,
            geometry_probe::Point3,
            label_drag::{assert_label_dragged, assert_leader, drag_label},
            locator_text::{
                DEGREES, assert_browser_row, assert_label_at, count_browser_rows, shown_with_unit,
            },
            shared::{add_named_feature, click_ui_widget},
            tool_picks::{accept, begin, pick_at},
            tool_windows::{fill_field, open_tool},
        },
        shell::live_controls::eventually,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};
use serde_json::json;

/// A place in cm on P1 and on P2, which meet at x = 10 cm.
const SIDES: [Point3; 2] = [[8.5, 4.0, 0.0], [13.0, 4.0, 0.0]];
/// The largest gap in cm, which is less than the tolerance of a shared edge.
const GAP_CM: f64 = 0.0008;
/// The first station of the edge, where the largest gap is.
const FIRST_STATION: Point3 = [10.0, 0.0, 0.0];
const LARGEST_GAP: &str = "Largest Gap: ";
/// Degrees between P1 and P2.
const BREAK: f64 = 3.0;

/// P1 and P2 with a gap in cm at y = 0, which goes to zero at y = 10 cm.
fn add_pair(world: &mut BddWorld, gap: f64) {
    add_flat_patch(world, "P1", [0.0, 10.0], [0.0, 10.0]);
    let slope = BREAK.to_radians().tan();
    let row = |y: f64| {
        let start = gap * (1.0 - y / 10.0);
        [10.0, 15.0, 20.0].map(|x| [x, y, start + (x - 10.0) * slope])
    };
    let args = json!({ "uCurves": [row(0.0), row(5.0), row(10.0)] });
    add_named_feature(world, "networkSurface", args, "P2");
}

/// The open panel covers the left part of the view, thus the edge is to the right of the middle.
fn look_at_edge(world: &BddWorld) {
    look_down_at(world, [7.0, 5.0, 0.0]);
}

fn select_pair(world: &mut BddWorld) {
    look_at_edge(world);
    for side in SIDES {
        click_place(world, side);
    }
}

/// Check P1 and P2 after `choose` changed the open panel.
fn keep_check(world: &mut BddWorld, choose: impl Fn(&mut BddWorld)) {
    keep_check_of_gap(world, 0.0, choose);
}

fn keep_check_of_gap(world: &mut BddWorld, gap: f64, choose: impl Fn(&mut BddWorld)) {
    add_pair(world, gap);
    open_tool(world, "Surface Continuity");
    choose(world);
    select_pair(world);
    click_ui_widget(world, "Go");
}

fn assert_break(world: &BddWorld) {
    for row in ["G0: pass", "G1: fail at 20 of 20 stations"] {
        assert_browser_row(world, row);
    }
}

#[given("Surface Continuity is active with Find G1")]
fn given_find_g1(world: &mut BddWorld) {
    open_tool(world, "Surface Continuity");
    set_open_choice(world, "Find", "G1 Tangent Continuity");
}

#[when("I select P1 and P2")]
fn when_select_pair(world: &mut BddWorld) {
    select_pair(world);
}

/// The view shows the angle of the stations that fail, before the user accepts the check.
#[then("locators along the shared edge report a tangent discontinuity with its angle value")]
fn then_tangent_break(world: &mut BddWorld) {
    assert_angles(world, |angle| angle > 0.1);
}

#[given("two surfaces 50 mm apart")]
fn given_far_surfaces(world: &mut BddWorld) {
    add_flat_patch(world, "FarSrfA", [0.0, 10.0], [0.0, 10.0]);
    add_flat_patch(world, "FarSrfB", [15.0, 25.0], [0.0, 10.0]);
}

#[when("I run the check with Go")]
fn when_run_check(world: &mut BddWorld) {
    open_tool(world, "Surface Continuity");
    look_at_edge(world);
    for place in [[8.5, 4.0, 0.0], [18.0, 4.0, 0.0]] {
        click_place(world, place);
    }
    click_ui_widget(world, "Go");
}

#[then("no locator is created")]
fn then_no_locator(world: &mut BddWorld) {
    assert_eq!(count_browser_rows(world, "SurfaceContinuity"), 0);
}

#[given("a persistent surface continuity locator on the P1/P2 edge")]
fn given_check(world: &mut BddWorld) {
    keep_check(world, |_| {});
    assert_break(world);
}

#[then("the locator is present on the P1/P2 edge without running the check again")]
fn then_check_is_present(world: &mut BddWorld) {
    assert_break(world);
    assert_eq!(count_browser_rows(world, "SurfaceContinuity"), 1);
    look_at_edge(world);
    assert_angles(world, |angle| (angle - BREAK).abs() < 0.01);
}

/// The view has the angle at some stations, and each angle is `correct`.
fn assert_angles(world: &BddWorld, correct: impl Fn(f64) -> bool) {
    eventually("the angles at the stations", || {
        let angles = shown_with_unit(world, DEGREES);
        let is_correct = !angles.is_empty() && angles.iter().all(|angle| correct(*angle));
        let message = || format!("expected the angles of the stations, got {angles:?}");
        is_correct.then_some(()).ok_or_else(message)
    });
}

/// The align tool gives P2 a new body, and no step starts the check again.
#[when("I align P2 to P1 at G2")]
fn when_align_second_side(world: &mut BddWorld) {
    begin(world, "Surface.Align");
    set_open_choice(world, "Continuity", "G2");
    for side in SIDES.into_iter().rev() {
        pick_at(world, PICKS, side);
    }
    accept(world);
}

#[then("the locator updates to report curvature continuity without re-running the check")]
fn then_check_is_smooth(world: &mut BddWorld) {
    for row in ["G0: pass", "G1: pass", "G2: pass"] {
        assert_browser_row(world, row);
    }
    assert_eq!(count_browser_rows(world, "SurfaceContinuity1"), 1);
}

#[given("a persistent surface continuity locator made with Find G2 and 5 checkpoints per span")]
fn given_g2_with_five(world: &mut BddWorld) {
    keep_check(world, |world| {
        set_open_choice(world, "Find", "G2 Curvature Continuity");
        fill_field(world, "Number Per Span", "5");
    });
    assert_g2_with_five(world);
}

#[then("the locator still checks curvature continuity at 5 checkpoints per span")]
fn then_g2_with_five(world: &mut BddWorld) {
    assert_g2_with_five(world);
}

/// The edge has one span, thus it has 5 stations.
fn assert_g2_with_five(world: &BddWorld) {
    for row in [
        "Find: G2 Curvature Continuity",
        "Number Per Span: 5",
        "G1: fail at 5 of 5 stations",
        "G2: fail at 5 of 5 stations",
    ] {
        assert_browser_row(world, row);
    }
}

#[given("a persistent surface continuity locator made with a gap tolerance of 0.01 mm")]
fn given_gap_tolerance(world: &mut BddWorld) {
    keep_check(world, |_| {});
    assert_gap_tolerance(world);
}

#[then("the locator reports pass or fail against a gap tolerance of 0.01 mm")]
fn then_gap_tolerance(world: &mut BddWorld) {
    assert_gap_tolerance(world);
}

fn assert_gap_tolerance(world: &BddWorld) {
    assert_browser_row(world, "Gap Tolerance: 0.01 mm");
    assert_browser_row(world, "G0: pass");
}

#[given("a persistent surface continuity locator with Show Max Labels on")]
fn given_largest_labels(world: &mut BddWorld) {
    keep_check_of_gap(world, GAP_CM, |world| {
        click_ui_widget(world, "Show Max Labels")
    });
    look_at_edge(world);
    assert_label_at(world, LARGEST_GAP, FIRST_STATION);
}

#[when("I drag the largest-gap label away from its station")]
fn when_drag_largest_gap(world: &mut BddWorld) {
    look_at_edge(world);
    drag_label(world, LARGEST_GAP, FIRST_STATION);
}

#[then("the label is drawn at the new place with a leader line to the station")]
fn then_label_has_leader(world: &mut BddWorld) {
    assert_label_dragged(world, LARGEST_GAP, FIRST_STATION);
    assert_leader(world, FIRST_STATION, [16, -40]);
}

#[then("the label is at the same place after save and reopen")]
fn then_label_is_saved(world: &mut BddWorld) {
    save_close_and_reopen_active_part(world);
    look_at_edge(world);
    assert_label_dragged(world, LARGEST_GAP, FIRST_STATION);
}
