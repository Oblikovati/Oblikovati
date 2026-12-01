// SPDX-License-Identifier: GPL-2.0-only
//! Point-to-line coincidence, beyond-segment picking, F8/F9, and context menu BDD steps.
use super::super::*;
use super::helpers::*;
use cucumber::{given, then, when};
use oblikovati_gui::{GuiSpatialCandidateKind, GuiSpatialSketchAction};
use oblikovati_model::spatial_sketch::{SpatialAxis, project_point_onto_supporting_line};
use oblikovati_viewport::ViewportPhysicalKey;

#[given("the sketch contains a spatial line constrained parallel to the X axis")]
fn sketch_contains_x_parallel_line(world: &mut ApplicationWorld) {
    frame_front_view(world, [-1.0, 0.5, 1.0], 10.0);
    dispatch_spatial(world, GuiSpatialSketchAction::StartLine);
    click_model_point(world, [-0.6, 0.4, 1.0]);
    click_model_point(world, [0.4, 0.4, 1.0]);
    press_key(world, ViewportPhysicalKey::Escape);
    let (sketch, line) = first_line(world);
    if sketch.axis_constraints().is_empty() {
        let doc = active_doc(world);
        world
            .app()
            .owner
            .add_spatial_axis_constraint_for_test(doc, line.id, SpatialAxis::X);
        world.pump(Vec::new());
    }
    assert!(
        !active_spatial_sketch(world).axis_constraints().is_empty(),
        "expected Parallel to X Axis constraint"
    );
}

#[given("a separate free spatial point is away from that line")]
fn separate_free_point_away_from_line(world: &mut ApplicationWorld) {
    let doc = active_doc(world);
    world
        .app()
        .owner
        .add_spatial_free_point_for_test(doc, [-2.5, 1.6, 1.0], false);
    world.pump(Vec::new());
    assert_eq!(free_points(&active_spatial_sketch(world)).len(), 1);
}

#[when("the user starts Coincident and clicks the free point")]
fn start_coincident_and_click_free_point(world: &mut ApplicationWorld) {
    click_ribbon_coincident(world);
    let pts = free_points(&active_spatial_sketch(world));
    assert_eq!(pts.len(), 1);
    click_model_point(world, pts[0].position);
}

#[when("the user clicks an unobstructed interior portion of the line")]
fn click_interior_of_line(world: &mut ApplicationWorld) {
    let (sketch, line) = first_line(world);
    let (a, b) = sketch.line_endpoints(&line).expect("endpoints");
    let mid = [
        (a[0] + b[0]) * 0.5,
        (a[1] + b[1]) * 0.5,
        (a[2] + b[2]) * 0.5,
    ];
    click_model_point(world, mid);
}

#[then("a 3D Coincident relation connects the point to the line")]
#[then("the point-to-line Coincident relation remains")]
fn coincident_relation_connects_point_to_line(world: &mut ApplicationWorld) {
    let (sketch, line) = first_line(world);
    let pt = *free_points(&sketch).first().expect("expected free point");
    assert!(
        sketch
            .constraints()
            .iter()
            .any(|c| c.point == pt.id && c.curve == line.id),
        "expected 3D Coincident relation connecting {:?} to {:?}",
        pt.id,
        line.id
    );
}

#[then("the point lies on the line's supporting line")]
fn point_lies_on_supporting_line(world: &mut ApplicationWorld) {
    let (sketch, line) = first_line(world);
    let (a, b) = sketch.line_endpoints(&line).expect("endpoints");
    let pt = *free_points(&sketch).first().expect("expected free point");
    let proj = project_point_onto_supporting_line(pt.position, a, b).expect("projection");
    let d = dist3(pt.position, proj);
    assert!(
        d < 1e-6,
        "expected point {:?} on supporting line through {a:?}..{b:?}, dist={d}",
        pt.position
    );
}

#[when("the user presses Escape and clicks the constrained point")]
fn escape_and_click_constrained_point(world: &mut ApplicationWorld) {
    press_key(world, ViewportPhysicalKey::Escape);
    let pt = *free_points(&active_spatial_sketch(world))
        .first()
        .expect("expected constrained point");
    click_model_point(world, pt.position);
}

#[then("the point is selected independently of the line")]
fn point_selected_independently(world: &mut ApplicationWorld) {
    let st = spatial_state(world);
    let pt = *free_points(&active_spatial_sketch(world))
        .first()
        .expect("expected constrained point");
    assert_eq!(st.selected_point.map(|(_, id)| id), Some(pt.id));
    assert!(st.selected_line.is_none());
}

#[then("the line remains visible")]
fn line_remains_visible(world: &mut ApplicationWorld) {
    let (sketch, _) = first_line(world);
    assert!(sketch.visible());
    assert_eq!(sketch.lines().len(), 1);
}

fn setup_beyond_segment_fixture(world: &mut ApplicationWorld, center_point: bool) {
    open_blank_metric_part(world);
    dispatch_spatial(world, GuiSpatialSketchAction::Start);
    frame_front_view(world, [-1.2, 0.5, 1.0], 10.0);
    dispatch_spatial(world, GuiSpatialSketchAction::StartLine);
    click_model_point(world, [-0.6, 0.4, 1.0]);
    click_model_point(world, [0.4, 0.4, 1.0]);
    press_key(world, ViewportPhysicalKey::Escape);
    let doc = active_doc(world);
    world
        .app()
        .owner
        .add_spatial_free_point_for_test(doc, [-2.8, 1.5, 1.0], center_point);
    world.pump(Vec::new());
}

#[given("a native part fixture contains an editable 3D sketch with a line and a separate point")]
fn fixture_with_line_and_separate_point(world: &mut ApplicationWorld) {
    setup_beyond_segment_fixture(world, false);
}

#[given(
    "a native part fixture contains an editable 3D sketch with a line and a separate center point"
)]
fn fixture_with_line_and_separate_center_point(world: &mut ApplicationWorld) {
    setup_beyond_segment_fixture(world, true);
}

#[given(
    "the point has a Coincident relation to the line's supporting line beyond the finite segment"
)]
fn constrain_point_beyond_finite_segment(world: &mut ApplicationWorld) {
    start_coincident_and_click_free_point(world);
    click_interior_of_line(world);
    press_key(world, ViewportPhysicalKey::Escape);
    let (sketch, line) = first_line(world);
    let (a, b) = sketch.line_endpoints(&line).expect("endpoints");
    let pt = *free_points(&sketch)
        .first()
        .expect("expected constrained point");
    assert!(
        pt.position[0] < a[0].min(b[0]) - 0.5,
        "expected point beyond finite segment, got {:?} vs {:?}..{:?}",
        pt.position,
        a,
        b
    );
}

#[given("the point and its geometric constraint are visible and no sketch command is active")]
fn point_and_constraint_visible_no_command(world: &mut ApplicationWorld) {
    dispatch_spatial(world, GuiSpatialSketchAction::ToggleShowConstraints(true));
    dispatch_spatial(world, GuiSpatialSketchAction::ClearSelection);
    let st = spatial_state(world);
    assert!(st.show_constraints);
    assert!(!st.active && st.arc_mode.is_none() && !st.bend_active && !st.coincident_active);
}

#[when("the user clicks the constrained point and opens the selection candidate list")]
fn click_constrained_point_and_open_candidates(world: &mut ApplicationWorld) {
    let pt = *free_points(&active_spatial_sketch(world))
        .first()
        .expect("expected constrained point");
    click_model_point(world, pt.position);
    dispatch_spatial(world, GuiSpatialSketchAction::OpenCandidatesAt(pt.position));
}

#[then("the captured list contains a Constraint entry followed by a Point entry")]
fn candidate_list_has_constraint_then_point(world: &mut ApplicationWorld) {
    let st = spatial_state(world);
    let kinds: Vec<_> = st.candidates.iter().map(|c| c.kind).collect();
    assert!(
        kinds.len() >= 2
            && kinds[0] == GuiSpatialCandidateKind::Constraint
            && kinds[1] == GuiSpatialCandidateKind::Point,
        "expected [Constraint, Point, ...], got {:?}",
        st.candidates
    );
}

#[when("the user chooses the Constraint entry")]
fn choose_constraint_entry(world: &mut ApplicationWorld) {
    if world.app().owner.active_sketch_edit().is_some() {
        crate::native::gui_loop_tests::application_bdd::sketch::viewport_entity_interaction::junctions_and_choosers::choose_constraint_entry_2d(world);
        return;
    }
    dispatch_spatial(world, GuiSpatialSketchAction::SelectCandidate(0));
}

#[then("the selected item is the point-to-line Coincident relation")]
#[then("the point-to-line Coincident relation remains selected")]
fn selected_item_is_coincident_relation(world: &mut ApplicationWorld) {
    let sketch = active_spatial_sketch(world);
    let expected = sketch
        .constraints()
        .first()
        .expect("expected Coincident constraint")
        .id;
    assert_eq!(
        spatial_state(world).selected_constraint.map(|(_, id)| id),
        Some(expected)
    );
}

#[when("the user right-clicks in the viewport")]
fn right_click_in_viewport(world: &mut ApplicationWorld) {
    if world
        .state()
        .browser
        .as_ref()
        .is_some_and(|b| b.kind == oblikovati_gui::GuiBrowserKind::Assembly)
    {
        super::super::assembly_component_placement::right_click_in_viewport_to_end_repeat(world);
        return;
    }
    let pixel = project_model_pixel(world, [2.5, 2.5, 1.0]);
    wayland_right_click(world, pixel);
}

#[then(
    "the constraint context list displays Hide, Delete, Show All Constraints and Hide All Constraints"
)]
fn constraint_context_displays_items(world: &mut ApplicationWorld) {
    world.expect_text("Hide");
    world.expect_text("Delete");
    world.expect_text("Show All Constraints");
    world.expect_text("Hide All Constraints");
}

#[when("the user presses Escape to dismiss the context menu")]
fn press_escape_dismiss_context_menu(world: &mut ApplicationWorld) {
    press_key(world, ViewportPhysicalKey::Escape);
    if world
        .state()
        .spatial_line
        .is_some_and(|st| st.hovered_axis_constraint.is_some() || st.hovered_line.is_some())
    {
        press_key(world, ViewportPhysicalKey::Escape);
    }
}

#[when("the user clicks the same point")]
fn click_the_same_point(world: &mut ApplicationWorld) {
    let pt = *free_points(&active_spatial_sketch(world))
        .first()
        .expect("expected constrained point");
    click_model_point(world, pt.position);
}

#[then("the selected item is the sketch point")]
#[then("the selected item is the constrained spatial sketch point")]
#[then("the constrained spatial point remains selected")]
fn selected_item_is_sketch_point(world: &mut ApplicationWorld) {
    let pt = *free_points(&active_spatial_sketch(world))
        .first()
        .expect("expected constrained point");
    assert_eq!(
        spatial_state(world).selected_point.map(|(_, id)| id),
        Some(pt.id)
    );
}

#[then("the line and point remain in place")]
fn line_and_point_remain_in_place(world: &mut ApplicationWorld) {
    let (sketch, line) = first_line(world);
    let (a, b) = sketch.line_endpoints(&line).expect("endpoints");
    let pt = *free_points(&sketch)
        .first()
        .expect("expected constrained point");
    let proj = project_point_onto_supporting_line(pt.position, a, b).expect("projection");
    assert!(dist3(pt.position, proj) < 1e-6);
    assert!(pt.position[0] < a[0].min(b[0]) - 0.5);
}

#[when("the user presses F8 to show geometric constraints")]
fn press_f8_show_constraints(world: &mut ApplicationWorld) {
    press_key(world, ViewportPhysicalKey::F8);
}

#[then("the point is no longer selected")]
fn point_no_longer_selected(world: &mut ApplicationWorld) {
    if world.app().owner.active_sketch_edit().is_some() {
        assert!(
            !world
                .state()
                .sketch_selection
                .entities
                .iter()
                .any(|(_, id)| world.edited_geometry().point(*id).is_ok())
        );
        return;
    }
    assert!(spatial_state(world).selected_point.is_none());
}

#[then("the point-to-line Coincident relation is visible again")]
#[then("geometric constraints remain visible")]
fn constraints_visible(world: &mut ApplicationWorld) {
    assert!(spatial_state(world).show_constraints);
    let sketch = active_spatial_sketch(world);
    assert!(sketch.constraints().iter().any(|c| !c.hidden));
}

#[when("the user chooses the Point entry")]
fn choose_point_entry(world: &mut ApplicationWorld) {
    dispatch_spatial(world, GuiSpatialSketchAction::SelectCandidate(1));
}

#[then("the point context menu offers 3D Transform, Show All Constraints and Hide All Constraints")]
fn point_context_menu_offers_items(world: &mut ApplicationWorld) {
    world.expect_text("3D Transform");
    world.expect_text("Show All Constraints");
    world.expect_text("Hide All Constraints");
}

#[then("the Center Point option is checked")]
fn center_point_option_checked(world: &mut ApplicationWorld) {
    world.expect_text("Center Point");
    assert!(
        spatial_state(world).selected_point_is_center,
        "expected Center Point checked"
    );
}
