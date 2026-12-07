// SPDX-License-Identifier: GPL-2.0-only
//! Observed viewport selection, nearby pick chooser, and context/marking menu scenarios (17-21).
use super::canonical::{fit_sketch_view, open_fixture_with_sketch, place_arc_radius_dimension};
use super::*;
use crate::HeadSketchWork;

const EMPTY_SPACE: [i32; 2] = [1100, 650];

fn focus_motion(world: &mut ApplicationWorld, position: [i32; 2]) {
    world.pump(vec![
        oblikovati_viewport::ViewportEvent::Focus(true),
        oblikovati_viewport::ViewportEvent::Input(oblikovati_viewport::ViewportInput::Motion {
            position,
            modifiers: Default::default(),
        }),
    ]);
}

fn native_click(world: &mut ApplicationWorld, position: [i32; 2]) {
    focus_motion(world, position);
    world.click(position);
    world.pump(Vec::new());
}

fn native_right_click(world: &mut ApplicationWorld, position: [i32; 2]) {
    focus_motion(world, position);
    world.right_click(position);
    world.pump(Vec::new());
}

fn native_escape(world: &mut ApplicationWorld) {
    world.escape();
    world.pump(Vec::new());
}

fn arc_start_pixel(world: &mut ApplicationWorld) -> [i32; 2] {
    let arc = newest_arc(world);
    let pos = world.edited_geometry().point(arc.start).unwrap().position;
    world.sketch_pixel_of(pos)
}

fn open_select_other_at(world: &mut ApplicationWorld, position: [i32; 2]) {
    native_right_click(world, position);
    let center = world.run("Select Other").center();
    native_click(world, diagnostics::pointer_pixels(center));
    world.pump(Vec::new());
}

fn chooser_candidates(world: &ApplicationWorld) -> Vec<(String, [i32; 2])> {
    let row = world.run("Select Other");
    let mut items: Vec<_> = world
        .frame
        .runs
        .iter()
        .filter(|run| {
            run.minimum[0] > row.maximum[0]
                && (run.minimum[1] - row.minimum[1]).abs() < 150.
                && matches!(
                    run.text.as_str(),
                    "Point" | "Arc" | "Curve" | "Dimension" | "Line" | "Circle" | "Ellipse"
                )
        })
        .map(|run| {
            (
                run.text.clone(),
                run.minimum[1],
                diagnostics::pointer_pixels(run.center()),
            )
        })
        .collect();
    items.sort_by(|a, b| a.1.total_cmp(&b.1));
    items.into_iter().map(|(text, _, pt)| (text, pt)).collect()
}

fn radius_leader_endpoints(world: &mut ApplicationWorld) -> ([i32; 2], [i32; 2]) {
    let annotations = world
        .app()
        .owner
        .sketch_dimension_annotations()
        .expect("expected sketch dimension annotations");
    let line = annotations
        .labels
        .iter()
        .find_map(|label| label.line)
        .expect("expected a radius dimension leader line");
    (
        world.sketch_pixel_of(line[0]),
        world.sketch_pixel_of(line[1]),
    )
}

fn ensure_minor_guided_radius_dimension(world: &mut ApplicationWorld) {
    if world
        .edited_geometry()
        .dimensional_constraints()
        .next()
        .is_none()
    {
        place_arc_radius_dimension(world);
        world.key(ViewportPhysicalKey::Enter, false);
        world.pump(Vec::new());
        exit_tool(world);
    }
    fit_sketch_view(world);
    world.record_initial_sketch();
    world.last_capture = Some(capture_framebuffer(&mut world.app().window.native));
}

#[given(
    "a disposable copy of `fixtures/cad/ellipse/empty-yz.opd` is open with its planar sketch being edited"
)]
fn disposable_empty_yz(world: &mut ApplicationWorld) {
    open_fixture_with_sketch(world, "fixtures/cad/ellipse/empty-yz.opd");
    world.expect_ready();
}

#[given(
    "a disposable copy of `fixtures/cad/arc-three-point/minor-guided.opd` is open with its planar sketch being edited"
)]
fn disposable_minor_guided(world: &mut ApplicationWorld) {
    open_fixture_with_sketch(world, "fixtures/cad/arc-three-point/minor-guided.opd");
    fit_sketch_view(world);
    world.expect_ready();
}

#[given("the user creates a separate Three Point Arc and exits the command")]
fn create_separate_arc_and_exit(world: &mut ApplicationWorld) {
    pointer_arc(world);
    exit_tool(world);
    world.record_initial_sketch();
    world.last_capture = Some(capture_framebuffer(&mut world.app().window.native));
}

#[given("the arc and its radius dimension annotation are visible and no command is active")]
#[given("the arc and its radius dimension leader are visible and no command is active")]
fn arc_and_radius_dim_visible(world: &mut ApplicationWorld) {
    ensure_minor_guided_radius_dimension(world);
    assert!(world.state().sketch_at_ready);
    assert!(
        !world
            .app()
            .owner
            .sketch_dimension_annotations()
            .unwrap()
            .labels
            .is_empty()
    );
}

// Scenario 17: Choose an arc endpoint or its curve at the endpoint
#[when("the user clicks an exposed endpoint of the arc and opens the nearby pick chooser")]
fn click_endpoint_open_chooser(world: &mut ApplicationWorld) {
    let at = arc_start_pixel(world);
    native_click(world, at);
    open_select_other_at(world, at);
}

#[then("the chooser lists a Point followed by a Curve from the active sketch")]
fn chooser_lists_point_then_curve(world: &mut ApplicationWorld) {
    let items = chooser_candidates(world);
    assert!(
        items.len() >= 2,
        "expected at least 2 candidates, got {items:?}"
    );
    assert_eq!(items[0].0, "Point", "first candidate in {items:?}");
    assert!(
        items[1].0 == "Arc" || items[1].0 == "Curve",
        "second candidate in {items:?}"
    );
}

#[when(regex = r"^the user chooses candidate ([12])$")]
fn choose_candidate(world: &mut ApplicationWorld, index: usize) {
    if world.state().active_spatial_sketch.is_some() {
        world.app().owner.dispatch_spatial_action_for_test(
            oblikovati_gui::GuiSpatialSketchAction::SelectCandidate(index - 1),
        );
        world.pump(Vec::new());
        return;
    }
    let items = chooser_candidates(world);
    let (_, pixel) = items
        .get(index - 1)
        .unwrap_or_else(|| panic!("expected candidate {index} in {items:?}"));
    native_click(world, *pixel);
    world.pump(Vec::new());
}

#[then("the chooser closes and the endpoint is blue")]
fn chooser_closed_endpoint_selected(world: &mut ApplicationWorld) {
    assert!(!world.shows("Select Other"));
    let edit = world.app().owner.active_sketch_edit().unwrap();
    let start = newest_arc(world).start;
    assert_eq!(
        world.state().sketch_selection.entities,
        [(edit.sketch, start)]
    );
}

#[then("the chooser closes and the entire arc is blue")]
fn chooser_closed_arc_selected(world: &mut ApplicationWorld) {
    assert!(!world.shows("Select Other"));
    let edit = world.app().owner.active_sketch_edit().unwrap();
    let arc_id = newest_arc(world).id;
    assert_eq!(
        world.state().sketch_selection.entities,
        [(edit.sketch, arc_id)]
    );
}

#[then("the arc curve remains purple")]
fn arc_curve_unselected(world: &mut ApplicationWorld) {
    let arc_id = newest_arc(world).id;
    assert!(
        !world
            .state()
            .sketch_selection
            .entities
            .iter()
            .any(|(_, id)| *id == arc_id),
        "arc curve must not be selected"
    );
}

#[then("the arc center marker remains purple")]
fn arc_center_unselected(world: &mut ApplicationWorld) {
    let center = newest_arc(world).center;
    assert!(
        !world
            .state()
            .sketch_selection
            .entities
            .iter()
            .any(|(_, id)| *id == center),
        "arc center must not be selected"
    );
}

#[then("the arc remains in place")]
fn arc_remains_in_place(world: &mut ApplicationWorld) {
    if world.state().active_spatial_sketch.is_some() {
        #[cfg(target_os = "linux")]
        {
            let doc = world.state().document.expect("active document");
            let sketch = world
                .app()
                .owner
                .active_spatial_sketch_snapshot_for_test(doc)
                .expect("active 3D sketch");
            assert!(
                !sketch.arcs().is_empty(),
                "expected 3D arc to remain in place"
            );
        }
        return;
    }
    let after = world.edited_geometry();
    let before = &world.observed_sketch.as_ref().unwrap().geometry;
    assert_eq!(after.arcs(), before.arcs());
}

// Scenario 18: Inspect a selected three-point arc
#[when("the user clicks the arc away from its endpoints and right-clicks empty sketch space")]
fn click_arc_right_click_empty(world: &mut ApplicationWorld) {
    let mid = arc_middle_pixel(world);
    native_click(world, mid);
    native_right_click(world, EMPTY_SPACE);
}

#[then("the entire arc appears blue")]
fn entire_arc_blue(world: &mut ApplicationWorld) {
    let edit = world.app().owner.active_sketch_edit().unwrap();
    let arc_id = newest_arc(world).id;
    assert_eq!(
        world.state().sketch_selection.entities,
        [(edit.sketch, arc_id)]
    );
}

#[then("the marking menu offers Construction and Finish 2D Sketch")]
fn marking_offers_construction_and_finish(world: &mut ApplicationWorld) {
    world.expect_text("Construction");
    world.expect_text("Finish 2D Sketch");
}

#[then("the context menu offers Repeat Three Point Arc, Display Curvature, and Close Loop")]
fn context_offers_repeat_curvature_close_loop(world: &mut ApplicationWorld) {
    world.expect_text("Repeat Three Point Arc");
    world.expect_text("Display Curvature");
    world.expect_text("Close Loop");
}

#[then("the menus close and the arc remains selected")]
fn menus_close_arc_selected(world: &mut ApplicationWorld) {
    assert!(!world.shows("Display Curvature"));
    assert!(!world.shows("Close Loop"));
    entire_arc_blue(world);
}

// Scenario 19: Switch selection from an arc endpoint to its center
#[when("the user selects an exposed arc endpoint and right-clicks empty sketch space")]
fn select_endpoint_right_click_empty(world: &mut ApplicationWorld) {
    let at = arc_start_pixel(world);
    native_click(world, at);
    native_right_click(world, EMPTY_SPACE);
}

#[then("the endpoint is blue and the arc and center marker are purple")]
fn endpoint_selected_others_not(world: &mut ApplicationWorld) {
    let edit = world.app().owner.active_sketch_edit().unwrap();
    let arc = newest_arc(world);
    assert_eq!(
        world.state().sketch_selection.entities,
        [(edit.sketch, arc.start)]
    );
}

#[then("the marking menu offers Center Point and Finish 2D Sketch")]
fn marking_offers_center_point_and_finish(world: &mut ApplicationWorld) {
    world.expect_text("Center Point");
    world.expect_text("Finish 2D Sketch");
}

#[then("the context menu offers Repeat Three Point Arc but not Display Curvature or Close Loop")]
fn context_repeat_without_curvature_or_close_loop(world: &mut ApplicationWorld) {
    world.expect_text("Repeat Three Point Arc");
    assert!(!world.shows("Display Curvature"));
    assert!(!world.shows("Close Loop"));
}

#[when("the user presses Escape, clicks the arc center, and right-clicks empty sketch space")]
fn escape_click_center_right_click_empty(world: &mut ApplicationWorld) {
    native_escape(world);
    let center = arc_center_pixel(world);
    native_click(world, center);
    native_right_click(world, EMPTY_SPACE);
}

#[then("the center marker is blue and the endpoint and arc are unselected")]
fn center_selected_others_not(world: &mut ApplicationWorld) {
    let edit = world.app().owner.active_sketch_edit().unwrap();
    let arc = newest_arc(world);
    assert_eq!(
        world.state().sketch_selection.entities,
        [(edit.sketch, arc.center)]
    );
}

// Scenario 20: Switch selection from an arc radius dimension to its curve
#[when(
    "the user clicks the radius dimension leader away from the arc and right-clicks empty sketch space"
)]
fn click_leader_right_click_empty(world: &mut ApplicationWorld) {
    let (junction, text) = radius_leader_endpoints(world);
    let mid = [
        (junction[0] + text[0] * 3) / 4,
        (junction[1] + text[1] * 3) / 4,
    ];
    native_click(world, mid);
    native_right_click(world, EMPTY_SPACE);
}

#[then("the dimension text and leader appear blue while the arc remains purple")]
fn dimension_selected_arc_unselected(world: &mut ApplicationWorld) {
    assert!(
        !world.state().selected_sketch_dimensions.is_empty(),
        "expected radius dimension to be selected"
    );
    arc_curve_unselected(world);
}

#[then("the marking menu offers Driven Dimension and Dimension Properties")]
fn marking_offers_driven_and_properties(world: &mut ApplicationWorld) {
    world.expect_text("Driven Dimension");
    world.expect_text("Dimension Properties");
}

#[when("the user presses Escape and clicks the arc away from its endpoints and dimension leader")]
fn escape_and_click_arc_away(world: &mut ApplicationWorld) {
    native_escape(world);
    world.pump(Vec::new());
    let (junction, _) = radius_leader_endpoints(world);
    let candidate = [0.15, 0.25, 0.75, 0.85]
        .into_iter()
        .map(|fraction| arc_fraction_pixel(world, fraction))
        .max_by_key(|pt| (pt[0] - junction[0]).pow(2) + (pt[1] - junction[1]).pow(2))
        .unwrap();
    native_click(world, candidate);
}

#[when("the user right-clicks empty sketch space")]
fn right_click_empty(world: &mut ApplicationWorld) {
    native_right_click(world, EMPTY_SPACE);
}

#[then("the entire arc appears blue and the dimension annotation returns to green")]
fn arc_selected_dim_unselected(world: &mut ApplicationWorld) {
    entire_arc_blue(world);
    assert!(
        world.state().selected_sketch_dimensions.is_empty(),
        "expected dimension selection to clear"
    );
}

#[then("the context menu offers Display Curvature and Close Loop")]
fn context_offers_curvature_and_close_loop(world: &mut ApplicationWorld) {
    world.expect_text("Display Curvature");
    world.expect_text("Close Loop");
}

#[then("the dimension and arc remain in place")]
#[then("the arc and dimension remain in place")]
fn dimension_and_arc_in_place(world: &mut ApplicationWorld) {
    let after = world.edited_geometry();
    let before = &world.observed_sketch.as_ref().unwrap().geometry;
    assert_eq!(after.arcs(), before.arcs());
    assert_eq!(
        after.dimensional_constraints().count(),
        before.dimensional_constraints().count()
    );
}

// Scenario 21: Choose the radius dimension or arc at the leader junction
#[when(
    "the user clicks where the radius dimension leader meets the arc and opens the nearby pick chooser"
)]
fn click_leader_junction_open_chooser(world: &mut ApplicationWorld) {
    let (junction, _) = radius_leader_endpoints(world);
    native_click(world, junction);
    open_select_other_at(world, junction);
}

#[then("the chooser lists a Dimension followed by a Curve from the active sketch")]
fn chooser_lists_dimension_then_curve(world: &mut ApplicationWorld) {
    let items = chooser_candidates(world);
    assert!(
        items.len() >= 2,
        "expected at least 2 candidates, got {items:?}"
    );
    assert_eq!(items[0].0, "Dimension", "first candidate in {items:?}");
    assert!(
        items[1].0 == "Arc" || items[1].0 == "Curve",
        "second candidate in {items:?}"
    );
}

#[then("the chooser closes and the radius annotation appears blue")]
fn chooser_closed_radius_selected(world: &mut ApplicationWorld) {
    assert!(!world.shows("Select Other"));
    assert!(
        !world.state().selected_sketch_dimensions.is_empty(),
        "expected radius dimension selected"
    );
}

#[then("the chooser closes and the complete arc appears blue")]
fn chooser_closed_complete_arc_selected(world: &mut ApplicationWorld) {
    chooser_closed_arc_selected(world);
}

#[then("the arc appears in its unselected color")]
fn arc_unselected_color(world: &mut ApplicationWorld) {
    arc_curve_unselected(world);
}

#[then("the radius annotation appears in its unselected color")]
fn radius_unselected_color(world: &mut ApplicationWorld) {
    assert!(
        world.state().selected_sketch_dimensions.is_empty(),
        "expected radius annotation unselected"
    );
}
