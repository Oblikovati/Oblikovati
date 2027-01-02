// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch Rectangular Pattern (part 9) (#4306).

use super::{
    circular_preview::Look,
    ops,
    pattern_panel::{self, RECTANGULAR},
    rectangular_setups::{self as setups, ORIGIN},
    rectangular_tool::{self as tool, Axis, Grid, Place},
};
use crate::{
    steps::{
        expect,
        sketch::{
            dimensions_group::line_tool,
            measure_tool, panel_checks,
            pick::{self, Target},
            shared_asserts::assert_entity_kind_count,
            transforms_group::rotate_tool::set_option,
        },
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

/// Measure shows three digits after the point.
const LAST_DIGIT: f64 = 0.0015;

/// The three coordinates, in millimeters, in the row of Measure that starts with `title`.
fn measured_place(world: &BddWorld, title: &str) -> [f64; 3] {
    let rows = measure_tool::rows(world);
    let row = rows.iter().find_map(|row| row.strip_prefix(title));
    let row = row.unwrap_or_else(|| panic!("Measure: expected {title:?} in {rows:?}"));
    let numbers = row.trim_end_matches(") mm").split(", ");
    let numbers: Vec<f64> = numbers.map(|it| it.parse().expect("a number")).collect();
    numbers.try_into().expect("three coordinates")
}

/// Select the outline of the circle nearest to the origin and the target that depends on it.
fn measure_circle(world: &mut BddWorld, other: impl Fn(Place, f64) -> Target) {
    let (center, radius) = tool::circle_near(world, ORIGIN);
    // The two items are at most ten millimeters apart.
    pick::look_at_area(world, [center[0], center[1] + 0.5], 1.4);
    let outline = Target::At([center[0] + radius, center[1]]);
    measure_tool::select(world, &[outline, other(center, radius)]);
}

#[then("the overlapping preview redistributes while -10 remains red")]
fn then_neg_10_remains_red(world: &mut BddWorld) {
    ops::value_is_red(world, "Column spacing", true);
    panel_checks::number_is(world, "Column spacing", -10.0);
    tool::looks(world, ORIGIN, &[[0.0, -1.0], [0.0, -2.0]], Look::Copy);
}

#[when("OK is clicked again")]
fn when_ok_clicked_again(world: &mut BddWorld) {
    ops::click_ui(world, "OK");
}

#[given(
    "the user creates Pattern1 from the direction line, then creates associative fitted Pattern2 from the circle along Z with count 2.5 and distance 100 mm, reopens Pattern2, enters count minus 2, dismisses the warning, recovers count 3, enters distance minus 10, dismisses its warning, disables Fitted and triggers the warning again"
)]
fn given_rejected_neg_spacing_trial(world: &mut BddWorld) {
    setups::refuse_distance(world);
}

#[given("the rejected negative spacing trial with pending count 3 and Fitted cleared")]
fn given_assert_warning_open(world: &mut BddWorld) {
    expect::text_shown(world, &["out of the expected range"]);
    expect::widget_checked(world, &["Fitted"], false);
}

#[when("its warning is dismissed and Cancel clicked")]
fn when_dismiss_and_cancel(world: &mut BddWorld) {
    setups::dismiss_warning(world);
    pattern_panel::cancel(world);
}

#[when("Edit Pattern is reopened and options expanded")]
fn when_reopen_p2_and_expand(world: &mut BddWorld) {
    pattern_panel::edit(world, 2);
}

#[then("the accepted three-circle layout returns")]
fn then_accepted_three_circle_returns(world: &mut BddWorld) {
    expect::panel_open(world, &[RECTANGULAR], false);
    assert_entity_kind_count(world, "circle", 3);
    tool::looks(world, ORIGIN, &[[0.0, 5.0], [0.0, 10.0]], Look::Copy);
}

#[given(
    "the user creates Pattern1 from the direction line, then creates associative fitted Pattern2 from the circle along Z with count 2.5 and distance 100 mm, reopens Pattern2, attempts the negative count and distance edits, cancels them and closes the editor"
)]
fn given_fractional_p2_trials_cancelled(world: &mut BddWorld) {
    setups::refuse_distance(world);
    setups::dismiss_warning(world);
    pattern_panel::cancel(world);
}

#[given("count 2.5 has been accepted and the later negative trials cancelled")]
#[given("the pattern editor is closed")]
fn given_assert_editor_closed(world: &mut BddWorld) {
    expect::panel_open(world, &[RECTANGULAR], false);
    assert_entity_kind_count(world, "circle", 3);
}

#[given(
    "the user creates an associative non-fitted circle pattern with count 4 and spacing 10 mm along Z, and count 2 and spacing 5 mm in the negative Y direction"
)]
fn given_create_yz_4x2(world: &mut BddWorld) {
    let rows = Some((Axis::X, ["2", "5"]));
    tool::start(
        world,
        Grid {
            rows,
            ..setups::row(ORIGIN, Axis::Y, ["4", "10"], false)
        },
    );
    set_option(world, "Direction 2 Reverse", true);
    pattern_panel::accept(world);
}

#[given("the recorded circle-pattern fixture has counts 4 and 2 at spacings 10 mm and 5 mm")]
fn given_assert_yz_4x2(world: &mut BddWorld) {
    assert_entity_kind_count(world, "circle", 8);
}

#[when("the user measure the top-left circle curve and the adjacent top-row occurrence point")]
fn when_measure_top_left_and_adjacent(world: &mut BddWorld) {
    measure_circle(world, |[x, y], _| Target::At([x, y + 1.0]));
}

#[then("Measure reports Center Distance 10.000 mm")]
fn then_measure_center_dist_10(world: &mut BddWorld) {
    measure_tool::reports_parts(world, &["Center Distance 10.000 mm"]);
}

#[then("the selected point has the same X and Y as the circle center and Z differs by 10 mm")]
fn then_point_z_differs_10(world: &mut BddWorld) {
    let [center, point] = ["Center Point (", "Point ("].map(|title| measured_place(world, title));
    let gaps = [0, 1, 2].map(|axis| (point[axis] - center[axis]).abs());
    let is_right = gaps[0] < LAST_DIGIT && gaps[1] < LAST_DIGIT;
    assert!(
        is_right && (gaps[2] - 10.0).abs() < LAST_DIGIT,
        "Measure: expected 10 mm along Z from {center:?}, got {point:?}"
    );
}

#[when(
    "the user start a fresh Measure session and select the top-left and lower-left circle curves"
)]
fn when_measure_top_and_lower_left(world: &mut BddWorld) {
    measure_circle(world, |[x, y], radius| Target::At([x + 0.5 + radius, y]));
}

#[then("Measure reports Center Distance 5.000 mm")]
fn then_measure_center_dist_5(world: &mut BddWorld) {
    measure_tool::reports_parts(world, &["Center Distance 5.000 mm"]);
}

#[then("both circles have displayed diameter 1.809 mm")]
fn then_diameter_1_809(world: &mut BddWorld) {
    measure_tool::reports_times(world, "Diameter 1.809 mm", 2);
}

#[then("their center Y coordinates are 23.101 and 18.101 mm with equal X and Z")]
fn then_centers_23_101_and_18_101(world: &mut BddWorld) {
    measure_tool::reports_parts(world, &["23.101", "18.101"]);
}

#[given(
    regex = r"^the user creates and accepts a nonassociative two-occurrence circle pattern along Z with spacing 50 mm(?: in this session)?$"
)]
fn given_create_nonassoc_z_50(world: &mut BddWorld) {
    tool::start(world, setups::row(ORIGIN, Axis::Y, ["2", "50"], false));
    set_option(world, "Associative", false);
    pattern_panel::accept(world);
}

#[given("the fresh nonassociative creation is accepted")]
#[given("the fresh nonassociative pattern is accepted and the seed and copy are visible")]
fn given_assert_nonassoc_2(world: &mut BddWorld) {
    assert_entity_kind_count(world, "circle", 2);
    expect::browser_rows(world, &["Rectangular Pattern1"], false);
}

#[when("Measure selects the seed center and copied center as Points")]
fn when_measure_seed_and_copy_centers(world: &mut BddWorld) {
    setups::measure_centers(world, 5.0);
}

#[then("Minimum Distance displays 50.000 mm")]
fn then_min_dist_50(world: &mut BddWorld) {
    measure_tool::reports_parts(world, &["Minimum Distance 50.000 mm"]);
}

#[then("displayed delta magnitudes are X 0.000, Y 0.000 and Z 50.000 mm")]
fn then_delta_z_50(world: &mut BddWorld) {
    line_tool::deltas(world, &[("X", "0.000"), ("Y", "0.000"), ("Z", "50.000")]);
}

#[then("both point positions have Y -14.895 mm")]
fn then_both_y_neg_14_895(world: &mut BddWorld) {
    measure_tool::reports_parts(world, &["-14.895, 0.000", "-14.895, 50.000"]);
}
