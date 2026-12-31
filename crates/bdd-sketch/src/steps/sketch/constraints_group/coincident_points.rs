// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch `coincident` (coincident_points) Cucumber steps (#4306).

use super::{coincident_fixtures, coincident_overlap, common};
use crate::steps::expect;
use crate::steps::sketch::dimensions_group::line_tool;
use crate::steps::sketch::pick::{self, Target};
use crate::steps::sketch::shared_asserts::{active_sketch_entities, distance, entity_points_cm};
use crate::steps::sketch::{measure_tool, model_checks, relation_checks, trace};
use crate::wait::wait_for;
use crate::world::BddWorld;
use cucumber::{given, then, when};
use std::time::Duration;

const SOLVE_TIME: Duration = Duration::from_millis(3000);
const RECTANGLE_SIDES: usize = 4;

/// The two free points: the one at the upper left, and the one at the lower right. The words are for
/// the axes of the sketch, because this application shows a YZ sketch with the model Y up.
///
/// # Example
/// `let [upper, lower] = corner_points_cm(world);`
pub(super) fn corner_points_cm(world: &BddWorld) -> [[f64; 2]; 2] {
    let mut places = coincident_fixtures::separate_points_cm(world);
    places.sort_by(|a, b| a[0].total_cmp(&b[0]));
    let [first, second] = places;
    assert!(
        distance(first, second) > 1.0e-3,
        "points: expected two places, got {first:?} and {second:?} (cm)"
    );
    places
}

#[given("two separate standalone points")]
#[given("two separate standalone points at the recorded upper-left and lower-right positions")]
fn separate_points(world: &mut BddWorld) {
    corner_points_cm(world);
}

#[when("the user invoke Coincident and select the upper-left point")]
#[when("the user invokes Coincident and selects the upper-left point")]
fn first_pick(world: &mut BddWorld) {
    pick::look_at_sketch(world);
    common::invoke_tool(world, "Sketch.Coincident");
    let [upper, _] = corner_points_cm(world);
    pick::click(world, Target::At(upper));
}

#[then("the prompt requests a second curve or point")]
fn second_prompt(world: &mut BddWorld) {
    expect::status(world, &["Select the next entity"]);
}

#[when("the user select the lower-right point")]
#[when("the user selects the lower-right point")]
fn second_pick(world: &mut BddWorld) {
    let [_, lower] = corner_points_cm(world);
    pick::click(world, Target::At(lower));
}

#[then("it moves onto the first point and a coincidence marker appears there")]
#[then("the points share a visible position and a coincidence marker appears there")]
#[then("the points share a visible position and a Coincident marker appears there")]
#[then("their shared visible position returns")]
#[then("the placement remains")]
pub(super) fn points_joined(world: &mut BddWorld) {
    let gap = || {
        let [first, second] = coincident_fixtures::separate_points_cm(world);
        distance(first, second)
    };
    let joined = wait_for(SOLVE_TIME, || (gap() < 1.0e-6).then_some(()));
    assert!(
        joined.is_some(),
        "points: expected at one place, got {} cm between them",
        gap()
    );
    relation_checks::relation_count(world, "coincident", 1);
    relation_checks::joint_is_there(world, true);
}

#[then("the prompt returns to the first curve or point")]
fn first_prompt(world: &mut BddWorld) {
    expect::status(world, &["Select sketch entities to constrain"]);
}

#[when("the user undo the relation")]
#[when("the user undoes the relation")]
fn undo_relation(world: &mut BddWorld) {
    common::undo_step(world);
}

#[when("the user redo the relation")]
#[when("the user redoes the relation")]
fn redo_relation(world: &mut BddWorld) {
    common::redo_step(world);
}

#[then("both points appear separately again")]
fn points_separate(world: &mut BddWorld) {
    trace::is_reverted(world);
    relation_checks::relation_count(world, "coincident", 0);
    corner_points_cm(world);
}

#[given("an arc from (10,0) to (0,10.000000001) about the origin in a sketch")]
fn given_arc_offset_1e9(world: &mut BddWorld) {
    let sid = common::ensure_active_sketch(world);
    world
        .client()
        .expect("wire client")
        .sketch()
        .add_entity(&oblikovati_api::wire::AddSketchEntityArgs {
            sketch_index: sid,
            kind: "arc".into(),
            points: Some(vec![
                crate::mm_point([0.0, 0.0]),
                crate::mm_point([10.0, 0.0]),
                crate::mm_point([0.0, 10.000_000_001]),
            ]),
            radius: "10 mm".into(),
            ..Default::default()
        })
        .expect("sketch.addEntity(arc)");
}

#[when("a line is added from (0,10.000000001) to (-10,10.000000001) through the bridge")]
fn when_line_offset_1e9(world: &mut BddWorld) {
    common::seed_line(world, [0.0, 10.000_000_001], [-10.0, 10.000_000_001]);
    common::solve_active(world);
}

#[then("the line is created with its start joined to the arc end")]
fn then_line_joined_to_arc_end(world: &mut BddWorld) {
    let rows = active_sketch_entities(world);
    let last = |kind: &str| {
        let row = rows.iter().rev().find(|row| row.kind == kind);
        entity_points_cm(row.unwrap_or_else(|| panic!("sketch: expected a {kind:?}")))
    };
    let [start, end] = [last("line")[0], last("arc")[2]];
    assert!(
        distance(start, end) < 1.0e-6,
        "line start {start:?}: expected on the arc end {end:?} (cm)"
    );
}

#[then("the sketch solve does not stall, as it does not for offsets of 1e-8 or 1e-10")]
fn then_solve_does_not_stall(world: &mut BddWorld) {
    expect::no_dialog_except(world, &[]);
    expect::status(world, &["Ready"]);
}

#[given("the point-to-line Coincident relation is retained")]
fn verify_retained_point_on_line(world: &mut BddWorld) {
    relation_checks::relation_count(world, "pointOnLine", 1);
}

#[when("the user use Measure to select the two recorded line-span locations")]
fn measure_line_span_endpoints(world: &mut BddWorld) {
    pick::look_at_sketch(world);
    measure_tool::select(world, &coincident_overlap::short_line_ends(world));
}

#[then(
    "their displayed Point positions are (0.000, -19.874, 32.017) and (0.000, -29.952, 18.178) millimetres"
)]
fn displayed_span_positions(world: &mut BddWorld) {
    measure_tool::reports_parts(world, &["0.000, -19.874, 32.017", "0.000, -29.952, 18.178"]);
}

#[then("their separation is 17.120 mm")]
fn displayed_span_separation(world: &mut BddWorld) {
    measure_tool::reports(world, &["Minimum Distance 17.120 mm"]);
}

#[then("the selected short Curve also measures 17.120 mm")]
fn measure_short_curve_also(world: &mut BddWorld) {
    measure_tool::select(world, &[coincident_overlap::on_short_line(world)]);
    measure_tool::reports(world, &["Length 17.120 mm"]);
}

#[then(
    "interpreting those measured points as endpoints, a projection of the constrained point falls beyond the first end of the span"
)]
fn projection_beyond_first_end(world: &mut BddWorld) {
    let part = coincident_overlap::part_along_short_line(world);
    assert!(
        !(0.0..=1.0).contains(&part),
        "constrained point: expected beyond an end of the span, got the part {part} of it"
    );
}

#[given(
    "a writable copy of `fixtures/cad/planar-t-junction/rectangle-two-branches-candidate.opd` is open"
)]
fn open_planar_junction_fixture(world: &mut BddWorld) {
    common::open_sketch_fixture(
        world,
        "fixtures/cad/planar-t-junction/rectangle-two-branches-candidate.opd",
    );
}

#[given("the user edits Sketch1 with no sketch command active")]
fn edit_sketch1_ready(world: &mut BddWorld) {
    model_checks::edited_sketch_is(world, "Sketch1");
    expect::status(world, &["Ready"]);
}

#[given("the rectangle edge and two branch lines meet at the shared junction")]
fn verify_junction_branches(world: &mut BddWorld) {
    pick::look_at_sketch(world);
    let rows = active_sketch_entities(world);
    let count = rows.iter().filter(|row| row.kind == "line").count();
    let lines: Vec<_> = (0..count)
        .map(|number| line_tool::ends(world, number))
        .collect();
    let meets = |at: [f64; 2]| {
        let on_line = |[from, to]: &&[[f64; 2]; 2]| {
            distance(*from, at) + distance(*to, at) - distance(*from, *to) < 1.0e-6
        };
        lines.iter().filter(on_line).count() >= 3
    };
    assert!(
        lines.iter().flatten().any(|at| meets(*at)),
        "junction: expected a rectangle edge and two branches at one place, got {lines:?} (cm)"
    );
}

#[given("geometric constraint glyphs are hidden with F9")]
fn hide_constraint_glyphs_f9(world: &mut BddWorld) {
    if world.is_sketch3d() {
        return crate::steps::sketch3d::common_steps::when_press_f9(world);
    }
    common::set_all_glyphs(world, false);
}

#[when("the user right-clicks an unobstructed interior portion of the second branch line")]
fn right_click_second_branch(world: &mut BddWorld) {
    pick::look_at_sketch(world);
    let place = on_second_branch(world, 0.8);
    pick::right_click(world, Target::At(place));
}

#[then("the branch line appears in the selection color")]
fn branch_line_selected(world: &mut BddWorld) {
    let rows = active_sketch_entities(world);
    let branches = rows.iter().filter(|row| row.kind == "line").count() - RECTANGLE_SIDES;
    if branches == 1 {
        return pick::target_has_selection_color(world, Target::Line, true);
    }
    // The menu covers the lower part of the branch.
    let place = on_second_branch(world, 0.2);
    pick::has_selection_color(world, place, true);
}

#[then("the context list offers Delete Coincident Constraint")]
fn context_list_offers_delete_coincident(world: &mut BddWorld) {
    expect::text_shown(world, &["Delete Coincident Constraint"]);
}

#[then("the rectangle edge, both branch lines and their shared junction remain in place")]
fn junction_remains_in_place(world: &mut BddWorld) {
    trace::is_unchanged(world);
}

#[then("the context menu closes without removing geometry or constraints")]
fn menu_closes_without_removing(world: &mut BddWorld) {
    expect::menu_open(world, false);
    trace::is_unchanged(world);
    relation_checks::ends_overlap(world);
}

/// The place on the second branch at `part` of its length from the junction, in centimeters.
fn on_second_branch(world: &BddWorld, part: f64) -> [f64; 2] {
    let rows = active_sketch_entities(world);
    let count = rows.iter().filter(|row| row.kind == "line").count();
    let mut ends = line_tool::ends(world, count - 1);
    // The branch goes down from the junction.
    ends.sort_by(|a, b| b[1].total_cmp(&a[1]));
    [0, 1].map(|axis| ends[0][axis] + part * (ends[1][axis] - ends[0][axis]))
}
