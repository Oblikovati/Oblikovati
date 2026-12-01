// SPDX-License-Identifier: GPL-2.0-only
//! Scenarios 05, 06, 07, and 08: rectangular cut-edges, visibility isolation, associative edit, save/reopen.
use super::super::super::ApplicationWorld;
use super::helpers as h;
use cucumber::{given, then, when};
use oblikovati_gui::GuiInspectAction;
use oblikovati_model::sketch::SketchEntityConstraintState;

#[given(
    "a copy of `fixtures/cad/project-cut-edges/rectangular-section.opd` is open with Sketch3 being edited"
)]
#[given(
    "a writable copy of `fixtures/cad/project-cut-edges/rectangular-section.opd` is open with Sketch3 being edited"
)]
fn open_rectangular_section_sketch3(world: &mut ApplicationWorld) {
    h::open_fixture_and_edit_sketch(
        world,
        "fixtures/cad/project-cut-edges/rectangular-section.opd",
        "Sketch3",
    );
}

#[given(
    "a writable copy of `fixtures/cad/project-cut-edges/rectangular-section-10mm.opd` is open with Sketch3 being edited"
)]
fn open_rectangular_section_10mm_sketch3(world: &mut ApplicationWorld) {
    h::open_fixture_and_edit_sketch(
        world,
        "fixtures/cad/project-cut-edges/rectangular-section-10mm.opd",
        "Sketch3",
    );
}

#[given("the native part contains a visible rectangular solid")]
fn visible_rectangular_solid(world: &mut ApplicationWorld) {
    assert!(h::solid1_visible(world), "expected Solid1 visible");
}

#[given("Sketch3 uses XZ Plane through that solid")]
fn sketch3_uses_xz_plane(world: &mut ApplicationWorld) {
    let plane = h::sketch_plane(world, "Sketch3");
    let normal = plane.normal();
    assert!(
        normal[1].abs() > 0.99,
        "expected XZ plane normal along Y, got {normal:?}"
    );
}

#[when("the user open Solid1 context menu and turn Visibility off")]
fn hide_solid1(world: &mut ApplicationWorld) {
    h::set_solid1_visibility(world, false);
}

#[then("a yellow rectangular intersection remains")]
#[then("all four yellow contour sides remain visible")]
fn yellow_rectangular_contour_remains(world: &mut ApplicationWorld) {
    let geo = h::sketch_geometry(world, "Sketch3");
    assert_eq!(
        geo.lines().len(),
        4,
        "expected 4 sides in rectangular cut-edge contour, got {}",
        geo.lines().len()
    );
    let states = h::sketch_constraint_states(world, "Sketch3");
    for line in geo.lines() {
        assert_eq!(
            states.get(&line.id),
            Some(&SketchEntityConstraintState::Projected),
            "expected projected (yellow) state on cut-edge line {:?}",
            line.id
        );
    }
}

#[given("the user invokes Project Cut Edges on Sketch3 while the rectangular solid is visible")]
fn invoke_cut_edges_while_visible(world: &mut ApplicationWorld) {
    assert!(h::solid1_visible(world));
    h::invoke_project_cut_edges(world);
    assert_eq!(h::sketch_geometry(world, "Sketch3").lines().len(), 4);
}

#[given("the cut-edge contour overlaps the visible solid")]
fn contour_overlaps_visible_solid(world: &mut ApplicationWorld) {
    assert!(h::solid1_visible(world));
    assert_eq!(h::sketch_geometry(world, "Sketch3").lines().len(), 4);
}

#[then("the source body is hidden")]
fn source_body_is_hidden(world: &mut ApplicationWorld) {
    assert!(!h::solid1_visible(world), "expected Solid1 to be hidden");
}

#[given("the user invokes Project Cut Edges and finishes Sketch3")]
fn invoke_cut_edges_and_finish(world: &mut ApplicationWorld) {
    h::invoke_project_cut_edges(world);
    let (depth_mm, _) = h::depth_segment_info(world, "Sketch3");
    h::CUT_EDGES_MEM.with(|m| m.borrow_mut().depth_len_before_mm = Some(depth_mm));
    h::finish_sketch(world);
}

#[given("the user opens the source extrusion for editing")]
fn open_source_extrusion_for_editing(world: &mut ApplicationWorld) {
    let feature = h::source_extrusion_feature(world);
    h::CUT_EDGES_MEM.with(|m| m.borrow_mut().source_extrusion = Some(feature));
}

#[given("the contour was created from the 10 mm source depth")]
fn contour_from_10mm_depth(world: &mut ApplicationWorld) {
    let (depth_mm, _) = h::depth_segment_info(world, "Sketch3");
    assert!(
        (depth_mm - 10.0).abs() < 1e-2,
        "expected initial 10 mm depth segment, got {depth_mm:.3} mm"
    );
}

#[when("the source extrusion depth is changed to 20 mm")]
fn change_extrusion_depth_to_20mm(world: &mut ApplicationWorld) {
    h::edit_source_extrusion_depth(world, "20 mm");
}

#[then("the retained contour visibly lengthens")]
fn contour_visibly_lengthens(world: &mut ApplicationWorld) {
    let before = h::CUT_EDGES_MEM
        .with(|m| m.borrow().depth_len_before_mm)
        .unwrap_or(10.0);
    let (after, _) = h::depth_segment_info(world, "Sketch3");
    assert!(
        after > before + 5.0 && (after - 20.0).abs() < 1e-2,
        "expected contour depth to lengthen from {before:.3} mm to 20.000 mm, got {after:.3} mm"
    );
}

#[when("the user open Measure and select its depth segment")]
fn open_measure_and_select_depth_segment(world: &mut ApplicationWorld) {
    use crate::HeadWindow as _;
    let _ = world
        .app()
        .window
        .navigate_view(oblikovati_viewport::ViewportNavigation::Home { margin: 0.1 });
    world.pump(Vec::new());
    world
        .app()
        .owner
        .inspect_from_gui(GuiInspectAction::StartMeasure)
        .expect("start Measure");
    world.pump(Vec::new());
    let (_, [a, b]) = h::depth_segment_info(world, "Sketch3");
    let mid = [
        (a[0] + b[0]) * 0.5,
        (a[1] + b[1]) * 0.5,
        (a[2] + b[2]) * 0.5,
    ];
    let px = h::model_point_pixel(world, mid);
    world.click(px);
    world.pump(Vec::new());
}

#[when("the user close Measure and undo the source edit")]
fn close_measure_and_undo(world: &mut ApplicationWorld) {
    world
        .app()
        .owner
        .inspect_from_gui(GuiInspectAction::FinishMeasure)
        .expect("close Measure");
    world.pump(Vec::new());
    world.undo();
    world.pump(Vec::new());
}

#[then("the contour shortens")]
fn contour_shortens(world: &mut ApplicationWorld) {
    let (depth_mm, _) = h::depth_segment_info(world, "Sketch3");
    assert!(
        (depth_mm - 10.0).abs() < 1e-2,
        "expected contour depth to shorten back to 10.000 mm after Undo, got {depth_mm:.3} mm"
    );
}

#[when("the user redo the source edit")]
fn redo_source_edit(world: &mut ApplicationWorld) {
    world.redo();
    world.pump(Vec::new());
}

#[then("the longer contour returns")]
fn longer_contour_returns(world: &mut ApplicationWorld) {
    let (depth_mm, _) = h::depth_segment_info(world, "Sketch3");
    assert!(
        (depth_mm - 20.0).abs() < 1e-2,
        "expected contour depth to return to 20.000 mm after Redo, got {depth_mm:.3} mm"
    );
}

#[given(
    "the user finishes Sketch3, changes the source extrusion depth to 20 mm, edits Sketch3, invokes Project Cut Edges, hides the source solid, finishes the sketch and saves the working native document"
)]
fn prepare_saved_updated_contour_document(world: &mut ApplicationWorld) {
    h::finish_sketch(world);
    h::edit_source_extrusion_depth(world, "20 mm");
    h::begin_edit_sketch(world, "Sketch3");
    h::invoke_project_cut_edges(world);
    h::set_solid1_visibility(world, false);
    h::finish_sketch(world);
}

#[given(
    "the working native document was saved with the updated rectangular contour and hidden source"
)]
fn verify_saved_state_preconditions(world: &mut ApplicationWorld) {
    assert_eq!(h::sketch_geometry(world, "Sketch3").lines().len(), 4);
    assert!(
        !h::solid1_visible(world),
        "expected Solid1 hidden before save"
    );
}

#[when("the user closes and reopens the saved native document")]
fn close_and_reopen_saved_document(world: &mut ApplicationWorld) {
    h::save_close_and_reopen(world);
}

#[then("the yellow contour remains visible with the source hidden")]
fn yellow_contour_persists_with_hidden_source(world: &mut ApplicationWorld) {
    assert!(
        !h::solid1_visible(world),
        "expected Solid1 to remain hidden after reopen"
    );
    let geo = h::sketch_geometry(world, "Sketch3");
    assert_eq!(
        geo.lines().len(),
        4,
        "expected 4 cut-edge contour lines after reopen"
    );
    let (depth_mm, _) = h::depth_segment_info(world, "Sketch3");
    assert!(
        (depth_mm - 20.0).abs() < 1e-2,
        "expected 20.000 mm contour depth after reopen, got {depth_mm:.3} mm"
    );
    let states = h::sketch_constraint_states(world, "Sketch3");
    for line in geo.lines() {
        assert_eq!(
            states.get(&line.id),
            Some(&SketchEntityConstraintState::Projected),
            "expected yellow projected state after reopen"
        );
    }
}
