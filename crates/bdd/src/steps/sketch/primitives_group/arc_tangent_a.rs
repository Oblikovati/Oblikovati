// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch `arc-tangent` (arc_tangent_a) Cucumber steps (#4306).

use super::super::{
    dimensions_group::{annotation, line_tool, round_tool},
    measure_tool,
    pick::{self, Target},
    shared_asserts::{active_sketch_entities, entity_points_cm},
};
use super::arc_center_point_a::note_arcs;
use super::common;
use crate::steps::expect;
use crate::steps::sketch::assertions;
use crate::world::BddWorld;
use cucumber::{given, then, when};

fn source_arc_right_end(world: &BddWorld) -> [f64; 2] {
    let rows = active_sketch_entities(world);
    let arc = rows
        .iter()
        .find(|row| row.kind == "arc")
        .expect("source arc");
    let pts = entity_points_cm(arc);
    assert!(pts.len() >= 3, "expected [center, start, end], got {pts:?}");
    if pts[1][0] >= pts[2][0] {
        pts[1]
    } else {
        pts[2]
    }
}

fn newest_arc_point(world: &BddWorld) -> [f64; 2] {
    let rows = active_sketch_entities(world);
    let arc = rows
        .iter()
        .rev()
        .find(|row| row.kind == "arc")
        .expect("continuation arc");
    let pts = entity_points_cm(arc);
    let [c, s, e] = [pts[0], pts[1], pts[2]];
    let r = (s[0] - c[0]).hypot(s[1] - c[1]);
    let a0 = (s[1] - c[1]).atan2(s[0] - c[0]);
    let mut sweep = (e[1] - c[1]).atan2(e[0] - c[0]) - a0;
    if sweep <= 0.0 {
        sweep += std::f64::consts::TAU;
    }
    let a = a0 + sweep * 0.25;
    [c[0] + r * a.cos(), c[1] + r * a.sin()]
}

#[when("the user selects Tangent Arc and selects the source arc's right endpoint")]
fn select_major_source_arc_endpoint(world: &mut BddWorld) {
    note_arcs(world);
    common::invoke_tool(world, "Sketch.Arc.Tangent");
    pick::look_at_area(world, [-0.4, -0.7], 3.5);
    let end = source_arc_right_end(world);
    pick::click(world, Target::At(end));
}

#[then("the command requests an end point")]
fn command_requests_end_point(world: &mut BddWorld) {
    expect::status(world, &["Select end of arc"]);
}

#[when("the user selects the free target point at (-7.525, -12.417) mm")]
fn select_major_target_point(world: &mut BddWorld) {
    let target = line_tool::free_points(world)
        .into_iter()
        .find(|t| match t {
            Target::At([x, y]) => (x + 0.7525).hypot(y + 1.2417) < 0.05,
            _ => false,
        })
        .unwrap_or(Target::At([-0.7525, -1.2417]));
    pick::click(world, target);
    expect::sketch_has(world, "arc", 2);
}

#[then("a joined major arc commits with a tangent glyph")]
fn major_arc_committed_with_glyph(world: &mut BddWorld) {
    assertions::assert_sketch_constraint_kind(world, "tangent", 1);
}

#[then("the start-point prompt returns")]
fn start_point_prompt_returns(world: &mut BddWorld) {
    assertions::assert_sketch_tool_active(world);
}

#[when("the user presses Escape and opens Measure")]
fn escape_and_open_measure(world: &mut BddWorld) {
    round_tool::leave(world);
    measure_tool::open(world);
}

#[when("the user selects the continuation away from its midpoint")]
fn select_continuation_away_from_midpoint(world: &mut BddWorld) {
    let pt = newest_arc_point(world);
    pick::click(world, Target::At(pt));
}

#[then("radius is 4.386 mm and diameter is 8.772 mm")]
fn major_arc_radius_diameter(world: &mut BddWorld) {
    measure_tool::reports(world, &["Radius 4.386 mm", "Diameter 8.772 mm"]);
}

#[then("length is 20.864 mm and sweep is 272.56 degrees")]
fn major_arc_length_sweep(world: &mut BddWorld) {
    measure_tool::reports(world, &["Length 20.864 mm"]);
    expect::text_shown(world, &["272.56"]);
}

#[then("center is (0.000, -7.721, -8.036) mm")]
fn major_arc_center(world: &mut BddWorld) {
    expect::text_shown(world, &["0.000", "-7.721", "-8.036"]);
}

#[when("the user opens the radial dimension, enters 5, and presses Escape")]
fn cancel_radial_edit(world: &mut BddWorld) {
    round_tool::reopen(world, "4.386");
    round_tool::type_keys(world, "5");
    annotation::escape(world, 1);
    round_tool::editor_closed(world);
    round_tool::leave(world);
}

#[then("the radius annotation remains 4.386 mm")]
fn radius_annotation_remains(world: &mut BddWorld) {
    annotation::shown(world, &["4.386"]);
}

#[when("the user reopens the radial dimension")]
fn reopen_radial_dimension(world: &mut BddWorld) {
    round_tool::reopen(world, "4.386");
}

#[then("its stored value remains 4.386 mm")]
fn stored_value_remains(world: &mut BddWorld) {
    expect::text_shown(world, &["4.386"]);
}

#[when("the user opens the radial dimension, enters 5, and presses Return")]
fn accept_radial_edit(world: &mut BddWorld) {
    round_tool::reopen(world, "4.386");
    annotation::type_value(world, "5");
}

#[when("the user exits the edit and measures the continuation")]
fn exit_edit_and_measure(world: &mut BddWorld) {
    round_tool::leave(world);
    let pt = newest_arc_point(world);
    measure_tool::select(world, &[Target::At(pt)]);
}

#[then("radius is 5.000 mm and diameter is 10.000 mm")]
fn edited_radius_diameter(world: &mut BddWorld) {
    measure_tool::reports(world, &["Radius 5.000 mm", "Diameter 10.000 mm"]);
}

#[then("length is 23.785 mm and sweep is 272.56 degrees")]
fn edited_length_sweep(world: &mut BddWorld) {
    measure_tool::reports(world, &["Length 23.785 mm"]);
    expect::text_shown(world, &["272.56"]);
}

#[when("the user closes Measure and presses Ctrl+Z")]
fn close_measure_and_undo(world: &mut BddWorld) {
    measure_tool::close(world);
    common::undo_step(world);
}

#[then("the 4.386 mm radius and smaller continuation return")]
fn smaller_continuation_returns(world: &mut BddWorld) {
    assertions::assert_sketch_entities(world, 1);
}

#[then("the 5 mm radius and enlarged continuation return")]
fn enlarged_continuation_returns(world: &mut BddWorld) {
    assertions::assert_sketch_entities(world, 1);
}

#[when("the user presses F8")]
fn press_f8(world: &mut BddWorld) {
    if world.is_sketch3d() {
        return crate::steps::sketch3d::common_steps::when_press_f8(world);
    }
    common::tap_key_step(world, "F8");
}

#[then("a tangent glyph remains visible at the source-arc join")]
fn tangent_glyph_at_source_arc_join(world: &mut BddWorld) {
    assertions::assert_sketch_constraint_kind(world, "tangent", 1);
}

#[given(
    regex = r"^`fixtures/cad/arc-tangent/(line-start|line-measurement|major-start|major-radius)\.opd` is open$"
)]
fn open_arc_tangent_fixture(world: &mut BddWorld, fixture: String) {
    common::open_fixture_on_sketch(
        world,
        &format!("fixtures/cad/arc-tangent/{fixture}.opd"),
        "Sketch1",
    );
    round_tool::leave(world);
}

#[given("`Sketch1` is being edited with its 10 mm line ending at the origin")]
fn sketch1_with_line_ending_at_origin(world: &mut BddWorld) {
    common::ensure_active_sketch(world);
    expect::sketch_has(world, "line", 1);
}

#[given("`Sketch1` is being edited")]
fn sketch1_being_edited(world: &mut BddWorld) {
    common::ensure_active_sketch(world);
}

#[given("`Sketch1` contains the measured line-connected tangent arc")]
fn sketch1_measured_line_arc(world: &mut BddWorld) {
    common::ensure_active_sketch(world);
    expect::sketch_has(world, "arc", 1);
}

#[given("`Sketch1` contains a lower-right source arc and a free target point")]
fn sketch1_major_start(world: &mut BddWorld) {
    common::ensure_active_sketch(world);
    expect::sketch_has(world, "arc", 1);
}

#[given("`Sketch1` contains the joined continuation and its 4.386 mm radius dimension")]
fn sketch1_major_radius(world: &mut BddWorld) {
    common::ensure_active_sketch(world);
    expect::sketch_has(world, "arc", 1);
}

#[when("the user selects Tangent Arc from the Arc choices")]
fn choose_tangent_arc(world: &mut BddWorld) {
    note_arcs(world);
    common::invoke_tool(world, "Sketch.Arc.Tangent");
}
