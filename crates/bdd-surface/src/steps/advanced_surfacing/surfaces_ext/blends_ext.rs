// SPDX-License-Identifier: GPL-2.0-only
//! Freeform blend: a surface that joins two surfaces, made in the Bridge Surface panel (#4304,
//! review of #4453).

use crate::{
    steps::{
        advanced_surfacing::{
            audit::{collections::add_level_patch, notes::recall, notes::remember},
            edit_panel::{self, set_open_choice},
            geometry_probe::{Point3, edge_samples, feature_body},
            joints::assert_curvature_with_others,
            nav_pick::view_pick::drag_places,
            shared::{click_ui_widget, create_cv_curve, ensure_part_doc},
            tool_picks::{accept, begin, made, pick_at, pick_edge_near},
            tool_windows::fill_field,
        },
        expect,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

/// The application has the freeform blend with this command, and with no other name.
const BLEND: &str = "Surface.BridgeSurface";
/// Places on S1 and on S2, near their facing edges. The fixture and the patches below agree.
const NEAR_GAP: [Point3; 2] = [[9.3, 5.0, 0.0], [12.7, 5.0, 0.0]];
/// S2 is this far, in cm, above S1 in the scenarios about the shape of the blend.
const STEP_CM: f64 = 3.0;

#[given("Freeform Blend is active")]
fn given_freeform_blend_active(world: &mut BddWorld) {
    begin(world, BLEND);
}

#[when("I select the facing edge of surface S1 and then of surface S2")]
fn when_select_s1_s2_edges(world: &mut BddWorld) {
    for at in NEAR_GAP {
        pick_at(world, "Surfaces", at);
    }
    expect::field_value(world, "Surfaces", "2/2");
}

#[when("I set both side continuities to G2 Curvature")]
fn when_set_both_g2(world: &mut BddWorld) {
    for side in ["Continuity A", "Continuity B"] {
        set_open_choice(world, side, "G2");
    }
    accept(world);
}

#[then("a blend surface spans the gap with curvature continuity on both sides")]
fn then_freeform_g2_both_sides(world: &mut BddWorld) {
    let blend = made(world);
    assert_curvature_with_others(world, &blend, 2);
}

/// Open the blend panel with S1 (z = 0) and S2 (z = 3 cm) in its selection.
fn preview_blend(world: &mut BddWorld) {
    add_level_patch(world, "BlendS1", [[0.0, 10.0], [0.0, 10.0]], 0.0);
    add_level_patch(world, "BlendS2", [[12.0, 22.0], [0.0, 10.0]], STEP_CM);
    begin(world, BLEND);
    when_select_s1_s2_edges(world);
}

/// The panel gives no geometry of a preview, thus the blend with the first form factor is made,
/// and the step that reduces the factor edits it.
#[given("a G2/G2 freeform blend preview")]
fn given_g2_freeform_preview(world: &mut BddWorld) {
    preview_blend(world);
    when_set_both_g2(world);
    let blend = made(world);
    let bend = sharpest_bend(world, &blend);
    remember(world, "blend-bend", &[bend]);
    edit_panel::open(world, &blend);
}

#[given("a freeform blend preview with Blend Control set to Shape and Lock Shape off")]
fn given_blend_with_shape_control(world: &mut BddWorld) {
    preview_blend(world);
    set_open_choice(world, "Blend Control", "Shape");
    expect::widget_checked(world, &["Lock Shape"], true);
    click_ui_widget(world, "Lock Shape");
    expect::widget_checked(world, &["Lock Shape"], false);
}

#[given("a freeform blend preview with Modify Parameter enabled")]
fn given_blend_with_modify_parameter(world: &mut BddWorld) {
    preview_blend(world);
    click_ui_widget(world, "Modify Parameter");
    expect::widget_checked(world, &["Modify Parameter"], true);
}

/// The points of one edge of the blend that goes from S1 to S2, in that order.
fn section(world: &BddWorld, blend: &str) -> Vec<Point3> {
    let count = feature_body(world, blend).edge_keys.map_or(0, |k| k.len());
    let edges = (0..count).map(|index| edge_samples(world, blend, index, 41));
    let crosses = |edge: &Vec<Point3>| (edge[0][0] - edge[40][0]).abs() > 1.0;
    let mut points = edges
        .into_iter()
        .find(crosses)
        .expect("an edge across the gap");
    if points[0][0] > points[40][0] {
        points.reverse();
    }
    points
}

/// Largest turn in radians between two of the 40 equal parameter steps of the section.
fn sharpest_bend(world: &BddWorld, blend: &str) -> f64 {
    largest_turn(&section(world, blend))
}

fn largest_turn(points: &[Point3]) -> f64 {
    let slope = |pair: &[Point3]| (pair[1][2] - pair[0][2]).atan2(pair[1][0] - pair[0][0]);
    let slopes: Vec<f64> = points.windows(2).map(slope).collect();
    let turns = slopes.windows(2).map(|pair| (pair[1] - pair[0]).abs());
    turns.fold(0.0, f64::max)
}

#[when("I reduce Form Factor from 1.0 to 0.3")]
fn when_reduce_form_factor(world: &mut BddWorld) {
    expect::field_value(world, "Form Factor", "1.0");
    fill_field(world, "Form Factor", "0.3");
    edit_panel::close_with(world, "OK");
}

#[then("the blend bends more sharply toward the corner between the inputs")]
fn then_blend_bends_sharply(world: &mut BddWorld) {
    let before = recall(world, "blend-bend")[0];
    let after = sharpest_bend(world, &made(world));
    assert!(after > before, "expected a bend over {before}, got {after}");
}

#[then("Form Factor rejects values outside 0.1 to 2.0")]
fn then_form_factor_range(world: &mut BddWorld) {
    let blend = made(world);
    edit_panel::open(world, &blend);
    for (value, is_accepted) in [
        ("0.05", false),
        ("2.5", false),
        ("2.0", true),
        ("0.1", true),
    ] {
        fill_field(world, "Form Factor", value);
        expect::widget_enabled(world, &["OK"], is_accepted);
    }
}

#[when("I set Side 1 Shape to 1.5 and Side 2 Shape to 0.7")]
fn when_set_asymmetric_shapes(world: &mut BddWorld) {
    fill_field(world, "Side 1 Shape", "1.5");
    fill_field(world, "Side 2 Shape", "0.7");
    accept(world);
}

/// The two sides are level, thus a section with equal shapes has the middle of the step halfway.
#[then("the blend hugs side 1 more tightly than side 2")]
fn then_blend_hugs_side1(world: &mut BddWorld) {
    let middle = section(world, &made(world))[20][2];
    assert!(
        middle < STEP_CM / 2.0 - 0.01,
        "expected the middle nearer to z = 0 than to z = {STEP_CM} cm, got {middle}"
    );
}

#[when("I drag the Side 1 parameter manipulator")]
fn when_drag_side1_param(world: &mut BddWorld) {
    drag_places(world, [10.0, 5.0, 0.0], [8.0, 5.0, 0.0]);
    accept(world);
}

#[then("the side 1 contact line moves along S1 and the blend updates live")]
fn then_side1_contact_moves(world: &mut BddWorld) {
    let start = section(world, &made(world))[0];
    assert!(
        (7.5..8.5).contains(&start[0]) && start[2].abs() < 1e-3,
        "expected the contact on S1 near x = 8 cm, got {start:?}"
    );
}

#[given("side 1 is a free 3D curve with no parent surface")]
fn given_side1_free_curve(world: &mut BddWorld) {
    let points = [[0.0; 3], [3.0, 1.0, 0.0], [6.0, 1.0, 0.0], [10.0, 0.0, 0.0]];
    create_cv_curve(world, "FreeCrv1", &points);
    begin(world, BLEND);
    pick_edge_near(world, "Surfaces", [5.0, 0.75, 0.0]);
    expect::field_value(world, "Surfaces", "1/2");
}

#[when("I open the continuity choices for side 1")]
fn when_open_side1_continuity(world: &mut BddWorld) {
    click_ui_widget(world, "Continuity A");
}

/// Side 2 has no input yet, and its closed list shows its own value.
#[then("only G0 is available")]
fn then_only_g0_available(world: &mut BddWorld) {
    expect::text_shown(world, &["G0"]);
    expect::text_absent(world, &["G1", "G3"]);
}

#[given("no inputs are picked")]
fn given_no_inputs_picked(world: &mut BddWorld) {
    ensure_part_doc(world);
    begin(world, BLEND);
    expect::field_value(world, "Surfaces", "0/2");
}

#[then("Side 1 Parameter is disabled")]
fn then_side1_param_disabled(world: &mut BddWorld) {
    expect::field_enabled(world, "Side 1 Parameter", false);
}

#[then("Side 1 Parameter is enabled")]
fn then_side1_param_enabled(world: &mut BddWorld) {
    expect::field_enabled(world, "Side 1 Parameter", true);
}

#[when("I pick a side 1 edge and turn Lock off")]
fn when_pick_side1_unlock(world: &mut BddWorld) {
    add_level_patch(world, "UnlockS1", [[0.0, 10.0], [0.0, 10.0]], 0.0);
    pick_at(world, "Surfaces", NEAR_GAP[0]);
    click_ui_widget(world, "Lock");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_step_turns_more_than_a_slope() {
        let slope = [[0.0; 3], [1.0, 0.0, 1.0], [2.0, 0.0, 2.0]];
        let step = [[0.0; 3], [1.0, 0.0, 0.0], [1.0, 0.0, 2.0]];
        assert!(largest_turn(&slope) < 1e-12);
        assert!((largest_turn(&step) - std::f64::consts::FRAC_PI_2).abs() < 1e-12);
    }
}
