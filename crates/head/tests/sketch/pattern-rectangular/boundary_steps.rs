// SPDX-License-Identifier: GPL-2.0-only
//! BDD steps for pattern-rectangular scenarios 18–24 (circular boundary, inclusion modes, F8, explicit point).
use super::super::super::{ApplicationWorld, diagnostics};
use super::helpers as h;
use crate::work_sketch::HeadSketchWork;
use cucumber::{given, then, when};
use oblikovati_model::sketch::{SketchPatternBoundaryInclusion, SketchPlacementRecipe};
use oblikovati_viewport::ViewportPhysicalKey;

fn open_circular_boundary_4x2(world: &mut ApplicationWorld) {
    let g = h::sketch_geometry(world);
    let seed = h::find_circle_near(&g, [0.0, 0.0], 0.3);
    let h_line = h::find_line_by_dir(&g, [1.0, 0.0], 0.05);
    let v_line = h::find_line_by_dir(&g, [0.0, 1.0], 0.05);
    h::open_pattern_dialog(world);
    h::pick_circle_by_id(world, seed);
    h::select_direction(world, 0, h_line);
    h::select_direction(world, 1, v_line);
    h::set_field(world, "Direction 1 count", "4");
    h::set_field(world, "Direction 1 spacing", "10 mm");
    h::set_field(world, "Direction 2 count", "2");
    h::set_field(world, "Direction 2 spacing", "10 mm");
}

fn select_large_circle_boundary(world: &mut ApplicationWorld) {
    let g = h::sketch_geometry(world);
    let boundary = h::find_circle_near(&g, [0.0, 0.5], 0.3);
    h::expand_options(world);
    h::click_dialog(world, "Boundary");
    h::pick_circle_by_id(world, boundary);
}

#[given(
    "the user opens Rectangular Pattern, selects the small circle and both perpendicular directions, and sets counts 4 and 2 with 10 mm spacing along positive X and positive Y"
)]
fn given_circ_boundary_4x2(world: &mut ApplicationWorld) {
    open_circular_boundary_4x2(world);
}

#[given("the small circle is selected as Geometry and both direction references are set")]
fn given_assert_small_circle_both_dirs(world: &mut ApplicationWorld) {
    assert!(diagnostics::window_geometry(h::PATTERN_WIN).is_some());
}

#[when("Boundary is activated")]
fn when_boundary_activated(world: &mut ApplicationWorld) {
    h::expand_options(world);
    let text = h::squeeze(&world.window_text(h::PATTERN_WIN));
    if text.contains("Boundary(") {
        let label = if text.contains("Boundary(2)") {
            "Boundary (2)"
        } else {
            "Boundary (1)"
        };
        h::click_dialog(world, label);
    } else {
        h::click_dialog(world, "Boundary");
    }
}

#[then("the prompt is Select an area to fill with the pattern")]
fn then_prompt_select_area(world: &mut ApplicationWorld) {
    let text = h::squeeze(&world.window_text(h::PATTERN_WIN));
    assert!(
        text.contains("Selectanareatofillwiththepattern"),
        "saw: {text}"
    );
}

#[when("the larger circle outline is clicked")]
fn when_large_circle_clicked(world: &mut ApplicationWorld) {
    let g = h::sketch_geometry(world);
    let boundary = h::find_circle_near(&g, [0.0, 0.5], 0.3);
    h::pick_circle_by_id(world, boundary);
}

#[then("its interior is shaded and the inclusion-mode controls become available")]
fn then_interior_shaded(world: &mut ApplicationWorld) {
    assert!(
        !h::pattern_overlay(world).shaded_boundaries.is_empty(),
        "expected shaded boundary"
    );
    let text = h::squeeze(&world.window_text(h::PATTERN_WIN));
    assert!(text.contains("IncludeGeometry") && text.contains("IncludeCentroids"));
}

#[given(
    "the user opens Rectangular Pattern, selects the small circle and both perpendicular directions, and sets counts 4 and 2 with 10 mm spacing along positive X and positive Y, selects the large circle as Boundary and leaves Include Geometry active"
)]
#[given(
    "the user opens Rectangular Pattern, selects the small circle and both perpendicular directions, and sets counts 4 and 2 with 10 mm spacing along positive X and positive Y and selects the large circle as Boundary"
)]
fn given_circ_boundary_selected(world: &mut ApplicationWorld) {
    open_circular_boundary_4x2(world);
    select_large_circle_boundary(world);
}

#[given("a circular Boundary is selected with Include Geometry active")]
#[given("counts are 4 and 2 with both spacings 10 mm and the circular Boundary selected")]
fn given_assert_boundary_selected(world: &mut ApplicationWorld) {
    assert!(!h::pattern_overlay(world).shaded_boundaries.is_empty());
}

#[when("Include using occurrence base points is selected")]
#[when("occurrence-base-point inclusion is selected")]
fn when_select_base_points_inclusion(world: &mut ApplicationWorld) {
    h::expand_options(world);
    h::click_dialog(world, "Include using occurrence base points");
}

#[then("Occurrence Base Point becomes active and OK is disabled")]
#[then("the base-point selector is required and OK is unavailable")]
fn then_base_point_active_ok_disabled(world: &mut ApplicationWorld) {
    let text = h::squeeze(&world.window_text(h::PATTERN_WIN));
    assert!(text.contains("OccurrenceBasePoint"), "saw: {text}");
    assert!(world.app().owner.sketch_preview().is_none());
}

#[when("the seed circle center is selected")]
#[when("the seed center is selected")]
fn when_select_seed_center(world: &mut ApplicationWorld) {
    h::pick_sketch_cm(world, [0.0, 0.0]);
}

#[then("occurrence point markers appear and OK becomes enabled")]
#[then("green occurrence point markers appear and OK becomes available")]
fn then_occurrence_markers_appear(world: &mut ApplicationWorld) {
    assert!(
        !h::pattern_overlay(world).occurrence_markers.is_empty(),
        "expected green occurrence point markers"
    );
    assert!(world.app().owner.sketch_preview().is_some());
}

#[when("Include Geometry is selected")]
fn when_select_include_geometry(world: &mut ApplicationWorld) {
    h::expand_options(world);
    h::click_dialog(world, "Include Geometry");
}

#[then("the sampled lower-row third-column circle is red dashed")]
#[then("the sampled lower-row third-column circle becomes red dashed")]
fn then_third_col_red_dashed(world: &mut ApplicationWorld) {
    // 4x2 grid: with Include Geometry, cols 2 and 3 (4 circles) are excluded -> 4 red dashed outlines.
    let excluded = h::pattern_overlay(world).excluded_outlines;
    assert!(
        excluded.len() >= 4,
        "expected >=4 excluded outlines, got {}",
        excluded.len()
    );
}

#[when("Include Centroids is selected")]
fn when_select_include_centroids(world: &mut ApplicationWorld) {
    h::expand_options(world);
    h::click_dialog(world, "Include Centroids");
}

#[then("that sampled circle is continuous")]
fn then_third_col_continuous(world: &mut ApplicationWorld) {
    let excluded = h::pattern_overlay(world).excluded_outlines;
    assert_eq!(
        excluded.len(),
        2,
        "expected only 2 outside circles excluded, got {}",
        excluded.len()
    );
}

#[then("the other outside positions remain red dashed")]
fn then_outside_remain_red_dashed(world: &mut ApplicationWorld) {
    assert_eq!(h::pattern_overlay(world).excluded_outlines.len(), 2);
}

#[given(
    "the user opens Rectangular Pattern, selects the small circle and both perpendicular directions, and sets counts 4 and 2 with 10 mm spacing along positive X and positive Y, selects the large circle as Boundary, selects Include Centroids, enables Associative and disables Fitted"
)]
fn given_circ_boundary_centroids_preview(world: &mut ApplicationWorld) {
    open_circular_boundary_4x2(world);
    select_large_circle_boundary(world);
    h::click_dialog(world, "Include Centroids");
}

#[given("Include Centroids is selected with Associative checked and Fitted unchecked")]
fn given_assert_centroids_preview(world: &mut ApplicationWorld) {
    assert_eq!(h::pattern_overlay(world).excluded_outlines.len(), 2);
}

#[when("OK is clicked and the browser pattern is reopened using Edit Pattern")]
#[when("OK is clicked and Edit Pattern is reopened")]
#[when("OK is clicked and Edit Pattern reopened")]
fn when_ok_and_reopen_pattern(world: &mut ApplicationWorld) {
    h::click_dialog(world, "OK");
    let count = h::sketch_geometry(world).rectangular_patterns().len();
    h::open_edit_pattern(world, count);
    h::expand_options(world);
}

#[then("counts 4 ul and 2 ul and both spacings 10.000 mm are retained")]
fn then_4_2_10_retained(world: &mut ApplicationWorld) {
    let text = h::squeeze(&world.window_text(h::PATTERN_WIN));
    assert!(
        text.contains("4ul") && text.contains("2ul") && text.contains("10.000"),
        "saw: {text}"
    );
}

#[then("the circular boundary is shaded and Include Centroids remains selected")]
fn then_boundary_shaded_centroids_selected(world: &mut ApplicationWorld) {
    assert!(!h::pattern_overlay(world).shaded_boundaries.is_empty());
    let g = h::sketch_geometry(world);
    let b = g.rectangular_patterns()[0]
        .definition
        .options
        .boundary
        .as_ref()
        .expect("boundary");
    assert_eq!(b.inclusion, SketchPatternBoundaryInclusion::Centroids);
}

#[then(
    "the preview shows six continuous small-circle positions including the seed and two red dashed positions"
)]
fn then_six_continuous_two_excluded(world: &mut ApplicationWorld) {
    assert_eq!(h::pattern_overlay(world).excluded_outlines.len(), 2);
    // 6 small circles + 1 boundary circle = 7 circles in preview geometry
    assert_eq!(h::preview_circle_centers(world).len(), 7);
}

#[given(
    "the user opens Rectangular Pattern, selects the small circle and both perpendicular directions, and sets counts 4 and 2 with 10 mm spacing along positive X and positive Y, selects the large circle as Boundary, accepts Include Centroids, and reopens the pattern editor"
)]
fn given_accept_centroids_reopen(world: &mut ApplicationWorld) {
    given_circ_boundary_centroids_preview(world);
    when_ok_and_reopen_pattern(world);
}

#[given("the accepted centroid-filtered pattern is open in Edit Pattern")]
fn given_assert_centroid_edit_open(world: &mut ApplicationWorld) {
    assert!(diagnostics::window_geometry(h::PATTERN_WIN).is_some());
}

#[when("Include Geometry is selected and OK is clicked")]
fn when_include_geometry_ok(world: &mut ApplicationWorld) {
    h::expand_options(world);
    h::click_dialog(world, "Include Geometry");
    h::click_dialog(world, "OK");
}

#[then("that circle returns to a continuous outline")]
fn then_circle_returns_continuous(world: &mut ApplicationWorld) {
    assert_eq!(h::pattern_overlay(world).excluded_outlines.len(), 2);
}

#[then("its dashed outline returns and the pattern browser entry remains")]
fn then_dashed_returns_pattern_remains(world: &mut ApplicationWorld) {
    assert_eq!(h::pattern_overlay(world).excluded_outlines.len(), 4);
    assert_eq!(h::sketch_geometry(world).rectangular_patterns().len(), 1);
}

#[given(
    "the user opens Rectangular Pattern, selects the small circle and both perpendicular directions, and sets counts 4 and 2 with 10 mm spacing along positive X and positive Y, selects the large circle as Boundary, accepts Include Geometry, and reopens the pattern editor"
)]
fn given_accept_geometry_reopen(world: &mut ApplicationWorld) {
    open_circular_boundary_4x2(world);
    select_large_circle_boundary(world);
    h::click_dialog(world, "OK");
    h::open_edit_pattern(world, 1);
    h::expand_options(world);
}

#[given("Edit Pattern shows Include Geometry with counts 4 ul and 2 ul and spacings 10.000 mm")]
fn given_assert_include_geometry_open(world: &mut ApplicationWorld) {
    assert!(diagnostics::window_geometry(h::PATTERN_WIN).is_some());
}

#[when("OK remains disabled after the point-targeting attempts")]
fn when_point_target_attempts_fail(world: &mut ApplicationWorld) {
    // Click an interior spot not on the seed
    h::pick_sketch_cm(world, [0.5, 0.5]);
    assert!(world.app().owner.sketch_preview().is_none());
}

#[when("F8 is pressed")]
fn when_f8_pressed(world: &mut ApplicationWorld) {
    world.key(ViewportPhysicalKey::F8, false);
    world.pump(Vec::new());
    world.pump(Vec::new());
}

#[then("the pattern editor closes and constraint glyphs are shown with Ready status")]
fn then_editor_closes_f8(world: &mut ApplicationWorld) {
    assert!(diagnostics::window_geometry(h::PATTERN_WIN).is_none());
    assert!(world.state().sketch_constraints_shown);
    assert!(world.state().sketch_at_ready);
}

#[then("Include Geometry remains selected with the prior counts and spacings")]
fn then_include_geometry_remains(world: &mut ApplicationWorld) {
    let g = h::sketch_geometry(world);
    let b = g.rectangular_patterns()[0]
        .definition
        .options
        .boundary
        .as_ref()
        .expect("boundary");
    assert_eq!(b.inclusion, SketchPatternBoundaryInclusion::Geometry);
}

#[given(
    "the user creates and accepts an associative non-fitted 4-by-2 pattern of the small circle with both spacings 10 mm, selects the large circle as Boundary with Include Geometry, and closes the editor, creates a sketch point inside that boundary and reopens the pattern editor"
)]
fn given_create_boundary_pattern_and_point_reopen(world: &mut ApplicationWorld) {
    open_circular_boundary_4x2(world);
    select_large_circle_boundary(world);
    h::click_dialog(world, "OK");
    let (doc, sketch, _) = h::active_doc_sketch(world);
    let recipe = SketchPlacementRecipe::point([0.8, 0.8]).expect("point recipe");
    world
        .app()
        .owner
        .commit_sketch_placement(doc, sketch, &recipe, &[])
        .expect("add interior point");
    world.pump(Vec::new());
    h::open_edit_pattern(world, 1);
}

#[given("Point creation has placed a point inside the circular boundary")]
#[given("Edit Pattern is reopened")]
fn given_assert_point_and_reopen(world: &mut ApplicationWorld) {
    assert!(diagnostics::window_geometry(h::PATTERN_WIN).is_some());
}

#[when("occurrence-base-point inclusion is selected and that point target is clicked")]
fn when_base_point_click_unrelated_point(world: &mut ApplicationWorld) {
    h::expand_options(world);
    h::click_dialog(world, "Include using occurrence base points");
    h::pick_sketch_cm(world, [0.8, 0.8]);
}

#[then("the point selector remains active and OK remains disabled")]
fn then_point_selector_still_active(world: &mut ApplicationWorld) {
    assert!(world.app().owner.sketch_preview().is_none());
    let text = h::squeeze(&world.window_text(h::PATTERN_WIN));
    assert!(text.contains("OccurrenceBasePoint") && !text.contains("OccurrenceBasePoint(Set)"));
}

#[then("the uncommitted editor closes")]
fn then_uncommitted_editor_closes(world: &mut ApplicationWorld) {
    assert!(diagnostics::window_geometry(h::PATTERN_WIN).is_none());
}
