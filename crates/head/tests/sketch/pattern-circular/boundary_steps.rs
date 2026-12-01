// SPDX-License-Identifier: GPL-2.0-only
//! Boundary selection, inclusion modes, base-point selection, save, and disk reopen scenarios (15, 16, 20, 22–25).
use super::ApplicationWorld;
use super::helpers::*;
use cucumber::{given, then, when};
use oblikovati_gui::{GuiSketchCircularPatternAction, GuiSketchCircularPatternStage};
use oblikovati_model::sketch::SketchPatternBoundaryMode;
use oblikovati_viewport::ViewportPhysicalKey;

// --- Scenarios 15 & 16 (annular-solid-seed.opd) ---

#[given(
    "the user creates an associative fitted pattern of the construction circle about the sketch origin with count 5 and span 180 degrees, accepts it and reopens Edit Pattern"
)]
fn create_annular_pattern_and_reopen(world: &mut ApplicationWorld) {
    open_circular_pattern(world);
    pick_circle(world, 0);
    pick_axis(world, [0.0, 0.0]);
    set_count(world, "5");
    set_angle(world, "180");
    click_ok(world);
    open_edit_pattern(world, 1);
    ensure_expanded(world);
}

#[given("the inclusion and occurrence base-point controls are disabled")]
fn verify_boundary_controls_disabled(world: &mut ApplicationWorld) {
    let s = status(world);
    assert!(!s.has_boundary);
}

#[when("the user activate Boundary and select the visible shaded annular model region")]
fn select_annular_boundary(world: &mut ApplicationWorld) {
    // Annular face has outer radius 1.0 cm, inner radius 0.5 cm -> (0.75, 0.0) is inside the annulus.
    pick_boundary(world, [0.75, 0.0]);
}

#[then("the three inclusion choices become available")]
fn three_inclusion_choices_available(world: &mut ApplicationWorld) {
    assert!(status(world).has_boundary);
}

#[when("the user select Include using occurrence base points")]
fn select_include_base_points(world: &mut ApplicationWorld) {
    set_boundary_mode(world, SketchPatternBoundaryMode::BasePoint);
}

#[then("the occurrence base-point selector becomes active and OK is disabled")]
fn base_point_active_ok_disabled(world: &mut ApplicationWorld) {
    let s = status(world);
    assert_eq!(s.boundary_mode, SketchPatternBoundaryMode::BasePoint);
    assert_eq!(s.stage, GuiSketchCircularPatternStage::BasePoint);
    assert!(!s.ok_enabled);
}

#[when("the user select Include Centroids")]
fn select_include_centroids(world: &mut ApplicationWorld) {
    set_boundary_mode(world, SketchPatternBoundaryMode::Centroids);
}

#[then("the base-point selector is disabled and OK becomes available")]
fn base_point_disabled_ok_available(world: &mut ApplicationWorld) {
    let s = status(world);
    assert_eq!(s.boundary_mode, SketchPatternBoundaryMode::Centroids);
    assert!(s.ok_enabled);
}

#[given("the user selects the annular top face as boundary and chooses Include Centroids")]
fn select_annular_and_centroids(world: &mut ApplicationWorld) {
    pick_boundary(world, [0.75, 0.0]);
    set_boundary_mode(world, SketchPatternBoundaryMode::Centroids);
}

#[when("the user click OK and then undo and redo the edit")]
fn ok_undo_redo_edit(world: &mut ApplicationWorld) {
    click_ok(world);
    world.undo();
    world.redo();
}

#[then("Include Centroids and the enabled boundary modes are retained")]
fn centroids_and_boundary_retained(world: &mut ApplicationWorld) {
    let s = status(world);
    assert!(s.has_boundary);
    assert_eq!(s.boundary_mode, SketchPatternBoundaryMode::Centroids);
}

#[then("count 5 and span 180 degrees remain displayed")]
fn count_5_span_180_displayed(world: &mut ApplicationWorld) {
    let s = status(world);
    assert!(s.count_text.starts_with('5'));
    assert!(s.angle_text.starts_with("180"));
}

#[when("the user cancel inspection and undo the boundary edit")]
fn cancel_and_undo_boundary_edit(world: &mut ApplicationWorld) {
    click_cancel(world);
    world.undo();
}

#[then("the boundary-dependent controls are disabled again")]
fn boundary_controls_disabled_again(world: &mut ApplicationWorld) {
    assert!(!status(world).has_boundary);
}

#[then("the five construction-circle previews are visible")]
fn five_construction_previews_visible(world: &mut ApplicationWorld) {
    assert_eq!(status(world).preview_occurrence_count, 5);
}

#[then("the dialog closes with the pattern browser entry retained")]
fn dialog_closes_browser_entry_retained(world: &mut ApplicationWorld) {
    assert!(world.state().sketch_circular_pattern.is_none());
    assert_eq!(browser_circular_patterns(world).len(), 1);
}

// --- Scenario 20 ---

#[given(
    "the user creates Circular Pattern1 from the separate line about the origin, then starts Circular Pattern2 from the crossing circle about the separate interior point, selects the rectangle as Boundary and chooses Include Geometry with count 6 and angle 360 degrees"
)]
fn setup_scenario_20(world: &mut ApplicationWorld) {
    create_pattern1_and_pattern2_base(world, SketchPatternBoundaryMode::Geometry);
    set_count(world, "6");
    set_angle(world, "360");
}

#[given("the rectangular region is selected as Boundary")]
fn verify_rectangular_boundary_selected(world: &mut ApplicationWorld) {
    assert!(status(world).has_boundary);
}

#[then("Include Geometry shows the left crossing occurrence red and dashed")]
fn include_geometry_left_crossing_red_dashed(world: &mut ApplicationWorld) {
    let s = status(world);
    assert_eq!(s.boundary_mode, SketchPatternBoundaryMode::Geometry);
    assert!(
        s.excluded_indices.contains(&3),
        "expected left crossing occurrence (index 3) excluded: {:?}",
        s.excluded_indices
    );
}

#[when("Include Centroids is selected")]
fn include_centroids_selected(world: &mut ApplicationWorld) {
    if super::super::pattern_rectangular::shared_dispatch::include_centroids(world) {
        return;
    }
    set_boundary_mode(world, SketchPatternBoundaryMode::Centroids);
}

#[then("the same circle becomes continuous with its center inside the region")]
fn same_circle_continuous(world: &mut ApplicationWorld) {
    let s = status(world);
    assert!(
        !s.excluded_indices.contains(&3),
        "expected left crossing occurrence included by centroid: {:?}",
        s.excluded_indices
    );
}

#[when("OK is clicked and the pattern reopened")]
fn ok_and_reopen_pattern2(world: &mut ApplicationWorld) {
    click_ok(world);
    open_edit_pattern(world, 2);
}

#[then("Circular Pattern2 retains Include Centroids and the continuous left occurrence")]
fn pattern2_retains_centroids(world: &mut ApplicationWorld) {
    let s = status(world);
    assert!(s.has_boundary);
    assert_eq!(s.boundary_mode, SketchPatternBoundaryMode::Centroids);
    assert!(!s.excluded_indices.contains(&3));
}

// --- Scenarios 22, 23, 24 ---

#[given(
    "the user creates Circular Pattern1 from the independent line about the origin and Circular Pattern2 from the crossing circle about the separate interior point, selecting the rectangle as Boundary, accepts both patterns and leaves the sketch active"
)]
fn setup_scenario_22(world: &mut ApplicationWorld) {
    create_pattern1_and_pattern2_base(world, SketchPatternBoundaryMode::Centroids);
    click_ok(world);
}

#[given("Circular Pattern1 and Circular Pattern2 are retained")]
fn verify_both_patterns_retained(world: &mut ApplicationWorld) {
    assert_eq!(browser_circular_patterns(world).len(), 2);
}

#[when("the sketch is finished and Ctrl+S is pressed")]
fn finish_sketch_and_ctrl_s(world: &mut ApplicationWorld) {
    finish_and_save(world);
}

#[then("the part workspace returns without a save warning")]
#[then("the part workspace returns without a warning")]
fn part_workspace_returns_no_warning(world: &mut ApplicationWorld) {
    assert!(world.app().owner.active_sketch_edit().is_none());
    assert!(world.state().document.is_some());
}

#[given(
    "the user creates Circular Pattern1 from the independent line about the origin and Circular Pattern2 from the crossing circle about the separate interior point, selecting the rectangle as Boundary, accepts Pattern2 with count 6, span 360 degrees and Include Centroids, finishes the sketch and saves the working native document"
)]
fn setup_scenario_23(world: &mut ApplicationWorld) {
    create_pattern1_and_pattern2_base(world, SketchPatternBoundaryMode::Centroids);
    set_count(world, "6");
    set_angle(world, "360");
    click_ok(world);
    finish_and_save(world);
}

#[given("the part has been saved")]
fn verify_part_saved(_world: &mut ApplicationWorld) {
    let exists = MEM.with(|m| m.borrow().saved_path.as_ref().is_some_and(|p| p.exists()));
    assert!(exists, "expected saved .opd file on disk");
}

#[when("its tab is closed and the part is reopened from disk")]
fn close_tab_and_reopen(world: &mut ApplicationWorld) {
    close_and_reopen_saved(world);
}

#[when("the saved sketch and circular pattern are edited")]
fn edit_saved_sketch_and_pattern2(world: &mut ApplicationWorld) {
    open_edit_pattern(world, 2);
}

#[then("count is 6 ul and angle is 360,00 deg")]
fn count_6_angle_360_retained(world: &mut ApplicationWorld) {
    let s = status(world);
    assert!(s.count_text.starts_with('6'));
    assert!(s.angle_text.starts_with("360"));
}

#[then("Include Centroids and the shaded rectangle remain")]
fn centroids_and_shaded_rectangle_remain(world: &mut ApplicationWorld) {
    let s = status(world);
    assert!(s.has_boundary);
    assert_eq!(s.boundary_mode, SketchPatternBoundaryMode::Centroids);
}

#[then("six green center markers appear")]
fn six_center_markers_appear(world: &mut ApplicationWorld) {
    assert_eq!(status(world).preview_occurrence_count, 6);
}

#[given(
    "the user creates Circular Pattern1 from the independent line about the origin and Circular Pattern2 from the crossing circle about the separate interior point, selecting the rectangle as Boundary, accepts Pattern2 with count 6, span 360 degrees and Include Centroids, saves and closes the working native document, reopens it, edits the sketch and opens Pattern2"
)]
fn setup_scenario_24(world: &mut ApplicationWorld) {
    setup_scenario_23(world);
    close_and_reopen_saved(world);
    MEM.with(|m| m.borrow_mut().geometry_before = Some(world.edited_geometry()));
    open_edit_pattern(world, 2);
}

#[given("disk-reopened Pattern2 uses Include Centroids")]
fn verify_reopened_centroids(world: &mut ApplicationWorld) {
    let s = status(world);
    assert!(s.has_boundary);
    assert_eq!(s.boundary_mode, SketchPatternBoundaryMode::Centroids);
}

#[when("Include Geometry is selected and accepted")]
fn select_include_geometry_and_accept(world: &mut ApplicationWorld) {
    set_boundary_mode(world, SketchPatternBoundaryMode::Geometry);
    let excluded = status(world).excluded_indices;
    assert!(excluded.contains(&0) && excluded.contains(&3));
    click_ok(world);
    MEM.with(|m| m.borrow_mut().geometry_after = Some(world.edited_geometry()));
}

#[then("both side-crossing occurrences appear red and dashed")]
fn both_side_crossing_red_dashed(world: &mut ApplicationWorld) {
    let geom = world.edited_geometry();
    let pat = &geom.circular_patterns()[1];
    assert_eq!(
        pat.definition.boundary.as_ref().map(|b| b.mode),
        Some(SketchPatternBoundaryMode::Geometry)
    );
    assert!(
        pat.members.iter().all(|m| m.index != 3),
        "excluded side-crossing occurrence should not be materialized"
    );
}

#[then("both side circles appear continuous")]
fn both_side_circles_continuous(world: &mut ApplicationWorld) {
    let before = MEM
        .with(|m| m.borrow().geometry_before.clone())
        .expect("before");
    assert_eq!(world.edited_geometry(), before);
}

#[then("their red dashed appearances return")]
fn red_dashed_appearances_return(world: &mut ApplicationWorld) {
    let after = MEM
        .with(|m| m.borrow().geometry_after.clone())
        .expect("after");
    assert_eq!(world.edited_geometry(), after);
}

// --- Scenario 25 ---

#[given(
    "the user creates an associative circular pattern of the independent horizontal line about the origin, accepts it, reopens its editor, and selects the separate lower circle as Boundary"
)]
fn setup_scenario_25(world: &mut ApplicationWorld) {
    open_circular_pattern(world);
    pick_independent_line(world);
    pick_axis(world, [0.0, 0.0]);
    click_ok(world);
    MEM.with(|m| m.borrow_mut().geometry_before = Some(world.edited_geometry()));
    open_edit_pattern(world, 1);
    // Lower circle is centered at (0.0, -4.0), radius 0.8 cm.
    pick_boundary(world, [0.0, -4.0]);
}

#[given("Circular Pattern1 uses the independent horizontal line")]
#[given("the separate lower circle is selected as Boundary")]
fn verify_pattern1_lower_circle(world: &mut ApplicationWorld) {
    let s = status(world);
    assert!(s.has_boundary);
}

#[when("occurrence-base-point inclusion is selected")]
fn select_occurrence_base_point(world: &mut ApplicationWorld) {
    if super::super::pattern_rectangular::shared_dispatch::select_base_points(world) {
        return;
    }
    set_boundary_mode(world, SketchPatternBoundaryMode::BasePoint);
}

#[then("a reference is required and OK is disabled")]
fn reference_required_ok_disabled(world: &mut ApplicationWorld) {
    let s = status(world);
    assert_eq!(s.boundary_mode, SketchPatternBoundaryMode::BasePoint);
    assert!(!s.has_base_point);
    assert!(!s.ok_enabled);
}

#[when("the original line left endpoint is selected")]
fn select_line_left_endpoint(world: &mut ApplicationWorld) {
    pick_base_point(world, [-3.0, -3.0]);
}

#[when("OK is clicked and the editor reopened")]
fn ok_and_reopen_editor(world: &mut ApplicationWorld) {
    click_ok(world);
    MEM.with(|m| m.borrow_mut().geometry_after = Some(world.edited_geometry()));
    let count = browser_circular_patterns(world).len();
    open_edit_pattern(world, count);
}

#[then("the selected base-point inclusion mode and boundary are retained")]
fn base_point_mode_and_boundary_retained(world: &mut ApplicationWorld) {
    let s = status(world);
    assert!(s.has_boundary);
    assert_eq!(s.boundary_mode, SketchPatternBoundaryMode::BasePoint);
    assert!(s.has_base_point);
}

#[when("the editor is cancelled unchanged and Undo then Redo are pressed")]
fn cancel_unchanged_undo_redo(world: &mut ApplicationWorld) {
    click_cancel(world);
    world.undo();
    let before = MEM
        .with(|m| m.borrow().geometry_before.clone())
        .expect("before");
    assert_eq!(world.edited_geometry(), before);
    world.redo();
}

#[then("the unbounded and bounded line appearances are restored in turn")]
fn unbounded_and_bounded_restored(world: &mut ApplicationWorld) {
    let after = MEM
        .with(|m| m.borrow().geometry_after.clone())
        .expect("after");
    assert_eq!(world.edited_geometry(), after);
}

// Keep unused imports clean
#[allow(dead_code)]
fn _unused(_: GuiSketchCircularPatternAction, _: ViewportPhysicalKey) {}
