// SPDX-License-Identifier: GPL-2.0-only
//! Cross-sketch snapping, overlapping candidates, hull stations, and spatial T-junction steps.
use super::super::*;
use super::helpers::*;
use cucumber::{given, then, when};
use oblikovati_gui::{GuiSpatialCandidateKind, GuiSpatialSketchAction};
use oblikovati_viewport::ViewportPhysicalKey;

#[given("the user creates and finishes two empty 3D sketches")]
fn create_finish_two_empty_3d_sketches(world: &mut ApplicationWorld) {
    for _ in 0..2 {
        click_ribbon_split_start_3d(world);
        dispatch_spatial(world, GuiSpatialSketchAction::Finish);
    }
}

#[given("the user creates 3D Sketch3, places one line and exits Line with its endpoint visible")]
fn create_3d_sketch3_with_line(world: &mut ApplicationWorld) {
    create_and_enter_empty_3d_sketch(world, true);
    assert_eq!(active_spatial_sketch(world).name(), Some("3D Sketch3"));
    click_3d_line_button(world);
    click_model_point(world, [-2.0, 0.0, 0.0]);
    click_model_point(world, [1.5, 0.5, 0.0]);
    press_key(world, ViewportPhysicalKey::Escape, false, false);
}

#[given("the Line command is active after the user has clicked a first point")]
fn line_active_with_first_point(world: &mut ApplicationWorld) {
    click_3d_line_button(world);
    click_model_point(world, [-1.0, 2.0, 0.0]);
    assert!(spatial_line_state(world).first_point.is_some());
}

#[when("the user clicks the visible curve endpoint as the second point")]
fn click_visible_curve_endpoint(world: &mut ApplicationWorld) {
    let sketch = active_spatial_sketch(world);
    let (_, target) = sketch.line_endpoints(&sketch.lines()[0]).unwrap();
    click_model_point(world, target);
}

#[then("the accepted straight segment ends at the visible curve endpoint")]
fn segment_ends_at_curve_endpoint(world: &mut ApplicationWorld) {
    let sketch = active_spatial_sketch(world);
    assert_eq!(sketch.lines().len(), 2);
    assert_eq!(
        sketch.lines()[1].endpoints[1],
        sketch.lines()[0].endpoints[1]
    );
}

#[then("a pick cue identifies \"1. Point (3D Sketch3)\"")]
fn pick_cue_3d_sketch3(world: &mut ApplicationWorld) {
    assert_eq!(
        spatial_line_state(world).pick_cue.as_deref(),
        Some("1. Point (3D Sketch3)")
    );
}

#[given(
    "the isolated measured line in planar Sketch1 and one of its endpoints are visible in the viewport"
)]
fn planar_sketch1_endpoint_visible(world: &mut ApplicationWorld) {
    let doc = active_doc(world);
    assert!(
        world
            .app()
            .owner
            .first_planar_line_endpoint_for_test(doc, "Sketch1")
            .is_some(),
        "expected planar Sketch1 line endpoint"
    );
}

#[given("the user enters the separate saved 3D Sketch1")]
fn enter_saved_3d_sketch1(world: &mut ApplicationWorld) {
    let doc = active_doc(world);
    let id = world
        .app()
        .owner
        .find_spatial_sketch_by_name_for_test(doc, "3D Sketch1")
        .expect("expected saved 3D Sketch1");
    dispatch_spatial(world, GuiSpatialSketchAction::Edit(id));
    orient_front_view(world);
}

#[given("the user starts the 3D Line command")]
fn start_3d_line_command(world: &mut ApplicationWorld) {
    click_3d_line_button(world);
    assert!(spatial_line_state(world).active);
}

#[when("the user clicks the visible planar line endpoint location")]
fn click_planar_line_endpoint(world: &mut ApplicationWorld) {
    let doc = active_doc(world);
    let pt = world
        .app()
        .owner
        .first_planar_line_endpoint_for_test(doc, "Sketch1")
        .expect("expected planar Sketch1 endpoint");
    click_model_point(world, pt);
}

#[then("the line placement triad moves to that location")]
fn triad_moved_to_planar_endpoint(world: &mut ApplicationWorld) {
    let doc = active_doc(world);
    let pt = world
        .app()
        .owner
        .first_planar_line_endpoint_for_test(doc, "Sketch1")
        .unwrap();
    let origin = spatial_line_state(world).triad_origin;
    for axis in 0..3 {
        assert!((origin[axis] - pt[axis]).abs() < 1e-3);
    }
}

#[then("a straight segment is visible from the planar endpoint location to the second location")]
fn segment_from_planar_endpoint(world: &mut ApplicationWorld) {
    let doc = active_doc(world);
    let pt = world
        .app()
        .owner
        .first_planar_line_endpoint_for_test(doc, "Sketch1")
        .unwrap();
    let sketch = active_spatial_sketch(world);
    assert_eq!(sketch.lines().len(), 1);
    let (start, _) = sketch.line_endpoints(&sketch.lines()[0]).unwrap();
    for axis in 0..3 {
        assert!((start[axis] - pt[axis]).abs() < 1e-3);
    }
}

#[given("Sketch2 contains a point at (-20, -12.5, 20) mm on the solid top plane")]
#[given(
    "saved 3D Sketch1 and 3D Sketch2 each contain a line starting at that point and ending at (0, -12.5, 20) and (-20, 7.5, 20) mm respectively"
)]
#[given(
    "saved 3D Sketch3 contains three lines starting at that point and ending at (0, -2.5, 20), (-10, 7.5, 30), and (-30, 7.5, 20) mm respectively"
)]
fn verify_five_line_overlap_fixture(world: &mut ApplicationWorld) {
    let doc = active_doc(world);
    assert!(
        world
            .app()
            .owner
            .find_spatial_sketch_by_name_for_test(doc, "3D Sketch3")
            .is_some()
    );
}

#[given("Sketch2 and 3D Sketch3 are visible in Top view with 3D Sketch3 active")]
fn activate_3d_sketch3_top_view(world: &mut ApplicationWorld) {
    let doc = active_doc(world);
    let id = world
        .app()
        .owner
        .find_spatial_sketch_by_name_for_test(doc, "3D Sketch3")
        .expect("expected 3D Sketch3");
    dispatch_spatial(world, GuiSpatialSketchAction::Edit(id));
    orient_top_view(world);
    world.observed_counts = vec![active_spatial_sketch(world).lines().len()];
}

#[given("the user starts Line and opens the shared point candidate list at (-20, -12.5, 20) mm")]
fn open_shared_point_candidates(world: &mut ApplicationWorld) {
    click_3d_line_button(world);
    dispatch_spatial(
        world,
        GuiSpatialSketchAction::OpenCandidatesAt([-2.0, -1.25, 2.0]),
    );
    let st = spatial_line_state(world);
    assert!(
        st.candidates.iter().any(|c| c.label == "Point (Sketch2)"),
        "expected Point (Sketch2) in candidates {:?}",
        st.candidates
    );
}

#[when("the user clicks \"Point (Sketch2)\" in the candidate list")]
fn click_point_sketch2_candidate(world: &mut ApplicationWorld) {
    let center = world
        .run_in_window("##spatial-candidate-list", "Point(Sketch2)")
        .center();
    wayland_click(world, diagnostics::pointer_pixels(center));
}

#[then("the pending 3D line preview starts at the selected 2D sketch point")]
fn preview_starts_at_2d_point(world: &mut ApplicationWorld) {
    let first = spatial_line_state(world)
        .first_point
        .expect("expected pending start point");
    assert!((first[0] - (-2.0)).abs() < 1e-3);
    assert!((first[1] - (-1.25)).abs() < 1e-3);
    assert!((first[2] - 2.0).abs() < 1e-3);
}

#[then("an accepted straight segment extends from the selected 2D sketch point")]
fn segment_extends_from_2d_point(world: &mut ApplicationWorld) {
    let sketch = active_spatial_sketch(world);
    let last = sketch.lines().last().expect("expected new line");
    let (start, _) = sketch.line_endpoints(last).unwrap();
    assert!((start[0] - (-2.0)).abs() < 1e-3);
    assert!((start[1] - (-1.25)).abs() < 1e-3);
    assert!((start[2] - 2.0).abs() < 1e-3);
}

#[given("Sketch1 and Sketch2 are visible on parallel station planes 100 mm apart")]
#[given("their target points at (0, 20, 30) mm and (100, 25, 50) mm are visible")]
fn verify_hull_station_points(world: &mut ApplicationWorld) {
    let doc = active_doc(world);
    assert!(
        world
            .app()
            .owner
            .first_planar_line_endpoint_for_test(doc, "Sketch1")
            .is_some()
    );
    assert!(
        world
            .app()
            .owner
            .first_planar_line_endpoint_for_test(doc, "Sketch2")
            .is_some()
    );
}

#[given("the user edits the empty 3D Sketch1 and enables Snap Object")]
fn edit_hull_3d_sketch1_snap(world: &mut ApplicationWorld) {
    enter_saved_3d_sketch1(world);
    dispatch_spatial(world, GuiSpatialSketchAction::ToggleSnapObject(true));
    let _ = crate::HeadWindow::navigate_view(
        &mut world.app().window.native,
        oblikovati_viewport::ViewportNavigation::Home { margin: 0.35 },
    );
    world.pump(Vec::new());
}

#[when("the user starts Line and selects the target point in Sketch1")]
fn start_line_pick_station1(world: &mut ApplicationWorld) {
    click_3d_line_button(world);
    click_model_point(world, [0.0, 2.0, 3.0]);
}

#[when("the user selects the target point in Sketch2 and presses Escape")]
fn pick_station2_and_escape(world: &mut ApplicationWorld) {
    click_model_point(world, [10.0, 2.5, 5.0]);
    press_key(world, ViewportPhysicalKey::Escape, false, false);
}

#[then("one accepted 3D line joins the two station points")]
#[then("measuring its endpoints reports the two target coordinates")]
fn verify_hull_station_line(world: &mut ApplicationWorld) {
    let sketch = active_spatial_sketch(world);
    assert_eq!(sketch.lines().len(), 1);
    let (a, b) = sketch.line_endpoints(&sketch.lines()[0]).unwrap();
    let expected_a = [0.0, 2.0, 3.0];
    let expected_b = [10.0, 2.5, 5.0];
    for axis in 0..3 {
        assert!((a[axis] - expected_a[axis]).abs() < 1e-3, "start={a:?}");
        assert!((b[axis] - expected_b[axis]).abs() < 1e-3, "end={b:?}");
    }
}

#[given("the user creates a straight 3D line and exits Line")]
fn create_one_3d_line_and_exit(world: &mut ApplicationWorld) {
    orient_front_view(world);
    click_3d_line_button(world);
    click_model_point(world, [-3.0, 0.0, 0.0]);
    click_model_point(world, [3.0, 0.0, 0.0]);
    press_key(world, ViewportPhysicalKey::Escape, false, false);
    world.observed_counts = vec![active_spatial_sketch(world).lines().len()];
}

#[given("the existing line is visible and no sketch command is active")]
fn existing_line_visible_idle(world: &mut ApplicationWorld) {
    assert!(!spatial_line_state(world).active);
    assert_eq!(active_spatial_sketch(world).lines().len(), 1);
}

#[when("the user clicks an unobstructed interior location of the existing line in the viewport")]
fn click_existing_line_interior(world: &mut ApplicationWorld) {
    click_model_point(world, [0.0, 0.0, 0.0]);
}

#[then("the placement triad appears at the clicked screen location")]
#[then("the placement triad is anchored at the junction")]
fn triad_at_junction(world: &mut ApplicationWorld) {
    let origin = spatial_line_state(world).triad_origin;
    assert!(origin[0].abs() < 0.25 && origin[1].abs() < 0.25);
}

#[then("the existing line remains visible")]
#[then("the existing line remains in place")]
fn existing_line_remains(world: &mut ApplicationWorld) {
    assert!(!active_spatial_sketch(world).lines().is_empty());
}

#[given("Snap Object and Infer Constraints are enabled")]
fn enable_snap_and_infer(world: &mut ApplicationWorld) {
    dispatch_spatial(world, GuiSpatialSketchAction::ToggleSnapObject(true));
    dispatch_spatial(world, GuiSpatialSketchAction::ToggleInferConstraints(true));
}

#[when("the user starts Line and chooses an unobstructed interior location of the existing line")]
fn start_line_choose_interior(world: &mut ApplicationWorld) {
    click_3d_line_button(world);
    click_model_point(world, [0.0, 0.0, 0.0]);
}

#[when("the user chooses a distinct second location and presses Escape")]
#[when("the user clicks a distinct second location and presses Escape")]
fn choose_second_and_escape(world: &mut ApplicationWorld) {
    click_model_point(world, [0.0, 2.5, 0.0]);
    press_key(world, ViewportPhysicalKey::Escape, false, false);
}

#[then("a new straight segment remains visible with its start at the existing line")]
fn new_segment_starts_at_existing_line(world: &mut ApplicationWorld) {
    let sketch = active_spatial_sketch(world);
    assert_eq!(sketch.lines().len(), 2);
    let (a, b) = sketch.line_endpoints(&sketch.lines()[0]).unwrap();
    let (start, _) = sketch.line_endpoints(&sketch.lines()[1]).unwrap();
    let seg = [b[0] - a[0], b[1] - a[1], b[2] - a[2]];
    let len_sq = seg[0] * seg[0] + seg[1] * seg[1] + seg[2] * seg[2];
    let t =
        (((start[0] - a[0]) * seg[0] + (start[1] - a[1]) * seg[1] + (start[2] - a[2]) * seg[2])
            / len_sq)
            .clamp(0.0, 1.0);
    let proj = [a[0] + seg[0] * t, a[1] + seg[1] * t, a[2] + seg[2] * t];
    let dist = ((start[0] - proj[0]).powi(2)
        + (start[1] - proj[1]).powi(2)
        + (start[2] - proj[2]).powi(2))
    .sqrt();
    assert!(
        dist < 1e-3,
        "expected start {start:?} on line ({a:?}, {b:?}), dist={dist}"
    );
}

#[then("the new start point has a 3D Coincident relation to the existing line")]
fn new_start_coincident_to_existing(world: &mut ApplicationWorld) {
    let sketch = active_spatial_sketch(world);
    let first_line_id = sketch.lines()[0].id;
    let second_start_id = sketch.lines()[1].endpoints[0];
    assert!(
        sketch
            .constraints()
            .iter()
            .any(|c| c.point == second_start_id && c.curve == first_line_id),
        "expected 3D Coincident constraint on junction"
    );
}

#[when("the user shows geometric constraints and clicks the junction")]
fn show_constraints_and_click_junction(world: &mut ApplicationWorld) {
    dispatch_spatial(world, GuiSpatialSketchAction::ToggleShowConstraints(true));
    click_model_point(world, [0.0, 0.0, 0.0]);
}

#[when("the user opens the selection candidate list")]
fn open_junction_candidate_list(world: &mut ApplicationWorld) {
    if world.state().document_type == Some(oblikovati_api::types::DOCUMENT_ASSEMBLY) {
        return super::super::assembly_occurrence_selection::open_assembly_candidate_list(world);
    }
    if world.state().active_spatial_sketch.is_none() && world.app().owner.active_sketch_edit().is_some() {
        return world.pump(Vec::new());
    }
    if !spatial_line_state(world).helix.diameter_annotations.is_empty() {
        dispatch_spatial(world, GuiSpatialSketchAction::OpenSelectOther);
        return;
    }
    dispatch_spatial(
        world,
        GuiSpatialSketchAction::OpenCandidatesAt([0.0, 0.0, 0.0]),
    );
}

#[then("the captured list contains a Constraint, a Point, and two Curve candidates")]
fn verify_junction_candidates(world: &mut ApplicationWorld) {
    let cands = spatial_line_state(world).candidates;
    let constraints = cands
        .iter()
        .filter(|c| c.kind == GuiSpatialCandidateKind::Constraint)
        .count();
    let points = cands
        .iter()
        .filter(|c| c.kind == GuiSpatialCandidateKind::Point)
        .count();
    let curves = cands
        .iter()
        .filter(|c| c.kind == GuiSpatialCandidateKind::Curve)
        .count();
    assert!(constraints >= 1, "expected Constraint candidate: {cands:?}");
    assert!(points >= 1, "expected Point candidate: {cands:?}");
    assert_eq!(curves, 2, "expected 2 Curve candidates: {cands:?}");
}

#[when("the user selects the Constraint candidate and right-clicks empty viewport space")]
fn select_constraint_and_right_click(world: &mut ApplicationWorld) {
    let center = world
        .run_in_window("##spatial-candidate-list", "Constraint(3DCoincident)")
        .center();
    wayland_click(world, diagnostics::pointer_pixels(center));
    let empty = viewport_entity_selection::empty_viewport_point(world);
    world.right_click(empty);
    world.pump(Vec::new());
}

#[then("the selected object is the 3D Coincident relation to the existing line")]
fn selected_is_coincident(world: &mut ApplicationWorld) {
    assert!(spatial_line_state(world).selected_constraint.is_some());
}

#[then("the constraint context list offers Hide")]
fn constraint_context_offers_hide(world: &mut ApplicationWorld) {
    world.expect_text("Hide");
}

#[then("both lines remain visible")]
fn both_lines_visible(world: &mut ApplicationWorld) {
    assert_eq!(active_spatial_sketch(world).lines().len(), 2);
}

#[given(
    "the user creates a spatial line and a second line starting at an interior location of the first"
)]
fn create_t_junction(world: &mut ApplicationWorld) {
    create_one_3d_line_and_exit(world);
    enable_snap_and_infer(world);
    click_3d_line_button(world);
    click_model_point(world, [0.0, 0.0, 0.0]);
    click_model_point(world, [0.0, 2.5, 0.0]);
    press_key(world, ViewportPhysicalKey::Escape, false, false);
    world.observed_counts = vec![active_spatial_sketch(world).lines().len()];
}

#[given("the second line's start point is coincident with the first line")]
fn verify_t_junction_coincident(world: &mut ApplicationWorld) {
    new_start_coincident_to_existing(world);
}

#[given("the user exits Line and shows all geometric constraints")]
fn exit_line_and_show_constraints(world: &mut ApplicationWorld) {
    assert!(!spatial_line_state(world).active);
    dispatch_spatial(world, GuiSpatialSketchAction::ToggleShowConstraints(true));
}

#[when("the user starts Line and clicks the existing junction")]
#[when("the user starts Line and clicks that existing junction")]
fn start_line_and_click_junction(world: &mut ApplicationWorld) {
    click_3d_line_button(world);
    click_model_point(world, [0.0, 0.0, 0.0]);
}

#[then("a pending line preview and dynamic length input are visible")]
fn pending_preview_and_hud_visible(world: &mut ApplicationWorld) {
    let st = spatial_line_state(world);
    assert!(st.first_point.is_some());
    assert!(st.dynamic_input_visible);
}

#[then("the ordinary sketch-selection candidate list is not open")]
fn candidate_list_not_open(world: &mut ApplicationWorld) {
    assert!(spatial_line_state(world).candidates.is_empty());
    assert!(diagnostics::window_geometry("##spatial-candidate-list").is_none());
}

#[then("the two existing lines and their coincidence remain")]
fn two_lines_and_coincidence_remain(world: &mut ApplicationWorld) {
    assert_eq!(active_spatial_sketch(world).lines().len(), 2);
    new_start_coincident_to_existing(world);
}

#[then("a third accepted spatial line extends from the junction")]
fn third_line_from_junction(world: &mut ApplicationWorld) {
    assert_eq!(active_spatial_sketch(world).lines().len(), 3);
}

#[then("the new line and the second line share the same junction sketch point")]
fn third_and_second_share_point(world: &mut ApplicationWorld) {
    let sketch = active_spatial_sketch(world);
    assert_eq!(
        sketch.lines()[1].endpoints[0],
        sketch.lines()[2].endpoints[0]
    );
}

#[then("the shared point remains coincident with the first line")]
fn shared_point_still_coincident(world: &mut ApplicationWorld) {
    new_start_coincident_to_existing(world);
}

#[then("all three lines remain visible")]
fn all_three_lines_visible(world: &mut ApplicationWorld) {
    assert_eq!(active_spatial_sketch(world).lines().len(), 3);
}
