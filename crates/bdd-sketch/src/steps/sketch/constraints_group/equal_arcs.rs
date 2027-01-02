// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch `equal` (equal_arcs) Cucumber steps (#4306).

use super::equal_core::{EQUAL, MARKS};
use super::{common, relation_flow, relation_tool};
use crate::steps::expect;
use crate::steps::sketch::pick::{self, Target};
use crate::steps::sketch::shared_asserts::active_sketch_entities;
use crate::steps::sketch::splines_ellipse_group::ellipse_pick::{covered_areas, is_covered};
use crate::steps::sketch::{measure_tool, relation_checks, trace};
use crate::world::BddWorld;
use cucumber::{given, then, when};

/// A place on the outline of the circle that no menu covers.
fn clear_on_circle(world: &BddWorld) -> Target {
    let rows = active_sketch_entities(world);
    let circle = rows
        .iter()
        .find(|row| row.kind == "circle")
        .expect("a circle");
    let [x, y] = relation_tool::circle_centers(world)[0];
    let around = |step: u8| {
        let (sin, cos) = (f64::from(step) * 0.5).sin_cos();
        [x + circle.radius * cos, y + circle.radius * sin]
    };
    let areas = covered_areas(world);
    let clear = (0..12)
        .map(around)
        .find(|at| !is_covered(&areas, pick::pixel_at(world, *at)));
    Target::At(clear.expect("circle: expected a place that no menu covers"))
}

/// The arc got the radius of the circle, and it had a different one before.
fn arc_is_as_large_as_circle(world: &BddWorld) {
    let rows = active_sketch_entities(world);
    let radius = |kind: &str| {
        rows.iter()
            .find(|row| row.kind == kind)
            .map(|row| row.radius)
    };
    let [arc, circle] = ["arc", "circle"].map(|kind| radius(kind).expect("an arc and a circle"));
    assert!(
        (arc - circle).abs() < 1.0e-6, // tol:test
        "arc: expected the radius {circle} cm of the circle, got {arc}"
    );
}

#[given(
    "a writable copy of `fixtures/cad/equal/arc-circle-right-candidate.opd` is open with Sketch1 being edited in RIGHT view"
)]
fn open_arc_circle(world: &mut BddWorld) {
    common::open_sketch_fixture(world, "fixtures/cad/equal/arc-circle-right-candidate.opd");
}

#[given("an independent three-point arc and the fixed circle are present")]
fn verify_arc_and_fixed_circle(world: &mut BddWorld) {
    expect::sketch_has(world, "arc", 1);
    relation_flow::has(world, "Fix", 1);
    trace::note_start(world);
}

#[given("the user applies Equal to the arc followed by the fixed circle in this session")]
fn apply_equal_arc_then_circle_session(world: &mut BddWorld) {
    let pair = common::arc_and_circle(world);
    relation_flow::relate_and_leave(world, EQUAL, &pair);
}

#[when("the user invoke Equal and select the arc then fixed circle")]
#[when("Equal selects the arc then fixed circle")]
fn equal_selects_arc_then_fixed_circle(world: &mut BddWorld) {
    trace::note_start(world);
    pick::look_at_sketch(world);
    let pair = common::arc_and_circle(world);
    relation_tool::select(world, EQUAL, &pair);
}

#[then("the arc enlarges and paired Equal glyphs appear")]
fn arc_enlarges_with_paired_glyphs(world: &mut BddWorld) {
    relation_flow::has(world, EQUAL, 1);
    relation_flow::note_made(world, EQUAL, 1);
    arc_is_as_large_as_circle(world);
    relation_flow::marks_are(world, EQUAL, MARKS);
}

#[then("the circle stays in place and the first-selection prompt returns")]
fn circle_stays_and_first_prompt_returns(world: &mut BddWorld) {
    let circle = |shapes: Vec<trace::Shape>| shapes.into_iter().find(|it| it.kind == "circle");
    let [old, new] =
        [trace::start(world), trace::shapes(world)].map(|all| circle(all).expect("a circle"));
    assert!(
        new.is_same(&old),
        "the fixed circle: {old:?} became {new:?}"
    );
    relation_tool::asks_first(world);
}

#[given("the arc has been made Equal to a fixed circle of radius 3.600 mm")]
fn verify_arc_equal_to_3600_circle(world: &mut BddWorld) {
    relation_flow::has(world, EQUAL, 1);
    arc_is_as_large_as_circle(world);
}

#[when("Measure selects the arc and circle")]
fn measure_selects_arc_and_circle(world: &mut BddWorld) {
    // The middle of the arc is an item of its own.
    let [_, circle] = common::arc_and_circle(world);
    measure_tool::select(world, &[Target::ArcNearStart, circle]);
}

#[then("both display radius 3.600 mm and diameter 7.200 mm")]
fn both_display_3600_and_7200(world: &mut BddWorld) {
    measure_tool::reports_times(world, "Radius 3.600 mm", 2);
    measure_tool::reports_times(world, "Diameter 7.200 mm", 2);
}

#[then("their displayed lengths are respectively 9.240 mm and 22.619 mm")]
fn lengths_9240_and_22619(world: &mut BddWorld) {
    measure_tool::reports_parts(world, &["Length 9.240 mm", "Length 22.619 mm"]);
}

#[then("their displayed angles are respectively 147.06 and 360.00 degrees")]
fn angles_14706_and_36000(world: &mut BddWorld) {
    measure_tool::reports_parts(world, &["Angle 147.06", "Angle 360.00"]);
}

#[then("their center distance is 9.889 mm")]
fn center_distance_9889(world: &mut BddWorld) {
    measure_tool::reports_parts(world, &["Center Distance 9.889 mm"]);
}

#[when("the user close Measure and undo the relation")]
fn close_measure_and_undo(world: &mut BddWorld) {
    measure_tool::close(world);
    common::undo_step(world);
}

#[then("the arc returns to its smaller size")]
fn arc_returns_smaller(world: &mut BddWorld) {
    trace::is_reverted(world);
    relation_flow::has(world, EQUAL, 0);
}

#[then("the arc returns to its enlarged size with Equal glyphs")]
fn arc_returns_enlarged_with_glyphs(world: &mut BddWorld) {
    trace::came_back(world);
    arc_is_as_large_as_circle(world);
    relation_tool::marks_are_shown(world, EQUAL, MARKS);
}

#[given("the enlarged arc and fixed circle retain their Equal relation")]
#[given("the arc-circle Equal relation is present")]
fn verify_arc_circle_equal_present(world: &mut BddWorld) {
    relation_flow::has(world, EQUAL, 1);
    arc_is_as_large_as_circle(world);
}

#[when("the isolated Equal glyph is right-clicked")]
fn right_click_isolated_equal_glyph(world: &mut BddWorld) {
    trace::note_start(world);
    // The mark of the circle is away from the arc, thus the menu does not cover both curves.
    pick::look_at_sketch(world);
    common::tap_key_step(world, "F8");
    pick::right_click_glyph_near(world, "Equal constraint", Target::CirclePerimeter);
    expect::menu_open(world, true);
}

#[then("both related curves highlight blue and both Equal glyphs highlight red")]
fn both_curves_blue_and_both_glyphs_red(world: &mut BddWorld) {
    pick::target_has_selection_color(world, Target::ArcNearStart, true);
    let circle = clear_on_circle(world);
    pick::target_has_selection_color(world, circle, true);
    relation_flow::selected_marks_are(world, EQUAL, MARKS);
}

#[then("both Equal glyphs disappear and the curves remain visibly in place")]
fn both_equal_glyphs_disappear(world: &mut BddWorld) {
    relation_flow::has(world, EQUAL, 0);
    relation_flow::marks_are(world, EQUAL, 0);
    trace::is_unchanged(world);
}

#[then("the paired glyphs return and then disappear again")]
fn paired_glyphs_return_then_disappear(world: &mut BddWorld) {
    relation_flow::came_in_turn(world, EQUAL, [1, 0]);
    relation_flow::marks_are(world, EQUAL, 0);
}

#[then("all four warning-frequency choices are visible with Always show this message selected")]
fn all_four_prompt_choices_visible(world: &mut BddWorld) {
    relation_checks::offers_four_choices(world);
}

#[then("the first-selection prompt precedes Ready")]
fn first_selection_prompt_precedes_ready(world: &mut BddWorld) {
    // The step before saw the prompt for the first selection after Cancel.
    expect::status(world, &["Ready"]);
}

#[then("the existing Equal glyphs and geometry remain")]
fn existing_equal_glyphs_and_geometry_remain(world: &mut BddWorld) {
    relation_flow::ended_unchanged(world, EQUAL, 1);
    relation_tool::marks_are_shown(world, EQUAL, MARKS);
}

#[then("no warning-frequency choice is changed")]
fn no_warning_frequency_changed(world: &mut BddWorld) {
    let pair = common::arc_and_circle(world);
    relation_flow::is_asked_again(world, EQUAL, &pair);
}
