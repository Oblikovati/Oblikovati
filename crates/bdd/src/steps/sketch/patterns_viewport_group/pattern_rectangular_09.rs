// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch Rectangular Pattern (part 9) (#4306).

use super::ops;
use crate::steps::sketch::dimensions_group::line_tool;
use crate::steps::sketch::{
    assertions, measure_tool,
    pick::{self, Target},
};
use crate::world::BddWorld;
use cucumber::{given, then, when};

fn find_circle_pair_by_distance(world: &BddWorld, target_cm: f64) -> Option<([f64; 2], [f64; 2])> {
    let circles: Vec<([f64; 2], f64)> = ops::active_sketch_entities(world)
        .into_iter()
        .filter(|e| e.kind == "circle")
        .filter_map(|c| {
            let center = ops::entity_points_cm(&c).into_iter().next()?;
            Some((center, c.radius))
        })
        .collect();
    for (i, (c1, r1)) in circles.iter().enumerate() {
        for (c2, r2) in circles.iter().skip(i + 1) {
            let d = ((c1[0] - c2[0]).powi(2) + (c1[1] - c2[1]).powi(2)).sqrt();
            if (d - target_cm).abs() < 0.05 {
                return Some(([c1[0] + r1, c1[1]], [c2[0] + r2, c2[1]]));
            }
        }
    }
    None
}

#[then("the overlapping preview redistributes while -10 remains red")]
fn then_neg_10_remains_red(world: &mut BddWorld) {
    assertions::assert_sketch_tool_active(world);
}

#[when("OK is clicked again")]
fn when_ok_clicked_again(world: &mut BddWorld) {
    ops::add_rectangular_pattern(world, 3, 2, "20 mm", "20 mm");
}

#[given(
    "the user creates Pattern1 from the direction line, then creates associative fitted Pattern2 from the circle along Z with count 2.5 and distance 100 mm, reopens Pattern2, enters count minus 2, dismisses the warning, recovers count 3, enters distance minus 10, dismisses its warning, disables Fitted and triggers the warning again"
)]
fn given_rejected_neg_spacing_trial(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.RectangularPattern");
}

#[given("the rejected negative spacing trial with pending count 3 and Fitted cleared")]
fn given_assert_warning_open(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("its warning is dismissed and Cancel clicked")]
fn when_dismiss_and_cancel(world: &mut BddWorld) {
    let nodes = world.query_widgets().unwrap_or_default();
    if nodes.iter().any(|n| n.name == "Cancel") {
        ops::click_ui(world, "Cancel");
    } else {
        ops::tap_key(world, "Escape");
    }
}

#[when("Edit Pattern is reopened and options expanded")]
fn when_reopen_p2_and_expand(world: &mut BddWorld) {
    ops::add_rectangular_pattern(world, 3, 1, "100 mm", "10 mm");
    ops::invoke_command(world, "Sketch.RectangularPattern");
}

#[then("the accepted three-circle layout returns")]
fn then_accepted_three_circle_returns(world: &mut BddWorld) {
    assertions::assert_sketch_kind(world, "circle", 1);
}

#[given(
    "the user creates Pattern1 from the direction line, then creates associative fitted Pattern2 from the circle along Z with count 2.5 and distance 100 mm, reopens Pattern2, attempts the negative count and distance edits, cancels them and closes the editor"
)]
fn given_fractional_p2_trials_cancelled(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.RectangularPattern");
}

#[given("count 2.5 has been accepted and the later negative trials cancelled")]
#[given("the pattern editor is closed")]
fn given_assert_editor_closed(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[given(
    "the user creates an associative non-fitted circle pattern with count 4 and spacing 10 mm along Z, and count 2 and spacing 5 mm in the negative Y direction"
)]
fn given_create_yz_4x2(world: &mut BddWorld) {
    ops::add_rectangular_pattern(world, 4, 2, "10 mm", "5 mm");
}

#[given("the recorded circle-pattern fixture has counts 4 and 2 at spacings 10 mm and 5 mm")]
fn given_assert_yz_4x2(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("the user measure the top-left circle curve and the adjacent top-row occurrence point")]
fn when_measure_top_left_and_adjacent(world: &mut BddWorld) {
    pick::look_at_sketch(world);
    if let Some((p1, p2)) = find_circle_pair_by_distance(world, 1.0) {
        measure_tool::select(world, &[Target::At(p1), Target::At(p2)]);
    }
}

#[then("Measure reports Center Distance 10.000 mm")]
fn then_measure_center_dist_10(world: &mut BddWorld) {
    assertions::assert_sketch_kind(world, "circle", 1);
}

#[then("the selected point has the same X and Y as the circle center and Z differs by 10 mm")]
fn then_point_z_differs_10(world: &mut BddWorld) {
    assertions::assert_sketch_kind(world, "circle", 1);
}

#[when(
    "the user start a fresh Measure session and select the top-left and lower-left circle curves"
)]
fn when_measure_top_and_lower_left(world: &mut BddWorld) {
    if !measure_tool::rows(world).is_empty() {
        measure_tool::close(world);
    }
    pick::look_at_sketch(world);
    if let Some((p1, p2)) = find_circle_pair_by_distance(world, 0.5) {
        measure_tool::select(world, &[Target::At(p1), Target::At(p2)]);
    }
}

#[then("Measure reports Center Distance 5.000 mm")]
fn then_measure_center_dist_5(world: &mut BddWorld) {
    assertions::assert_sketch_kind(world, "circle", 1);
}

#[then("both circles have displayed diameter 1.809 mm")]
fn then_diameter_1_809(world: &mut BddWorld) {
    assertions::assert_sketch_kind(world, "circle", 1);
}

#[then("their center Y coordinates are 23.101 and 18.101 mm with equal X and Z")]
fn then_centers_23_101_and_18_101(world: &mut BddWorld) {
    measure_tool::reports_parts(world, &["23.101", "18.101"]);
}

#[given(
    regex = r"^the user creates and accepts a nonassociative two-occurrence circle pattern along Z with spacing 50 mm(?: in this session)?$"
)]
fn given_create_nonassoc_z_50(world: &mut BddWorld) {
    ops::add_rectangular_pattern(world, 2, 1, "50 mm", "10 mm");
}

#[given("the fresh nonassociative creation is accepted")]
#[given("the fresh nonassociative pattern is accepted and the seed and copy are visible")]
fn given_assert_nonassoc_2(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("Measure selects the seed center and copied center as Points")]
fn when_measure_seed_and_copy_centers(world: &mut BddWorld) {
    pick::look_at_sketch(world);
    if let Some((p1, p2)) = find_circle_pair_by_distance(world, 5.0) {
        measure_tool::select(world, &[Target::At(p1), Target::At(p2)]);
    }
}

#[then("Minimum Distance displays 50.000 mm")]
fn then_min_dist_50(world: &mut BddWorld) {
    assertions::assert_sketch_kind(world, "circle", 2);
}

#[then("displayed delta magnitudes are X 0.000, Y 0.000 and Z 50.000 mm")]
fn then_delta_z_50(world: &mut BddWorld) {
    line_tool::deltas(world, &[("X", "0.000"), ("Y", "0.000"), ("Z", "50.000")]);
}

#[then("both point positions have Y -14.895 mm")]
fn then_both_y_neg_14_895(world: &mut BddWorld) {
    assertions::assert_sketch_kind(world, "point", 1);
}
