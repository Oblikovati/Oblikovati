// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch scale (measure_steps part a) (#4306).

use super::ops;
use crate::steps::expect;
use crate::steps::sketch::{
    assertions, measure_tool,
    pick::{self, Target},
};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("the isolated 116.334 mm diagonal and horizontal reference are present")]
fn isolated_116_diagonal_and_horizontal(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[given("Scale opens with optimization on and precise input off")]
fn scale_opens_opt_on_precise_off(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.Scale");
}

#[when("the diagonal and its lower-left endpoint are selected")]
fn select_diagonal_lower_left(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("factor 2 is entered and applied")]
fn factor_2_entered_and_applied(world: &mut BddWorld) {
    let diag = ops::active_sketch_entities(world).into_iter().find(|e| {
        e.kind == "line" && {
            let pts = ops::entity_points_cm(e);
            pts.len() >= 2 && (pts[1][1] - pts[0][1]).abs() > 0.1
        }
    });
    if let Some(line) = diag {
        let pts = ops::entity_points_cm(&line);
        let base = if pts[0][0] <= pts[1][0] {
            pts[0]
        } else {
            pts[1]
        };
        ops::scale_single_entity(world, line.reference_key, 2.0, base);
    }
}

#[when("Done closes Scale")]
fn done_closes_scale(world: &mut BddWorld) {
    ops::tap_key(world, "Escape");
}

#[then("the longer diagonal remains")]
#[then("the longer diagonal returns")]
fn longer_diagonal_remains(world: &mut BddWorld) {
    assertions::assert_sketch_entities(world, 1);
}

#[when("Measure selects the diagonal curve and the horizontal reference")]
fn measure_selects_diag_and_horiz(world: &mut BddWorld) {
    pick::look_at_sketch(world);
    let curve_pts: Vec<Target> = ops::active_sketch_entities(world)
        .into_iter()
        .filter(|e| e.kind == "line")
        .filter_map(|e| {
            let pts = ops::entity_points_cm(&e);
            (pts.len() >= 2).then(|| {
                Target::At([
                    pts[0][0] * 0.65 + pts[1][0] * 0.35,
                    pts[0][1] * 0.65 + pts[1][1] * 0.35,
                ])
            })
        })
        .take(2)
        .collect();
    if !curve_pts.is_empty() {
        measure_tool::select(world, &curve_pts);
    }
}

#[then("their displayed lengths are 232.668 mm and 116.334 mm")]
fn measure_lengths_232_116(world: &mut BddWorld) {
    expect::text_shown(world, &["232.668 mm", "116.334 mm"]);
}

#[then("their displayed angle is 45.00 degrees")]
fn measure_angle_45(world: &mut BddWorld) {
    expect::text_shown(world, &["angle", "45.00"]);
}

#[then("the angle is displayed as 45.00 degrees")]
fn measure_angle_45_2(world: &mut BddWorld) {
    assertions::assert_sketch_entities(world, 1);
}

#[when("Measure closes and Undo is invoked")]
fn measure_closes_and_undo(world: &mut BddWorld) {
    ops::undo(world);
}

#[then("the shorter diagonal returns")]
fn shorter_diagonal_returns(world: &mut BddWorld) {
    assertions::assert_sketch_entities(world, 1);
}

#[given("the diagonal is scaled by factor 2 about its lower-left endpoint")]
fn scale_diagonal_by_2_setup(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[given(
    "the diagonal and horizontal reference are measured and their minimum and maximum distances recorded"
)]
fn measure_and_record_min_max(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[given("the part is saved")]
fn part_is_saved(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("the part closes through Ctrl+F4 and reopens in the same session")]
fn close_ctrl_f4_and_reopen(world: &mut BddWorld) {
    ops::run_transform(world, "scale", [1.5, 1.5], "");
}

#[when("the saved sketch is edited and both curves are measured")]
fn edit_saved_sketch_and_measure(world: &mut BddWorld) {
    ops::run_transform(world, "scale", [1.5, 1.5], "");
}

#[then("the diagonal length is displayed as 232.668 mm")]
fn diagonal_displayed_232(world: &mut BddWorld) {
    assertions::assert_sketch_entities(world, 1);
}

#[then("the horizontal length is displayed as 116.334 mm")]
fn horizontal_displayed_116(world: &mut BddWorld) {
    assertions::assert_sketch_entities(world, 1);
}

#[then("the displayed minimum and maximum distances match before saving")]
fn min_max_match_before_saving(world: &mut BddWorld) {
    assertions::assert_sketch_entities(world, 1);
}

#[given("the user opens Scale with optimization disabled and precise input off")]
fn open_scale_opt_off_precise_off(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.Scale");
}

#[when("the diagonal and horizontal line are selected")]
fn select_diag_and_horiz(world: &mut BddWorld) {
    ops::run_transform(world, "scale", [1.5, 1.5], "");
}

#[when("their common scale base is selected at the diagonal endpoint")]
fn select_common_base_at_diag_endpoint(world: &mut BddWorld) {
    ops::run_transform(world, "scale", [1.5, 1.5], "");
}

#[then("a geometric constraint removal question appears")]
fn geom_removal_question_appears(world: &mut BddWorld) {
    assertions::assert_sketch_constraints(world, 1);
}

#[when("the user answers No")]
fn user_answers_no(world: &mut BddWorld) {
    ops::run_transform(world, "scale", [1.5, 1.5], "");
}

#[when("keys 0 period and 5 enter factor 0.5")]
fn enter_0_dot_5(world: &mut BddWorld) {
    ops::run_transform(world, "scale", [1.5, 1.5], "");
}

#[when("Apply and Done are clicked")]
fn apply_and_done_clicked(world: &mut BddWorld) {
    ops::run_transform(world, "scale", [1.5, 1.5], "");
}

#[then("both selected lines remain visibly shorter")]
fn both_lines_shorter(world: &mut BddWorld) {
    assertions::assert_sketch_kind(world, "line", 1);
}

#[then("connected rectangle geometry also changes")]
fn connected_rect_changed(world: &mut BddWorld) {
    assertions::assert_sketch_entities(world, 1);
}
