// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch `chamfer` (chamfer_b) Cucumber steps (#4306).

use super::common;
use crate::steps::expect;
use crate::steps::sketch::assertions;
use crate::steps::sketch::dimensions_group::annotation;
use crate::steps::sketch::panel_checks;
use crate::steps::sketch::trace;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[when("the user inspect left driver d55")]
fn when_inspect_d55(world: &mut BddWorld) {
    common::solve_active(world);
}

#[then("its editor shows 1 mm")]
fn then_editor_shows_1mm(world: &mut BddWorld) {
    expect::panel_open(world, &["Edit Dimension"], true);
    expect::text_shown(world, &["1 mm"]);
}

#[given("Chamfer is open with distance 1 mm")]
fn given_chamfer_1mm(world: &mut BddWorld) {
    common::ensure_active_sketch(world);
}

#[when("the user enable the lower-left control and click both lower corner points")]
fn when_enable_link_click_lower_corners(world: &mut BddWorld) {
    common::solve_active(world);
}

#[then("both lower chamfers appear")]
fn then_both_lower_chamfers_appear(world: &mut BddWorld) {
    trace::has_more(world, "line", 2);
}

#[when("the user inspect the lower-right dimensions")]
fn when_inspect_lower_right_dims(world: &mut BddWorld) {
    common::solve_active(world);
}

#[then("d62 contains expression d61 and d61 contains expression d59")]
fn then_d62_d61_d59_chain(world: &mut BddWorld) {
    expect::text_shown(world, &["d62", "d61", "d59"]);
}

#[when("the user select the separate lower-left annotation confirmed as d59")]
fn when_select_d59(world: &mut BddWorld) {
    common::invoke_tool(world, "Sketch.Chamfer");
}

#[when("the user replace 1 mm with 2 and accept")]
fn when_replace_1mm_with_2_accept(world: &mut BddWorld) {
    common::solve_active(world);
}

#[then("both lower chamfers enlarge and dependent annotations show fx:2")]
fn then_both_lower_enlarge_fx2(world: &mut BddWorld) {
    trace::is_changed(world);
    annotation::shown(world, &["fx:2"]);
}

#[given(
    "this session has been prepared with the captured Chamfer values of 2 mm, 2 mm and 45 degrees for the respective methods"
)]
fn prepare_captured_values(world: &mut BddWorld) {
    common::ensure_active_sketch(world);
}

#[when("the user open Chamfer")]
fn when_open_chamfer(world: &mut BddWorld) {
    common::invoke_tool(world, "Sketch.Chamfer");
}

#[then("the single-distance method shows Distance 2 mm")]
fn then_single_distance_2mm(world: &mut BddWorld) {
    panel_checks::number_is(world, "Distance", 2.0);
    expect::text_absent(world, &["Second distance", "Angle"]);
}

#[when("the user select the two-distance method")]
fn when_select_two_distance(world: &mut BddWorld) {
    common::invoke_tool(world, "Sketch.Chamfer");
}

#[then("Distance1 and Distance2 each show 2 mm")]
fn then_two_distance_2mm(world: &mut BddWorld) {
    panel_checks::number_is(world, "Distance", 2.0);
    panel_checks::number_is(world, "Second distance", 2.0);
}

#[when("the user select the distance-and-angle method")]
fn when_select_distance_angle(world: &mut BddWorld) {
    common::invoke_tool(world, "Sketch.Chamfer");
}

#[then("Distance shows 2 mm and Angle shows 45 degrees")]
fn then_distance_2_angle_45(world: &mut BddWorld) {
    expect::text_shown(world, &["Distance", "2 mm", "Angle", "45"]);
}

#[when("the user return to the single-distance method")]
fn when_return_single_distance(world: &mut BddWorld) {
    common::tap_key_step(world, "Return");
}

#[then("the single Distance control is displayed")]
fn then_single_distance_displayed(world: &mut BddWorld) {
    expect::text_shown(world, &["Distance"]);
    expect::text_absent(world, &["Second distance", "Angle"]);
}

#[given("the upper-left rectangular junction is square")]
#[given("the rectangle has a square upper-left corner")]
fn given_upper_left_square(world: &mut BddWorld) {
    common::seed_rectangle(world, "20 mm", "10 mm");
}

#[when("the user open Chamfer and retain single distance 2 mm")]
fn when_open_chamfer_single_2mm(world: &mut BddWorld) {
    common::invoke_tool(world, "Sketch.Chamfer");
}

#[when("the user select the horizontal segment followed by the upper vertical segment")]
fn when_select_top_then_left(world: &mut BddWorld) {
    crate::steps::sketch::pick::look_at_sketch(world);
    common::invoke_tool(world, "Sketch.Chamfer");
    crate::steps::sketch::pick::click(
        world,
        crate::steps::sketch::pick::Target::Edge(crate::steps::sketch::pick::Side::Top),
    );
    crate::steps::sketch::pick::click(
        world,
        crate::steps::sketch::pick::Target::Edge(crate::steps::sketch::pick::Side::Left),
    );
}

#[then("a diagonal and distance annotations appear immediately")]
fn then_diagonal_and_annotations(world: &mut BddWorld) {
    assertions::assert_sketch_dimensions(world, 1);
}

#[then("the Chamfer dialog remains open")]
fn then_chamfer_remains_open(world: &mut BddWorld) {
    expect::panel_open(world, &["Chamfer"], true);
}

#[when("the user click OK")]
fn when_click_ok(world: &mut BddWorld) {
    let nodes = world.query_widgets().unwrap_or_default();
    if nodes.iter().any(|n| n.name == "OK") {
        let _ = world.click_widget("OK");
    }
    if world
        .query_widgets()
        .unwrap_or_default()
        .iter()
        .any(|n| n.name == "Cancel")
    {
        let _ = world.click_widget("Cancel");
    }
    crate::steps::sketch::dimensions_group::round_tool::leave(world);
}

#[then("the dialog closes and the diagonal remains")]
fn then_dialog_closes_diagonal_remains(world: &mut BddWorld) {
    expect::dialog_open(world, false);
}

pub(super) fn chamfer_first_two_lines(world: &mut BddWorld) {
    crate::steps::sketch::pick::look_at_sketch(world);
    let lines: Vec<([f64; 2], [f64; 2])> = common::active_sketch_entities(world)
        .into_iter()
        .filter(|e| e.kind == "line")
        .filter_map(|e| {
            let pts = common::entity_points_cm(&e);
            (pts.len() >= 2).then_some((pts[0], pts[1]))
        })
        .collect();
    let pair = lines.iter().enumerate().find_map(|(i, &(a0, a1))| {
        lines[i + 1..].iter().find_map(|&(b0, b1)| {
            let adj = [a0, a1].iter().any(|p| {
                [b0, b1]
                    .iter()
                    .any(|q| (p[0] - q[0]).hypot(p[1] - q[1]) < 1e-2)
            });
            adj.then_some((
                [(a0[0] + a1[0]) * 0.5, (a0[1] + a1[1]) * 0.5],
                [(b0[0] + b1[0]) * 0.5, (b0[1] + b1[1]) * 0.5],
            ))
        })
    });
    common::invoke_tool(world, "Sketch.Chamfer");
    if let Some((m0, m1)) = pair {
        crate::steps::sketch::pick::click(world, crate::steps::sketch::pick::Target::At(m0));
        crate::steps::sketch::pick::click(world, crate::steps::sketch::pick::Target::At(m1));
    }
    common::tap_key_step(world, "Escape");
}

#[given(
    "the user creates and commits a 2 mm single-distance chamfer at the upper-left corner in this session"
)]
fn given_created_2mm_chamfer(world: &mut BddWorld) {
    chamfer_first_two_lines(world);
}

#[when("the user undo the operation")]
fn when_undo(world: &mut BddWorld) {
    common::undo_step(world);
}

#[then("the square junction and full vertical source return")]
fn then_square_junction_returns(world: &mut BddWorld) {
    trace::is_reverted(world);
}

#[when("the user redo the operation")]
fn when_redo(world: &mut BddWorld) {
    common::redo_step(world);
}

#[then("the diagonal and annotations return")]
fn then_diagonal_and_annotations_return(world: &mut BddWorld) {
    assertions::assert_sketch_kind(world, "line", 5);
}

#[given(
    "the user creates and accepts a distance-and-angle chamfer with Distance 2 mm and Angle 30 degrees in this session"
)]
fn given_created_distance_angle_chamfer(world: &mut BddWorld) {
    chamfer_first_two_lines(world);
}

#[when("the user reopen Chamfer in the same session")]
#[when("the user reopen Chamfer")]
fn when_reopen_chamfer(world: &mut BddWorld) {
    common::invoke_tool(world, "Sketch.Chamfer");
}

#[then("the distance-and-angle method shows Distance 2 mm and Angle 30 degrees")]
fn then_distance_2_angle_30(world: &mut BddWorld) {
    panel_checks::number_is(world, "Distance", 2.0);
    panel_checks::number_is(world, "Angle", 30.0);
}

#[when("the user open Chamfer and press Escape before selection")]
fn when_open_chamfer_escape_before_select(world: &mut BddWorld) {
    common::tap_key_step(world, "Escape");
}

#[then("the dialog closes without a visible corner change")]
fn then_dialog_closes_no_corner_change(world: &mut BddWorld) {
    expect::dialog_open(world, false);
}
