// SPDX-License-Identifier: GPL-2.0-only
//! Selection switching, overlap chooser, right-click hover, and fixture scenarios for 3D Sketch Arc.
use super::super::*;
use super::helpers::*;
use cucumber::{given, then, when};
use oblikovati_gui::{GuiSpatialCandidateKind, GuiSpatialSketchAction};
use oblikovati_viewport::ViewportPhysicalKey;

#[given("the user creates a three-point arc in open space and ends arc placement")]
fn create_open_space_arc_and_end(world: &mut ApplicationWorld) {
    create_three_point_arc_in_open_space(world);
}

#[given("the arc curve and its center marker are separately pickable")]
#[given("no sketch command is active and the arc center and arc body are independently pickable")]
fn arc_and_center_separately_pickable(world: &mut ApplicationWorld) {
    let st = spatial_state(world);
    assert!(!st.active && st.arc_mode.is_none());
    let center = arc_center_point(world);
    let body = arc_body_point(world);
    let dist = ((center[0] - body[0]).powi(2)
        + (center[1] - body[1]).powi(2)
        + (center[2] - body[2]).powi(2))
    .sqrt();
    assert!(dist > 0.5, "expected center and body separately pickable");
}

#[when("the user clicks the arc away from its endpoints")]
#[when("the user clicks the arc curve away from its endpoints without a modifier")]
#[given("the user selects the arc curve away from its endpoints")]
fn click_arc_away_from_endpoints(world: &mut ApplicationWorld) {
    let body = arc_body_point(world);
    click_model_point(world, body);
    let st = spatial_state(world);
    assert!(st.selected_arc.is_some() || st.helix.selected_helix.is_some());
}

#[then("the whole arc is blue while its center marker remains in its ordinary color")]
#[then("the arc curve is blue and its center marker remains in its ordinary color")]
fn arc_blue_center_ordinary(world: &mut ApplicationWorld) {
    let st = spatial_state(world);
    assert!(st.selected_arc.is_some(), "expected arc selected");
    assert!(st.selected_point.is_none(), "expected center not selected");
    let overlay = world.app().owner.datum_overlay_for_test();
    assert!(
        overlay.axes.iter().any(|a| a.selected && a.color.b > 0.8),
        "expected blue selected arc segments"
    );
}

#[then("the arc context menu offers Display Curvature and the marking menu offers Construction")]
#[then("the marking menu offers Construction and the context menu offers Display Curvature")]
#[then("the curve context menu offers Display Curvature and the marking menu offers Construction")]
fn arc_menu_curvature_and_construction(world: &mut ApplicationWorld) {
    world.expect_text("Display Curvature");
    world.expect_text("Construction");
}

#[when("the user dismisses the menu and clicks the arc center marker without a modifier")]
fn dismiss_and_click_arc_center(world: &mut ApplicationWorld) {
    press_key(world, ViewportPhysicalKey::Escape);
    let center = arc_center_point(world);
    click_model_point(world, center);
    assert!(spatial_state(world).selected_point.is_some());
}

#[then("the center marker is blue and the arc curve returns to its ordinary color")]
#[then("the endpoint marker is blue while the arc curve remains in its ordinary color")]
#[then("the endpoint is selected in blue and the arc curve returns to its ordinary color")]
#[then("the endpoint is selected and the arc curve remains in its ordinary color")]
fn point_blue_arc_ordinary(world: &mut ApplicationWorld) {
    let st = spatial_state(world);
    assert!(st.selected_point.is_some(), "expected point selected");
    assert!(st.selected_arc.is_none(), "expected arc unselected");
    let overlay = world.app().owner.datum_overlay_for_test();
    assert!(
        overlay.axes.iter().any(|a| a.selected && a.color.b > 0.8),
        "expected blue selected point marker"
    );
}

#[then("the marking menu offers Center Point and 3D Transform")]
#[then("the point marking menu offers Center Point and 3D Transform")]
fn point_menu_center_and_3d_transform(world: &mut ApplicationWorld) {
    world.expect_text("Center Point");
    world.expect_text("3D Transform");
}

#[when("the user clicks an arc endpoint")]
#[when("the user clicks an isolated arc endpoint")]
#[when("the user selects the arc endpoint as a point")]
#[given("the arc endpoint is selected as a point")]
fn click_arc_endpoint(world: &mut ApplicationWorld) {
    let start = arc_start_point(world);
    click_model_point(world, start);
    let (_, arc) = first_arc(world);
    assert_eq!(
        spatial_state(world).selected_point.map(|(_, id)| id),
        Some(arc.start)
    );
}

#[then("the compact pick cue identifies a Point in the active 3D sketch")]
fn compact_pick_cue_point(world: &mut ApplicationWorld) {
    let cue = spatial_state(world)
        .pick_cue
        .expect("expected compact pick cue");
    assert!(cue.contains("Point (3D Sketch"), "unexpected cue: {cue:?}");
}

#[when("the user opens the selection chooser")]
fn open_selection_chooser(world: &mut ApplicationWorld) {
    let sp = active_spatial_sketch(world);
    let target = if !sp.arcs().is_empty() {
        arc_start_point(world)
    } else if let Some(l0) = sp.lines().first()
        && let Some((_, b)) = sp.line_endpoints(l0)
    {
        if sp.constraints().is_empty() && sp.lines().len() >= 2 {
            let doc = world.state().document.expect("expected active document");
            let l1 = sp.lines()[1];
            let _ = world
                .app()
                .owner
                .add_spatial_coincident_for_test(doc, l0.endpoints[1], l1.id);
        }
        b
    } else {
        [0.0, 0.0, 0.0]
    };
    dispatch_spatial(world, GuiSpatialSketchAction::OpenCandidatesAt(target));
}

#[then("the chooser lists a Point followed by a Curve in the active 3D sketch")]
#[then("the captured list contains a Point entry followed by a Curve entry for the active sketch")]
fn chooser_lists_point_then_curve(world: &mut ApplicationWorld) {
    let cands = spatial_state(world).candidates;
    let point_idx = cands
        .iter()
        .position(|c| c.kind == GuiSpatialCandidateKind::Point && c.label.contains("3D Sketch"))
        .unwrap_or_else(|| panic!("expected Point candidate in {cands:?}"));
    let curve_idx = cands
        .iter()
        .position(|c| c.kind == GuiSpatialCandidateKind::Curve && c.label.contains("3D Sketch"))
        .unwrap_or_else(|| panic!("expected Curve candidate in {cands:?}"));
    assert!(
        point_idx < curve_idx,
        "expected Point before Curve in {cands:?}"
    );
}

#[when("the user chooses the Curve candidate")]
fn choose_curve_candidate(world: &mut ApplicationWorld) {
    if world.state().active_spatial_sketch.is_none() {
        let cue = world
            .state()
            .sketch_pick_cue
            .clone()
            .expect("expected 2D sketch pick cue");
        let curve = cue
            .candidates
            .iter()
            .find(|c| c.label == "Curve")
            .expect("expected Curve candidate");
        let _ = crate::work_sketch::HeadSketchWork::sketch_spline_from_gui(
            &mut world.app().owner,
            oblikovati_gui::GuiSplineAction::SelectPickCandidate {
                entity: curve.entity,
                handle: curve.handle,
            },
        );
        world.pump(Vec::new());
        return;
    }
    let idx = spatial_state(world)
        .candidates
        .iter()
        .position(|c| c.kind == GuiSpatialCandidateKind::Curve)
        .expect("expected Curve candidate");
    dispatch_spatial(world, GuiSpatialSketchAction::SelectCandidate(idx));
    let st = spatial_state(world);
    assert!(st.selected_arc.is_some() || st.helix.selected_helix.is_some());
}

#[given("the arc curve is selected and its center marker is separately pickable")]
#[given("geometric constraint glyphs are hidden and the arc curve is selected")]
fn arc_curve_is_selected(world: &mut ApplicationWorld) {
    dispatch_spatial(world, GuiSpatialSketchAction::ToggleShowConstraints(false));
    let body = arc_body_point(world);
    click_model_point(world, body);
    let st = spatial_state(world);
    assert!(st.selected_arc.is_some() || st.helix.selected_helix.is_some());
}

#[when("the user right-clicks the arc center marker")]
fn right_click_arc_center(world: &mut ApplicationWorld) {
    let center = arc_center_point(world);
    right_click_model_point(world, center);
}

#[then("the arc remains selected in blue")]
fn arc_remains_selected_blue(world: &mut ApplicationWorld) {
    let st = spatial_state(world);
    assert!(st.selected_arc.is_some() || st.helix.selected_helix.is_some());
    let overlay = world.app().owner.datum_overlay_for_test();
    assert!(overlay.axes.iter().any(|a| a.selected && a.color.b > 0.8));
}

#[then("the point-specific 3D Transform action is absent")]
fn point_3d_transform_absent(world: &mut ApplicationWorld) {
    world.expect_no_text("3D Transform");
}

#[when("the user right-clicks the arc endpoint")]
fn right_click_arc_endpoint(world: &mut ApplicationWorld) {
    let start = arc_start_point(world);
    right_click_model_point(world, start);
}

#[then("the context menu offers Select Other for the overlapping endpoint and curve")]
fn menu_offers_select_other(world: &mut ApplicationWorld) {
    world.expect_text("Select Other");
}

#[when("the user chooses Select Other and expands its candidate list")]
fn choose_select_other(world: &mut ApplicationWorld) {
    let center = world.run("SelectOther").center();
    wayland_click(world, diagnostics::pointer_pixels(center));
    assert!(!spatial_state(world).candidates.is_empty());
}

#[when("the user chooses the Point candidate and right-clicks empty viewport space")]
fn choose_point_candidate_and_right_click_empty(world: &mut ApplicationWorld) {
    let idx = spatial_state(world)
        .candidates
        .iter()
        .position(|c| c.kind == GuiSpatialCandidateKind::Point)
        .expect("expected Point candidate");
    dispatch_spatial(world, GuiSpatialSketchAction::SelectCandidate(idx));
    let empty = viewport_entity_selection::empty_viewport_point(world);
    wayland_right_click(world, empty);
}

#[given("the user selects the arc body and then selects its center without a modifier")]
fn select_arc_body_then_center(world: &mut ApplicationWorld) {
    let body = arc_body_point(world);
    click_model_point(world, body);
    let st = spatial_state(world);
    assert!(st.selected_arc.is_some() || st.helix.selected_helix.is_some());
    let center = arc_center_point(world);
    click_model_point(world, center);
    let (_, arc) = first_arc(world);
    assert_eq!(
        spatial_state(world).selected_point.map(|(_, id)| id),
        Some(arc.center)
    );
}

#[given("the arc center is the only selected object")]
#[then("the arc center remains the only selected object")]
fn arc_center_only_selected(world: &mut ApplicationWorld) {
    let (_, arc) = first_arc(world);
    let st = spatial_state(world);
    assert_eq!(st.selected_point.map(|(_, id)| id), Some(arc.center));
    assert!(st.selected_arc.is_none());
    assert!(st.selected_line.is_none());
}

#[when("the user right-clicks the arc body away from its endpoints")]
#[when("the user right-clicks the arc curve away from its endpoints")]
#[when("the user right-clicks the arc body at the captured pick location away from its endpoints")]
fn right_click_arc_body(world: &mut ApplicationWorld) {
    let body = arc_body_point(world);
    right_click_model_point(world, body);
}

#[then("the arc body appears in the hover color under the pointer")]
#[then("the arc curve is highlighted green under the pointer")]
fn arc_body_hovered_green(world: &mut ApplicationWorld) {
    assert!(
        spatial_state(world).hovered_arc.is_some(),
        "expected hovered_arc to be set"
    );
    let overlay = world.app().owner.datum_overlay_for_test();
    assert!(
        overlay
            .axes
            .iter()
            .any(|a| !a.selected && a.color.g > 0.75 && a.color.r < 0.3 && a.color.b < 0.35),
        "expected green hover highlight on arc curve"
    );
}

// --- arc-selection-fixture.feature steps ---

fn open_prepared_spatial_arc_fixture(world: &mut ApplicationWorld, with_constrained_line: bool) {
    let source = scenario_root().join("fixtures/cad/blank-metric-part.opd");
    let copy = world.scratch_folder().join(source.file_name().unwrap());
    std::fs::copy(source, &copy).unwrap();
    let document = world
        .app()
        .owner
        .document_host()
        .open_path(&copy, true)
        .unwrap();
    world.pump(Vec::new());
    world.activate_through_tab(document);
    click_start_3d_sketch(world);
    if with_constrained_line {
        dispatch_spatial(world, GuiSpatialSketchAction::StartLine);
        click_model_point(world, [-4.0, -2.0, 0.0]);
        click_model_point(world, [-1.0, -2.0, 0.0]);
        press_key(world, ViewportPhysicalKey::Escape);
        dispatch_spatial(world, GuiSpatialSketchAction::StartLine);
        click_model_point(world, [-2.5, -2.0, 0.0]);
        click_model_point(world, [-2.5, -0.5, 0.0]);
        press_key(world, ViewportPhysicalKey::Escape);
    }
    create_three_point_arc_in_open_space(world);
}

#[given(
    "a native part fixture contains an editable 3D sketch with an arc and a separate constrained line"
)]
fn fixture_arc_and_constrained_line(world: &mut ApplicationWorld) {
    open_prepared_spatial_arc_fixture(world, true);
}

#[given(
    "a native part fixture contains an editable 3D sketch with an arc whose endpoint is not a center point"
)]
#[given(
    "a native part fixture contains an editable 3D sketch with a separately pickable arc and endpoint"
)]
#[given(
    "a native part fixture reproduces the captured arc and its separately pickable center marker"
)]
fn fixture_editable_3d_arc(world: &mut ApplicationWorld) {
    open_prepared_spatial_arc_fixture(world, false);
}

#[given("the sketch is being edited with no active command")]
#[given("the user is editing that 3D sketch")]
fn editing_3d_sketch_idle(world: &mut ApplicationWorld) {
    assert!(world.state().active_spatial_sketch.is_some());
    let st = spatial_state(world);
    assert!(!st.active && st.arc_mode.is_none());
}

#[given(expr = "geometric constraint glyphs are {word}")]
fn set_constraint_glyphs_visibility(world: &mut ApplicationWorld, visibility: String) {
    if world.app().owner.active_sketch_edit().is_some() {
        let show = matches!(visibility.as_str(), "shown" | "visible");
        let key = if show {
            oblikovati_viewport::ViewportPhysicalKey::F8
        } else {
            oblikovati_viewport::ViewportPhysicalKey::F9
        };
        world.key(key, false);
        world.pump(Vec::new());
        world.pump(Vec::new());
        return;
    }
    let show = visibility == "shown";
    dispatch_spatial(world, GuiSpatialSketchAction::ToggleShowConstraints(show));
    assert_eq!(spatial_state(world).show_constraints, show);
}

#[then(expr = "the geometric constraint glyphs are {word}")]
fn assert_constraint_glyphs_visibility(world: &mut ApplicationWorld, visibility: String) {
    let want = visibility == "shown";
    assert_eq!(spatial_state(world).show_constraints, want);
}

#[given("no displayed constraint glyph overlaps the arc endpoint at the captured pick location")]
fn no_constraint_overlaps_arc_endpoint(world: &mut ApplicationWorld) {
    let start = arc_start_point(world);
    let sketch = active_spatial_sketch(world);
    for c in sketch.constraints() {
        if let Some(pt) = sketch.point(c.point) {
            let d = ((pt.position[0] - start[0]).powi(2)
                + (pt.position[1] - start[1]).powi(2)
                + (pt.position[2] - start[2]).powi(2))
            .sqrt();
            assert!(d > 0.5, "constraint overlaps arc endpoint");
        }
    }
}

#[when("the user clicks the arc endpoint and opens the selection candidate list")]
fn click_endpoint_and_open_candidates(world: &mut ApplicationWorld) {
    let start = arc_start_point(world);
    click_model_point(world, start);
    dispatch_spatial(world, GuiSpatialSketchAction::OpenCandidatesAt(start));
}

#[then("Center Point is not checked")]
fn center_point_not_checked(world: &mut ApplicationWorld) {
    assert!(!spatial_state(world).selected_point_is_center);
}

#[then("the endpoint remains selected")]
fn endpoint_remains_selected(world: &mut ApplicationWorld) {
    let (_, arc) = first_arc(world);
    assert_eq!(
        spatial_state(world).selected_point.map(|(_, id)| id),
        Some(arc.start)
    );
}

#[then("the arc curve is selected instead of the endpoint")]
fn arc_selected_instead_of_endpoint(world: &mut ApplicationWorld) {
    let st = spatial_state(world);
    assert!(st.selected_arc.is_some());
    assert!(st.selected_point.is_none());
}

#[given("the arc center point is selected")]
fn select_arc_center_point(world: &mut ApplicationWorld) {
    let center = arc_center_point(world);
    click_model_point(world, center);
    let (_, arc) = first_arc(world);
    assert_eq!(
        spatial_state(world).selected_point.map(|(_, id)| id),
        Some(arc.center)
    );
}

#[then("the center point remains selected")]
fn center_point_remains_selected(world: &mut ApplicationWorld) {
    let (_, arc) = first_arc(world);
    assert_eq!(
        spatial_state(world).selected_point.map(|(_, id)| id),
        Some(arc.center)
    );
}
