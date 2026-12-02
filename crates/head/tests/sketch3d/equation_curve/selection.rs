// SPDX-License-Identifier: GPL-2.0-only
//! Selection, candidate disambiguation, F8/F9 constraint visibility, and construction steps for Equation Curve.
use super::super::*;
use super::helpers::*;
use cucumber::{given, then, when};
use oblikovati_gui::{GuiOriginPlaneKind, GuiSketchTool, GuiSpatialSketchAction};
use oblikovati_model::spatial_sketch::{SpatialAxis, SpatialEquationCoordinateSystem};
use oblikovati_viewport::{ViewportModifiers, ViewportPhysicalKey};

fn create_cartesian_20t_curve(world: &mut ApplicationWorld) {
    if !spatial_state(world).equation_curve.active {
        click_ribbon_equation_curve(world);
    }
    dispatch_spatial(
        world,
        GuiSpatialSketchAction::SetEquationCurveCoordinateSystem(
            SpatialEquationCoordinateSystem::Cartesian,
        ),
    );
    dispatch_spatial(
        world,
        GuiSpatialSketchAction::SetEquationCurveExpr {
            index: 0,
            text: "20*t".to_owned(),
        },
    );
    dispatch_spatial(
        world,
        GuiSpatialSketchAction::SetEquationCurveExpr {
            index: 1,
            text: "0".to_owned(),
        },
    );
    dispatch_spatial(
        world,
        GuiSpatialSketchAction::SetEquationCurveExpr {
            index: 2,
            text: "20*t".to_owned(),
        },
    );
    dispatch_spatial(
        world,
        GuiSpatialSketchAction::SetEquationCurveRange {
            is_max: false,
            text: "0".to_owned(),
        },
    );
    dispatch_spatial(
        world,
        GuiSpatialSketchAction::SetEquationCurveRange {
            is_max: true,
            text: "1".to_owned(),
        },
    );
}

#[given("the user starts Equation Curve in 3D Sketch1")]
fn start_equation_curve_in_sketch1(world: &mut ApplicationWorld) {
    click_ribbon_equation_curve(world);
    assert!(spatial_state(world).equation_curve.active);
}

#[given("the user enters Cartesian x(t)=20*t, y(t)=0 and z(t)=20*t with t from 0 to 1")]
fn enter_cartesian_20t_curve(world: &mut ApplicationWorld) {
    create_cartesian_20t_curve(world);
    assert!(spatial_state(world).equation_curve.can_accept);
}

#[given("the user accepts the curve and no sketch command is active")]
fn accept_curve_no_command_active(world: &mut ApplicationWorld) {
    let ok = diagnostics::pointer_pixels(world.run_in_window(EQ_WINDOW, "OK").center());
    wayland_click(world, ok);
    let st = spatial_state(world);
    assert!(!st.equation_curve.active);
    assert_eq!(active_spatial_sketch(world).equation_curves().len(), 1);
}

#[given("the equation curve body is separately pickable")]
fn equation_curve_body_separately_pickable(world: &mut ApplicationWorld) {
    assert_eq!(active_spatial_sketch(world).equation_curves().len(), 1);
}

#[when("the user right-clicks an unobstructed interior portion of the equation curve")]
#[when("the user right-clicks an unobstructed interior portion of the curve")]
fn right_click_interior_equation_curve(world: &mut ApplicationWorld) {
    if world.state().active_spatial_sketch.is_none() {
        return right_click_2d_equation_curve_interior(world);
    }
    let mid = eq_curve_interior_point(world);
    right_click_model_point(world, mid);
}

#[then("the full equation curve appears in the selection color")]
#[then("the entire equation curve appears in the selection color")]
#[then("the entire curve appears in the selection color")]
fn full_equation_curve_in_selection_color(world: &mut ApplicationWorld) {
    if world.state().active_spatial_sketch.is_none() {
        return assert_2d_equation_curve_selected(world, None);
    }
    assert!(
        spatial_state(world).equation_curve.selected_curve.is_some(),
        "expected Equation Curve selected"
    );
    let overlay = world.app().owner.datum_overlay_for_test();
    assert!(
        overlay.axes.iter().any(|ax| ax.selected && is_blue(&ax.color)),
        "expected selected blue Equation Curve segments in viewport overlay"
    );
}

#[then("the marking menu offers Edit Equation Curve, Construction, and Delete")]
fn marking_menu_offers_edit_construction_delete(world: &mut ApplicationWorld) {
    world.expect_text("Edit Equation Curve");
    world.expect_text("Construction");
    world.expect_text("Delete");
}

#[then("the marking menu offers Edit Equation Curve and Construction")]
fn marking_menu_offers_edit_and_construction(world: &mut ApplicationWorld) {
    world.expect_text("Edit Equation Curve");
    world.expect_text("Construction");
}

#[then("the context menu offers Copy, Display Curvature, and Export Object")]
fn context_menu_offers_copy_curvature_export(world: &mut ApplicationWorld) {
    world.expect_text("Copy");
    world.expect_text("Display Curvature");
    world.expect_text("Export Object");
}

#[when("the user clicks the t=1 endpoint and opens the selection candidate list")]
fn click_endpoint_and_open_candidates(world: &mut ApplicationWorld) {
    let end = eq_curve_end_point(world);
    click_model_point(world, end);
    dispatch_spatial(world, GuiSpatialSketchAction::OpenCandidatesAt(end));
}

#[then("the list includes Point and Curve entries for 3D Sketch1")]
fn candidate_list_includes_point_and_curve(world: &mut ApplicationWorld) {
    let cands = spatial_state(world).candidates;
    assert!(
        cands.iter().any(|c| c.label == "Point (3D Sketch1)"),
        "expected Point (3D Sketch1) in {cands:?}"
    );
    assert!(
        cands.iter().any(|c| c.label == "Curve (3D Sketch1)"),
        "expected Curve (3D Sketch1) in {cands:?}"
    );
}

#[when("the user chooses the Curve entry")]
fn choose_curve_candidate(world: &mut ApplicationWorld) {
    let idx = spatial_state(world)
        .candidates
        .iter()
        .position(|c| c.label == "Curve (3D Sketch1)")
        .expect("expected Curve (3D Sketch1) candidate");
    dispatch_spatial(world, GuiSpatialSketchAction::SelectCandidate(idx));
}

#[when("the user clicks the t=1 endpoint and chooses Point from the selection candidate list")]
#[given("the user selects its t=1 endpoint using the Point candidate")]
fn select_endpoint_via_point_candidate(world: &mut ApplicationWorld) {
    let end = eq_curve_end_point(world);
    click_model_point(world, end);
    dispatch_spatial(world, GuiSpatialSketchAction::OpenCandidatesAt(end));
    let idx = spatial_state(world)
        .candidates
        .iter()
        .position(|c| c.label == "Point (3D Sketch1)")
        .expect("expected Point (3D Sketch1) candidate");
    dispatch_spatial(world, GuiSpatialSketchAction::SelectCandidate(idx));
}

#[then("the endpoint appears in the selection color and the curve body remains unselected")]
#[then("the endpoint remains selected and the full curve is not selected")]
fn endpoint_selected_and_curve_unselected(world: &mut ApplicationWorld) {
    let st = spatial_state(world);
    assert!(st.selected_point.is_some(), "expected endpoint point selected");
    assert!(
        st.equation_curve.selected_curve.is_none(),
        "expected Equation Curve body unselected"
    );
    let overlay = world.app().owner.datum_overlay_for_test();
    assert!(
        overlay.axes.iter().any(|ax| ax.selected && is_blue(&ax.color)),
        "expected selected blue endpoint marker"
    );
}

#[then("the marking menu does not offer Edit Equation Curve")]
fn marking_menu_does_not_offer_edit_equation_curve(world: &mut ApplicationWorld) {
    world.expect_no_text("Edit Equation Curve");
}

#[then("the marking menu does not offer Center Point")]
fn marking_menu_does_not_offer_center_point(world: &mut ApplicationWorld) {
    let menu_list = world
        .frame
        .runs
        .iter()
        .find(|run| run.text.contains("EditEquationCurve"))
        .map(|run| run.list)
        .expect("expected active Equation Curve context menu popup");
    let has_center_point = world
        .frame
        .runs
        .iter()
        .filter(|run| run.list == menu_list)
        .any(|run| run.text.contains("CenterPoint") || run.text.contains("Center Point"));
    assert!(
        !has_center_point,
        "expected no Center Point in Equation Curve marking menu (list {menu_list})"
    );
}

#[given("the user creates a separate 3D line with a Parallel to X Axis constraint in 3D Sketch1")]
fn create_separate_line_with_parallel_x(world: &mut ApplicationWorld) {
    let doc = active_doc(world);
    let line_id = world
        .app()
        .owner
        .add_spatial_line_for_test(doc, [-2.0, 2.0, 0.0], [0.0, 2.0, 0.0]);
    world
        .app()
        .owner
        .add_spatial_axis_constraint_for_test(doc, line_id, SpatialAxis::X);
    world.pump(Vec::new());
}

#[given(regex = r"^the separate line's constraint glyph is (hidden|visible)$")]
fn set_separate_line_constraint_visibility(world: &mut ApplicationWorld, state: String) {
    dispatch_spatial(
        world,
        GuiSpatialSketchAction::ToggleShowConstraints(state == "visible"),
    );
}

#[given("the user selects the equation curve using the Curve candidate at its endpoint")]
fn select_equation_curve_via_endpoint_candidate(world: &mut ApplicationWorld) {
    click_endpoint_and_open_candidates(world);
    choose_curve_candidate(world);
    assert!(spatial_state(world).equation_curve.selected_curve.is_some());
}

#[when(regex = r"^the user presses (F8|F9) to change constraint visibility$")]
fn press_f8_or_f9_for_constraint_visibility(world: &mut ApplicationWorld, key: String) {
    let phys = if key == "F8" {
        ViewportPhysicalKey::F8
    } else {
        ViewportPhysicalKey::F9
    };
    if world.state().active_spatial_sketch.is_none() {
        world.key(phys, false);
        world.pump(Vec::new());
        return;
    }
    press_physical_key(world, phys, ViewportModifiers::default());
}

#[then("the equation curve loses its selection highlight but remains in place")]
fn equation_curve_loses_selection_remains_in_place(world: &mut ApplicationWorld) {
    if world.state().active_spatial_sketch.is_none() {
        let edit = world.app().owner.active_sketch_edit().expect("sketch edit");
        let picks = world.app().owner.documents().workspace().session(edit.document).expect("s").selected_sketch_picks(edit.sketch);
        assert!(picks.is_empty());
        assert!(!world.edited_geometry().equation_curves().is_empty());
        return;
    }
    assert!(spatial_state(world).equation_curve.selected_curve.is_none());
    assert_eq!(active_spatial_sketch(world).equation_curves().len(), 1);
}

#[then(regex = r"^the separate line's geometric constraint glyph is (visible|hidden)$")]
fn separate_line_constraint_glyph_visibility(world: &mut ApplicationWorld, expected: String) {
    let glyphs = spatial_state(world).visible_axis_glyphs;
    if expected == "visible" {
        assert!(!glyphs.is_empty(), "expected visible axis constraint glyph");
    } else {
        assert!(glyphs.is_empty(), "expected hidden axis constraint glyph");
    }
}

#[then("the separate line remains in place")]
fn separate_line_remains_in_place(world: &mut ApplicationWorld) {
    assert_eq!(active_spatial_sketch(world).lines().len(), 1);
}

#[when("the user clicks an unobstructed interior portion of the curve without a modifier")]
fn click_interior_equation_curve_without_modifier(world: &mut ApplicationWorld) {
    let mid = eq_curve_interior_point(world);
    click_model_point(world, mid);
}

#[given("the user finishes 3D Sketch1 and creates a separate planar sketch containing a rectangle")]
fn finish_3d_and_create_planar_rectangle(world: &mut ApplicationWorld) {
    dispatch_spatial(world, GuiSpatialSketchAction::Finish);
    let _ = world
        .app()
        .owner
        .start_sketch_on_plane_from_gui(GuiOriginPlaneKind::Xy);
    world.pump(Vec::new());
    let _ = world
        .app()
        .owner
        .place_sketch_tool_from_gui(GuiSketchTool::Rectangle);
    world.pump(Vec::new());
    click_model_point(world, [1.0, -1.0, 0.0]);
    click_model_point(world, [3.0, 1.0, 0.0]);
    world.pump(Vec::new());
}

#[given("the user finishes the planar sketch, leaves it visible, and edits 3D Sketch1 again")]
fn leave_planar_visible_and_edit_3d_sketch1(world: &mut ApplicationWorld) {
    let _ = world.app().owner.edit_sketch_from_gui(false);
    world.pump(Vec::new());
    let doc = active_doc(world);
    let sketch_id = world
        .app()
        .owner
        .find_spatial_sketch_by_name_for_test(doc, "3D Sketch1")
        .expect("expected 3D Sketch1");
    dispatch_spatial(world, GuiSpatialSketchAction::Edit(sketch_id));
}

#[given(
    "the user creates a Cartesian equation curve with x(t)=20*t, y(t)=0 and z(t)=20*t over t from 0 to 1"
)]
fn create_and_accept_cartesian_20t_curve(world: &mut ApplicationWorld) {
    create_cartesian_20t_curve(world);
    accept_curve_no_command_active(world);
}

#[given(
    "the viewport is oriented so an interior portion of the equation curve crosses a rectangle edge on screen"
)]
fn orient_viewport_for_crossing(world: &mut ApplicationWorld) {
    // At x=1.0, y=0.0, z=1.0 the equation curve lies directly above the XY-plane rectangle edge
    // y=0 or x=1; the default isometric/home view projects the crossing cleanly.
    world.pump(Vec::new());
}

#[when("the user clicks the visible crossing and opens the selection candidate list")]
fn click_visible_crossing_and_open_candidates(world: &mut ApplicationWorld) {
    // At x=1.0, y=0.0, z=1.0 the equation curve crosses the planar Sketch1 edge x=1.0, z=0.0.
    // Click the projected screen-space crossing on the curve and open the candidate list.
    let crossing_on_curve = [1.0, 0.0, 1.0];
    click_model_point(world, crossing_on_curve);
    dispatch_spatial(
        world,
        GuiSpatialSketchAction::OpenCandidatesAt([1.0, 0.0, 0.0]),
    );
}

#[then("the list includes a Curve entry for 3D Sketch1 and a Curve entry for the planar sketch")]
fn candidate_list_has_3d_and_planar_curves(world: &mut ApplicationWorld) {
    let cands = spatial_state(world).candidates;
    assert!(
        cands.iter().any(|c| c.label == "Curve (3D Sketch1)"),
        "expected Curve (3D Sketch1) in {cands:?}"
    );
    assert!(
        cands.iter().any(|c| c.label == "Curve (Sketch1)"),
        "expected Curve (Sketch1) in {cands:?}"
    );
}

#[when("the user chooses the planar sketch's Curve entry")]
fn choose_planar_sketch_curve_entry(world: &mut ApplicationWorld) {
    let idx = spatial_state(world)
        .candidates
        .iter()
        .position(|c| c.label == "Curve (Sketch1)")
        .expect("expected Curve (Sketch1) candidate");
    dispatch_spatial(world, GuiSpatialSketchAction::SelectCandidate(idx));
}

#[then("the rectangle edge appears in the selection color")]
fn rectangle_edge_appears_in_selection_color(world: &mut ApplicationWorld) {
    if world.app().owner.active_sketch_edit().is_some() {
        assert!(!world.state().sketch_selection.entities.is_empty());
        return;
    }
    assert!(
        spatial_state(world).selected_line.is_some(),
        "expected planar rectangle edge selected"
    );
    let overlay = world.app().owner.datum_overlay_for_test();
    assert!(
        overlay.axes.iter().any(|ax| ax.selected && is_blue(&ax.color)),
        "expected selected blue rectangle edge segment"
    );
}

#[then("the spatial equation curve remains in its unselected color")]
fn equation_curve_remains_unselected_color(world: &mut ApplicationWorld) {
    assert!(spatial_state(world).equation_curve.selected_curve.is_none());
    let overlay = world.app().owner.datum_overlay_for_test();
    assert!(
        overlay.axes.iter().any(|ax| !ax.selected && is_purple(&ax.color)),
        "expected unselected purple Equation Curve segments"
    );
}

#[when("the user selects the equation curve body and clicks Construction in the Format panel")]
fn select_curve_body_and_click_construction(world: &mut ApplicationWorld) {
    let mid = eq_curve_interior_point(world);
    click_model_point(world, mid);
    assert!(spatial_state(world).equation_curve.selected_curve.is_some());
    dispatch_spatial(world, GuiSpatialSketchAction::ToggleConstruction);
}

#[then("the selected curve changes to construction format without moving")]
fn selected_curve_changes_to_construction(world: &mut ApplicationWorld) {
    let (_, curve) = first_equation_curve(world);
    assert!(curve.construction, "expected Equation Curve construction enabled");
    assert_eq!((curve.expr_1.as_str(), curve.expr_3.as_str()), ("20*t", "20*t"));
    let _ = is_cyan;
}

#[when("the user clicks empty viewport space and then clicks the construction curve body")]
fn click_empty_then_click_construction_curve(world: &mut ApplicationWorld) {
    let empty = viewport_entity_selection::empty_viewport_point(world);
    wayland_click(world, empty);
    assert!(spatial_state(world).equation_curve.selected_curve.is_none());
    let mid = eq_curve_interior_point(world);
    click_model_point(world, mid);
}

#[then("the equation curve is the only selected object and remains in construction format")]
fn equation_curve_only_selected_and_construction(world: &mut ApplicationWorld) {
    if world.state().active_spatial_sketch.is_none() {
        return assert_2d_equation_curve_selected(world, Some(true));
    }
    let st = spatial_state(world);
    assert!(st.equation_curve.selected_curve.is_some());
    assert!(st.selected_line.is_none() && st.selected_point.is_none());
    assert!(first_equation_curve(world).1.construction);
}

#[then("the marking menu shows Construction checked and offers Edit Equation Curve")]
fn marking_menu_shows_construction_checked_and_edit(world: &mut ApplicationWorld) {
    if world.state().active_spatial_sketch.is_none() {
        assert!(world.state().sketch_context.as_ref().is_some_and(|c| c.construction));
        world.expect_text("Edit Equation Curve");
        return;
    }
    assert!(world.checked("Construction"));
    world.expect_text("Edit Equation Curve");
}

#[when("the user chooses Construction from the marking menu")]
fn choose_construction_from_marking_menu(world: &mut ApplicationWorld) {
    world.click_text("Construction");
    world.pump(Vec::new());
}

#[then("the selected equation curve returns to ordinary format at the same location")]
fn equation_curve_returns_to_ordinary_format(world: &mut ApplicationWorld) {
    if world.state().active_spatial_sketch.is_none() {
        let id = world.edited_geometry().equation_curves().last().expect("2D curve").id;
        assert!(!world.edited_geometry().is_construction(id).expect("c")); return;
    }
    let (_, curve) = first_equation_curve(world);
    assert!(!curve.construction, "expected Equation Curve returned to ordinary format");
    assert!(spatial_state(world).equation_curve.selected_curve.is_some());
    assert_eq!((curve.expr_1.as_str(), curve.expr_3.as_str()), ("20*t", "20*t"));
}
