// SPDX-License-Identifier: GPL-2.0-only
//! Native window BDD steps for `features/sketch/constraint-state-display`.
use super::super::ApplicationWorld;
use super::super::diagnostics;
use cucumber::{given, then, when};
use oblikovati_model::sketch::{SketchEntityConstraintState, SketchEntityId};
use oblikovati_viewport::ViewportPhysicalKey;

#[path = "helpers.rs"]
mod helpers;
use helpers::*;

// Scenario 01: Colour sketch geometry by constraint state

#[given("`fixtures/cad/planar-sketch-empty-xy.opd` is open with Sketch1 active")]
fn open_empty_xy_sketch1(world: &mut ApplicationWorld) {
    open_fixture_and_edit_sketch(world, "fixtures/cad/planar-sketch-empty-xy.opd", "Sketch1");
}

#[given("the user draws a circle away from the origin")]
fn draw_circle_away_from_origin(world: &mut ApplicationWorld) {
    draw_circle_at(world, [2.0, 1.5], 1.0);
    fit_view(world);
}

#[given("the status reports a count of dimensions needed above 0")]
fn status_reports_dimensions_needed_above_zero(world: &mut ApplicationWorld) {
    assert!(
        world.status_shows("dimension"),
        "expected status bar to report dimensions needed, got: {:?}",
        world.status_text()
    );
}

#[then("the circle is drawn in the under-constrained geometry colour")]
#[then("the circle returns to the under-constrained geometry colour")]
fn circle_drawn_under_constrained(world: &mut ApplicationWorld) {
    let palette = active_palette(world);
    let states = entity_constraint_states(world);
    let circle_id = world
        .edited_geometry()
        .circles()
        .last()
        .expect("expected circle")
        .id;
    assert_eq!(
        states.get(&circle_id),
        Some(&SketchEntityConstraintState::UnderConstrained)
    );
    let px = circle_circumference_pixel(world, -std::f64::consts::FRAC_PI_2);
    assert_pixel_matches_color(world, px, palette.geometry(), "under-constrained circle");
}

#[when("the user adds a coincident constraint between the circle center and the origin")]
fn add_coincident_circle_center_origin(world: &mut ApplicationWorld) {
    constrain_circle_center_to_origin(world);
}

#[when("the user adds a diameter dimension to the circle")]
fn add_diameter_dimension(world: &mut ApplicationWorld) {
    add_diameter_dimension_to_circle(world, true, [1.8, 1.2]);
    fit_view(world);
}

#[then("the status reads Fully Constrained")]
fn status_reads_fully_constrained(world: &mut ApplicationWorld) {
    world.expect_status("Fully Constrained");
}

#[then("the circle is drawn in the fully constrained geometry colour")]
fn circle_drawn_fully_constrained(world: &mut ApplicationWorld) {
    let palette = active_palette(world);
    let states = entity_constraint_states(world);
    let circle_id = world
        .edited_geometry()
        .circles()
        .last()
        .expect("expected circle")
        .id;
    assert_eq!(
        states.get(&circle_id),
        Some(&SketchEntityConstraintState::FullyConstrained)
    );
    let px = circle_circumference_pixel(world, -std::f64::consts::FRAC_PI_2);
    assert_pixel_matches_color(
        world,
        px,
        palette.fully_constrained(),
        "fully constrained circle",
    );
}

#[then("the fully constrained colour differs from the under-constrained colour")]
fn fully_constrained_differs_from_under_constrained(world: &mut ApplicationWorld) {
    let palette = active_palette(world);
    assert_ne!(palette.fully_constrained(), palette.geometry());
}

// Scenario 02: Geometry colour follows constraint edits and undo

#[given("a fully constrained circle is shown in the fully constrained geometry colour")]
fn given_fully_constrained_circle(world: &mut ApplicationWorld) {
    setup_fully_constrained_circle(world);
    circle_drawn_fully_constrained(world);
}

#[when("the user deletes its diameter dimension")]
fn delete_diameter_dimension(world: &mut ApplicationWorld) {
    let annotations = crate::HeadSketchWork::sketch_dimension_annotations(&world.app().owner)
        .expect("dimension annotations");
    let label = annotations
        .labels
        .first()
        .expect("expected diameter dimension label");
    let pos = if let Some([a, b]) = label.line {
        world.sketch_pixel_of([(a[0] + b[0]) * 0.5, (a[1] + b[1]) * 0.5])
    } else {
        world.sketch_pixel_of(label.position)
    };
    synthetic_right_click(world, pos);
    let delete = world
        .frame
        .runs
        .iter()
        .rev()
        .find(|run| run.text == "Delete")
        .expect("expected Delete in dimension context menu")
        .center();
    synthetic_click(world, diagnostics::pointer_pixels(delete));
    world.pump(Vec::new());
    world.pump(Vec::new());
}

#[then("the status reports 1 dimension needed")]
fn status_reports_one_dimension_needed(world: &mut ApplicationWorld) {
    world.expect_status("1 dimension needed");
}

// Scenario 03: Colour only the geometry affected by each constraint state

#[given("`fixtures/cad/degrees-of-freedom/mixed-13.opd` is open with Sketch2 active")]
fn open_mixed_13_sketch2(world: &mut ApplicationWorld) {
    open_fixture_and_edit_sketch(
        world,
        "fixtures/cad/degrees-of-freedom/mixed-13.opd",
        "Sketch2",
    );
}

#[given("the sketch contains one fully constrained entity and several under-constrained entities")]
fn mixed_sketch_has_constrained_and_free_entities(world: &mut ApplicationWorld) {
    fit_view(world);
    fix_circle_center(world);
    add_diameter_dimension_to_circle(world, true, [1.8, 1.2]);
    fit_view(world);
    // Mark oblique line 13 as construction geometry via its native context menu.
    let line_px = line_midpoint_pixel(world, SketchEntityId(13));
    synthetic_right_click(world, line_px);
    let construction = diagnostics::pointer_pixels(world.run("Construction").center());
    synthetic_click(world, construction);
    world.escape();
    world.pump(Vec::new());
    world.pump(Vec::new());
    let states = entity_constraint_states(world);
    assert_eq!(
        states.get(&SketchEntityId(15)),
        Some(&SketchEntityConstraintState::FullyConstrained)
    );
    assert_eq!(
        states.get(&SketchEntityId(7)),
        Some(&SketchEntityConstraintState::UnderConstrained)
    );
    assert_eq!(
        states.get(&SketchEntityId(13)),
        Some(&SketchEntityConstraintState::Construction)
    );
    assert_eq!(
        states.get(&SketchEntityId(2)),
        Some(&SketchEntityConstraintState::Projected)
    );
}

#[then("each fully constrained entity uses the fully constrained geometry colour")]
fn each_fully_constrained_entity_uses_color(world: &mut ApplicationWorld) {
    let palette = active_palette(world);
    let px = circle_circumference_pixel(world, std::f64::consts::FRAC_PI_4);
    assert_pixel_matches_color(
        world,
        px,
        palette.fully_constrained(),
        "fully constrained circle in mixed sketch",
    );
}

#[then("each entity with remaining freedom uses the under-constrained geometry colour")]
fn each_free_entity_uses_under_constrained_color(world: &mut ApplicationWorld) {
    let palette = active_palette(world);
    let px = line_midpoint_pixel(world, SketchEntityId(8));
    assert_pixel_matches_color(
        world,
        px,
        palette.geometry(),
        "under-constrained line in mixed sketch",
    );
}

#[then("construction geometry and projected geometry keep their own distinct colours")]
fn construction_and_projected_keep_distinct_colors(world: &mut ApplicationWorld) {
    let palette = active_palette(world);
    assert_ne!(palette.construction(), palette.geometry());
    assert_ne!(palette.construction(), palette.fully_constrained());
    assert_ne!(palette.projected(), palette.geometry());
    assert_ne!(palette.projected(), palette.fully_constrained());
    assert_ne!(palette.construction(), palette.projected());
    let construction_px = line_midpoint_pixel(world, SketchEntityId(13));
    assert_pixel_matches_color(
        world,
        construction_px,
        palette.construction(),
        "construction line",
    );
    let projected_px = world.sketch_pixel_of([0.0, 0.0]);
    assert_pixel_matches_color(
        world,
        projected_px,
        palette.projected(),
        "projected origin point",
    );
}

#[then("the status still reports the dimensions needed count")]
fn status_still_reports_dimensions_needed(world: &mut ApplicationWorld) {
    assert!(
        world.status_shows("dimension"),
        "expected status bar to still report dimensions needed, got: {:?}",
        world.status_text()
    );
}

// Scenario 04: Reject a redundant constraint and flag the conflict state

#[given("a fully constrained circle with a diameter dimension is shown")]
fn given_fully_constrained_circle_with_diameter(world: &mut ApplicationWorld) {
    setup_fully_constrained_circle(world);
}

#[when("the user adds a second driving diameter dimension to the same circle")]
fn add_second_driving_diameter_dimension(world: &mut ApplicationWorld) {
    add_diameter_dimension_to_circle(world, false, [-1.8, -1.2]);
    world.pump(Vec::new());
}

#[then("the application reports that the constraint already exists or conflicts")]
fn application_reports_conflict_or_duplicate(world: &mut ApplicationWorld) {
    let text = world.text();
    let reported = text.contains("already exists")
        || text.contains("over-constrain")
        || diagnostics::window_geometry("Create Diameter Dimension").is_some();
    assert!(
        reported,
        "expected duplicate/over-constrained report in UI; got text: {text}"
    );
    if world.text().contains("Cancel") {
        let cancel = diagnostics::pointer_pixels(world.run("Cancel").center());
        synthetic_click(world, cancel);
    }
    world.escape();
    world.pump(Vec::new());
    world.pump(Vec::new());
}

#[then("the sketch is not left in an unsolved state")]
fn sketch_not_left_unsolved(world: &mut ApplicationWorld) {
    world.expect_status("Fully Constrained");
    assert_eq!(world.edited_geometry().dimensional_constraints().count(), 1);
}

#[then("over-constrained geometry, if displayed, uses a colour distinct from the other two states")]
fn over_constrained_color_distinct(world: &mut ApplicationWorld) {
    let palette = active_palette(world);
    assert_ne!(palette.over_constrained(), palette.geometry());
    assert_ne!(palette.over_constrained(), palette.fully_constrained());
}

// Scenario 05: Toggle constraint glyphs from a visible Show Constraints control

#[given(
    "`fixtures/cad/constraint-settings/glyphs-and-dimension.opd` is open with Sketch1 being edited"
)]
fn open_glyphs_and_dimension_sketch1(world: &mut ApplicationWorld) {
    open_fixture_and_edit_sketch(
        world,
        "fixtures/cad/constraint-settings/glyphs-and-dimension.opd",
        "Sketch1",
    );
    fit_view(world);
}

#[given("a Show Constraints toggle is available in the sketch ribbon")]
fn show_constraints_toggle_available(world: &mut ApplicationWorld) {
    ensure_constrain_panel_open(world);
    world.expect_text("Show Constraints");
}

#[given("the horizontal and vertical relation glyphs are visible")]
fn horizontal_and_vertical_glyphs_visible(world: &mut ApplicationWorld) {
    if !world.state().sketch_constraints_shown {
        ensure_constrain_panel_open(world);
        let btn = diagnostics::pointer_pixels(world.run("Show Constraints").center());
        synthetic_click(world, btn);
        world.pump(Vec::new());
        world.pump(Vec::new());
    }
    assert!(world.state().sketch_constraints_shown);
    world.expect_annotation("H");
    world.expect_annotation("V");
}

#[when("the user clicks the Show Constraints toggle")]
#[when("the user clicks the Show Constraints toggle again")]
fn click_show_constraints_toggle(world: &mut ApplicationWorld) {
    ensure_constrain_panel_open(world);
    let btn = diagnostics::pointer_pixels(world.run("Show Constraints").center());
    synthetic_click(world, btn);
    world.escape();
    world.pump(Vec::new());
    world.pump(Vec::new());
}

#[then("the relation glyphs are hidden and the toggle shows its off state")]
fn glyphs_hidden_and_toggle_off(world: &mut ApplicationWorld) {
    assert!(!world.state().sketch_constraints_shown);
    world.expect_no_annotation("H");
    world.expect_no_annotation("V");
}

#[then("visible geometry and dimension annotations remain")]
fn geometry_and_dimensions_remain(world: &mut ApplicationWorld) {
    let palette = active_palette(world);
    let line_px = world.sketch_pixel_of([3.0, -0.75]);
    assert_pixel_matches_color(world, line_px, palette.geometry(), "vertical line");
    world.expect_annotation("40");
}

#[then("the relation glyphs are displayed and the toggle shows its on state")]
fn glyphs_displayed_and_toggle_on(world: &mut ApplicationWorld) {
    assert!(world.state().sketch_constraints_shown);
    world.expect_annotation("H");
    world.expect_annotation("V");
}

#[then("pressing F8 and pressing F9 produce the same states as the toggle")]
fn f8_and_f9_match_toggle(world: &mut ApplicationWorld) {
    world.escape();
    world.pump(Vec::new());
    world.key(ViewportPhysicalKey::F9, false);
    world.pump(Vec::new());
    world.pump(Vec::new());
    glyphs_hidden_and_toggle_off(world);
    world.key(ViewportPhysicalKey::F8, false);
    world.pump(Vec::new());
    world.pump(Vec::new());
    glyphs_displayed_and_toggle_on(world);
}
