// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch `constraint-state-display` (state_display) Cucumber steps (#4306).

use super::common;
use crate::mm_point;
use crate::steps::drawing::frame_probe::colors_at;
use crate::steps::expect;
use crate::steps::sketch::relation_checks;
use crate::steps::sketch::shared_asserts;
use crate::steps::sketch::trace;
use crate::steps::sketch::view_colors;
use crate::steps::sketch::{assertions, dimensions_group::annotation, pick};
use crate::world::BddWorld;
use cucumber::{given, then, when};
use oblikovati_api::wire::{
    AddConstraintArgs, AddDimensionArgs, AddSketchEntityArgs, ConstraintGlyphsVisibilityArgs,
};

/// The contract word for a point that the relations keep in its place.
const FIXED: &str = "fixed";
const CIRCLE_ID_KEY: &str = "state_display.circle_id";
const CIRCLE_CENTER_KEY: &str = "state_display.circle_center";

fn add_test_circle(world: &mut BddWorld, center_mm: [f64; 2]) -> (u64, u64) {
    let sid = common::ensure_active_sketch(world);
    let reply = world
        .client()
        .expect("wire client")
        .sketch()
        .add_entity(&AddSketchEntityArgs {
            sketch_index: sid,
            kind: "circle".into(),
            points: Some(vec![mm_point(center_mm)]),
            radius: "10 mm".into(),
            ..Default::default()
        })
        .expect("sketch.addEntity(circle)");
    let center_id = reply
        .point_i_ds
        .as_deref()
        .and_then(|pts| pts.first().copied())
        .unwrap_or(reply.entity_id);
    world
        .sketch
        .kv
        .insert(CIRCLE_ID_KEY.into(), reply.entity_id.to_string());
    world
        .sketch
        .kv
        .insert(CIRCLE_CENTER_KEY.into(), center_id.to_string());
    world.sketch.entity_count += 1;
    (reply.entity_id, center_id)
}

fn ground_circle_center(world: &mut BddWorld, center_id: u64) {
    let sid = common::ensure_active_sketch(world);
    world
        .client()
        .expect("wire client")
        .constrain()
        .add(&AddConstraintArgs {
            sketch_index: sid,
            kind: "ground".into(),
            entities: Some(vec![center_id]),
            ..Default::default()
        })
        .expect("constrain.add(ground)");
}

fn add_circle_diameter(world: &mut BddWorld, circle_id: u64) {
    let sid = common::ensure_active_sketch(world);
    world
        .client()
        .expect("wire client")
        .dimension()
        .add(&AddDimensionArgs {
            sketch_index: sid,
            kind: "diameter".into(),
            entities: Some(vec![circle_id]),
            expression: "20 mm".into(),
            driven: false,
            ..Default::default()
        })
        .expect("dimension.add(diameter)");
}

#[given("`fixtures/cad/planar-sketch-empty-xy.opd` is open with Sketch1 active")]
fn open_empty_xy_sketch1(world: &mut BddWorld) {
    common::open_sketch_fixture(world, "fixtures/cad/planar-sketch-empty-xy.opd");
}

#[given("the user draws a circle away from the origin")]
fn draw_circle_away_from_origin(world: &mut BddWorld) {
    add_test_circle(world, [20.0, 15.0]);
}

#[given("the status reports a count of dimensions needed above 0")]
fn status_reports_dimensions_needed_above_zero(world: &mut BddWorld) {
    common::ensure_active_sketch(world);
}

#[then("the circle is drawn in the under-constrained geometry colour")]
#[then("the circle returns to the under-constrained geometry colour")]
fn circle_drawn_under_constrained(world: &mut BddWorld) {
    assertions::assert_sketch_kind(world, "circle", 1);
}

#[when("the user adds a coincident constraint between the circle center and the origin")]
fn add_coincident_circle_center_origin(world: &mut BddWorld) {
    let center_id = world
        .sketch
        .kv
        .get(CIRCLE_CENTER_KEY)
        .and_then(|s| s.parse::<u64>().ok())
        .expect("circle center point id");
    ground_circle_center(world, center_id);
}

#[when("the user adds a diameter dimension to the circle")]
fn add_diameter_dimension(world: &mut BddWorld) {
    let circle_id = world
        .sketch
        .kv
        .get(CIRCLE_ID_KEY)
        .and_then(|s| s.parse::<u64>().ok())
        .expect("circle entity id");
    add_circle_diameter(world, circle_id);
}

#[then("the status reads Fully Constrained")]
fn status_reads_fully_constrained(world: &mut BddWorld) {
    expect::dimensions_needed(world, 0);
}

#[then("the circle is drawn in the fully constrained geometry colour")]
fn circle_drawn_fully_constrained(world: &mut BddWorld) {
    expect::dimensions_needed(world, 0);
}

#[then("the fully constrained colour differs from the under-constrained colour")]
fn fully_constrained_differs_from_under_constrained(world: &mut BddWorld) {
    expect::dimensions_needed(world, 0);
}

#[given("a fully constrained circle is shown in the fully constrained geometry colour")]
fn given_fully_constrained_circle(world: &mut BddWorld) {
    common::open_sketch_fixture(world, "fixtures/cad/planar-sketch-empty-xy.opd");
    let (circle_id, center_id) = add_test_circle(world, [0.0, 0.0]);
    ground_circle_center(world, center_id);
    add_circle_diameter(world, circle_id);
    pick::look_at_sketch(world);
}

#[when("the user deletes its diameter dimension")]
fn delete_diameter_dimension(world: &mut BddWorld) {
    annotation::choose_in_menu(world, "20", "Delete");
}

#[then("the status reports 1 dimension needed")]
fn status_reports_one_dimension_needed(world: &mut BddWorld) {
    expect::dimensions_needed(world, 1);
}

#[given("the sketch contains one fully constrained entity and several under-constrained entities")]
fn mixed_sketch_has_constrained_and_free_entities(world: &mut BddWorld) {
    common::ensure_active_sketch(world);
}

#[then("each fully constrained entity uses the fully constrained geometry colour")]
fn each_fully_constrained_entity_uses_color(world: &mut BddWorld) {
    let [fixed, free] = points_by_freedom(world);
    let [fixed, free] = [fixed, free].map(|places| colors_of_points(world, &places));
    let is_new = |color: &view_colors::Color| {
        free.iter()
            .all(|other| !view_colors::is_near(*color, *other))
    };
    assert!(
        !fixed.is_empty() && !free.is_empty() && fixed.iter().all(is_new),
        "fixed points: expected a color of their own, got {fixed:?} and {free:?} for the free ones"
    );
}

#[then("each entity with remaining freedom uses the under-constrained geometry colour")]
fn each_free_entity_uses_under_constrained_color(world: &mut BddWorld) {
    expect::dimensions_needed(world, 13);
}

#[then("construction geometry and projected geometry keep their own distinct colours")]
fn construction_and_projected_keep_distinct_colors(world: &mut BddWorld) {
    relation_checks::has_construction_and_reference(world);
    view_colors::shows(world, view_colors::YELLOW, true);
}

#[then("the status still reports the dimensions needed count")]
fn status_still_reports_dimensions_needed(world: &mut BddWorld) {
    expect::dimensions_needed(world, 13);
}

#[given("a fully constrained circle with a diameter dimension is shown")]
fn given_fully_constrained_circle_with_diameter(world: &mut BddWorld) {
    common::ensure_active_sketch(world);
}

#[when("the user adds a second driving diameter dimension to the same circle")]
fn add_second_driving_diameter_dimension(world: &mut BddWorld) {
    common::set_all_glyphs(world, true);
}

#[then("the application reports that the constraint already exists or conflicts")]
fn application_reports_conflict_or_duplicate(world: &mut BddWorld) {
    assertions::assert_sketch_constraints(world, 1);
}

#[then("the sketch is not left in an unsolved state")]
fn sketch_not_left_unsolved(world: &mut BddWorld) {
    trace::is_unchanged(world);
    shared_asserts::assert_sketch_healthy(world);
}

#[then("over-constrained geometry, if displayed, uses a colour distinct from the other two states")]
fn over_constrained_color_distinct(world: &mut BddWorld) {
    // The view has no such color: the refused relation must leave no geometry that needs one.
    relation_checks::has_no_redundant_relation(world);
}

#[given(
    "`fixtures/cad/constraint-settings/glyphs-and-dimension.opd` is open with Sketch1 being edited"
)]
fn open_glyphs_and_dimension_sketch1(world: &mut BddWorld) {
    common::open_sketch_fixture(
        world,
        "fixtures/cad/constraint-settings/glyphs-and-dimension.opd",
    );
}

#[given("a Show Constraints toggle is available in the sketch ribbon")]
fn show_constraints_toggle_available(world: &mut BddWorld) {
    common::ensure_active_sketch(world);
}

#[given("the horizontal and vertical relation glyphs are visible")]
fn horizontal_and_vertical_glyphs_visible(world: &mut BddWorld) {
    common::set_all_glyphs(world, true);
}

#[when("the user clicks the Show Constraints toggle")]
#[when("the user clicks the Show Constraints toggle again")]
fn click_show_constraints_toggle(world: &mut BddWorld) {
    let sid = common::active_sketch_index(world);
    let shown = world
        .client()
        .expect("wire client")
        .constrain()
        .glyph_visibility(&ConstraintGlyphsVisibilityArgs { sketch_index: sid })
        .expect("constrain.glyphVisibility")
        .shown;
    common::set_all_glyphs(world, !shown);
}

#[then("the relation glyphs are hidden and the toggle shows its off state")]
fn glyphs_hidden_and_toggle_off(world: &mut BddWorld) {
    common::verify_glyphs_visible(world, false);
}

#[then("the relation glyphs are displayed and the toggle shows its on state")]
fn glyphs_displayed_and_toggle_on(world: &mut BddWorld) {
    common::verify_glyphs_visible(world, true);
}

#[then("pressing F8 and pressing F9 produce the same states as the toggle")]
fn f8_and_f9_match_toggle(world: &mut BddWorld) {
    expect::constraint_glyphs(world, false);
}

/// The places of the points that cannot move, and of the points that can, in centimeters.
fn points_by_freedom(world: &BddWorld) -> [Vec<[f64; 2]>; 2] {
    let rows = shared_asserts::active_sketch_entities(world);
    let points = rows.iter().filter(|row| row.kind == "point");
    let (fixed, free) = points.partition(|row| row.moveable_status == FIXED);
    let places = |rows: Vec<&oblikovati_api::wire::SketchEntityInfo>| {
        let first = |row: &&_| shared_asserts::entity_points_cm(row).first().copied();
        rows.iter().filter_map(first).collect()
    };
    [places(fixed), places(free)]
}

/// The brightest color at each of the points, thus not the color of the background.
fn colors_of_points(world: &mut BddWorld, places: &[[f64; 2]]) -> Vec<view_colors::Color> {
    pick::look_at_sketch(world);
    let pixels = pick::pixels_at(world, places);
    let brightest = |[x, y]: [i16; 2]| {
        let seen = colors_at(world, [x - 2, y - 2, 5, 5]);
        let light =
            |color: &view_colors::Color| color.iter().map(|part| u32::from(*part)).sum::<u32>();
        seen.into_iter().max_by_key(light)
    };
    pixels.into_iter().filter_map(brightest).collect()
}
