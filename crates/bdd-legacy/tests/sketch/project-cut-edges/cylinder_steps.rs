// SPDX-License-Identifier: GPL-2.0-only
//! Scenarios 01 and 04: cylindrical cut-edge projection, Slice Graphics (F7), and undo/redo.
use super::super::super::ApplicationWorld;
use super::helpers as h;
use crate::work::HeadWork;
use cucumber::{given, then, when};
use oblikovati_model::sketch::{SketchEntityConstraintState, SketchPlane};
use oblikovati_viewport::ViewportPhysicalKey;

#[given("the user draws a 10 mm radius circle in Sketch1 and finishes the sketch")]
fn draw_10mm_circle_and_finish(world: &mut ApplicationWorld) {
    let edit = world
        .app()
        .owner
        .active_sketch_edit()
        .expect("active Sketch1");
    world
        .app()
        .owner
        .document_commands(edit.document)
        .run("Draw 10 mm radius circle", |snapshot, ids| {
            let mut g = snapshot
                .sketches
                .get(edit.sketch)
                .map_err(|e| e.to_string())?
                .geometry()
                .clone();
            let c = ids.allocate_sketch_entity().map_err(|e| e.to_string())?;
            let id = ids.allocate_sketch_entity().map_err(|e| e.to_string())?;
            g.add_defining_point(c, [0.0, 0.0])
                .map_err(|e| e.to_string())?;
            g.add_circle(id, c, 1.0).map_err(|e| e.to_string())?;
            snapshot
                .sketches
                .replace_geometry(edit.sketch, g)
                .map_err(|e| e.to_string())?;
            Ok::<(), String>(())
        })
        .expect("draw 10 mm radius circle");
    world.pump(Vec::new());
    h::finish_sketch(world);
}

#[given("the user extrudes its profile symmetrically 20 mm to create a cylindrical solid")]
fn extrude_cylinder_symmetrically_20mm(world: &mut ApplicationWorld) {
    let doc = h::active_doc(world);
    let sketch1 = h::sketch_id_by_name(world, "Sketch1");
    world
        .app()
        .owner
        .extrude_from_gui(
            doc,
            sketch1,
            0,
            "20 mm",
            oblikovati_gui::GuiExtrudeDirection::Symmetric,
            None,
        )
        .expect("extrude cylindrical solid symmetrically 20 mm");
    world.pump(Vec::new());
}

#[given("the user creates Sketch3 on the original XY plane through the cylinder and edits it")]
fn create_and_edit_sketch3_xy(world: &mut ApplicationWorld) {
    let doc = h::active_doc(world);
    let spec = oblikovati_model::history::DocumentSketchCreation {
        name: "Sketch3".into(),
        placement: oblikovati_model::document_sketch::SketchPlacement::Fixed(SketchPlane::xy()),
        orientation: None,
        project_origin: false,
    };
    let sketch3 = world
        .app()
        .owner
        .document_commands(doc)
        .create_sketch(&spec)
        .expect("create Sketch3");
    world
        .app()
        .owner
        .begin_sketch_edit(doc, sketch3)
        .expect("edit Sketch3");
    world.pump(Vec::new());
    world.remember_edited_sketch(Vec::new());
    h::zoom_all(world);
}

#[given("the cylinder intersects active Sketch3")]
fn cylinder_intersects_sketch3(world: &mut ApplicationWorld) {
    assert!(world.app().owner.active_sketch_edit().is_some());
    assert!(
        h::solid1_visible(world),
        "expected cylindrical solid body in browser"
    );
}

#[given("the user invokes Project Cut Edges in this session and creates the circular intersection")]
fn invoke_cut_edges_circular_in_session(world: &mut ApplicationWorld) {
    h::invoke_project_cut_edges(world);
    let geo = h::sketch_geometry(world, "Sketch3");
    assert_eq!(
        geo.circles().len(),
        1,
        "expected 1 projected cut-edge circle"
    );
}

#[when("the user invoke Project Cut Edges")]
fn when_invoke_project_cut_edges(world: &mut ApplicationWorld) {
    h::invoke_project_cut_edges(world);
}

#[then("a yellow circular intersection appears and the status returns Ready")]
fn yellow_circular_intersection_and_ready(world: &mut ApplicationWorld) {
    let geo = h::sketch_geometry(world, "Sketch3");
    assert_eq!(
        geo.circles().len(),
        1,
        "expected circular cut-edge intersection"
    );
    let circle = &geo.circles()[0];
    assert!(
        (circle.radius - 1.0).abs() < 1e-3,
        "expected 10 mm (1.0 cm) circle radius, got {}",
        circle.radius
    );
    let states = h::sketch_constraint_states(world, "Sketch3");
    assert_eq!(
        states.get(&circle.id),
        Some(&SketchEntityConstraintState::Projected),
        "expected projected (yellow) constraint state on cut-edge circle"
    );
    world.expect_ready();
}

#[then("no body-selection dialog is offered")]
fn no_body_selection_dialog(world: &mut ApplicationWorld) {
    let state = world.state();
    assert!(state.sketch_cut_edges_diagnostic.is_none());
    assert!(state.sketch_project_geometry.is_none());
    assert!(!state.sketch_projection_flyout_open);
}

#[when("the user press F7")]
fn press_f7(world: &mut ApplicationWorld) {
    let before = world.state().view_visibility.slice_graphics_active;
    h::CUT_EDGES_MEM.with(|m| m.borrow_mut().slice_active_before = Some(before));
    world.key(ViewportPhysicalKey::F7, false);
    world.pump(Vec::new());
}

#[then("Slice Graphics changes the section display")]
fn slice_graphics_changes_display(world: &mut ApplicationWorld) {
    let before = h::CUT_EDGES_MEM
        .with(|m| m.borrow().slice_active_before)
        .unwrap_or(false);
    let after = world.state().view_visibility.slice_graphics_active;
    assert_ne!(
        before, after,
        "expected F7 to toggle Slice Graphics state (before={before}, after={after})"
    );
    assert!(after, "expected Slice Graphics to be active after F7");
}

#[then("the yellow intersection boundary is removed")]
fn yellow_intersection_removed(world: &mut ApplicationWorld) {
    let geo = h::sketch_geometry(world, "Sketch3");
    assert!(
        geo.circles().is_empty(),
        "expected circular intersection boundary to be removed after Undo"
    );
}

#[then("the circle and center point reappear")]
fn circle_and_center_reappear(world: &mut ApplicationWorld) {
    let geo = h::sketch_geometry(world, "Sketch3");
    assert_eq!(
        geo.circles().len(),
        1,
        "expected circle to reappear after Redo"
    );
    let circle = &geo.circles()[0];
    assert!(
        geo.point(circle.center).is_ok(),
        "expected circle center point to reappear after Redo"
    );
    let states = h::sketch_constraint_states(world, "Sketch3");
    assert_eq!(
        states.get(&circle.id),
        Some(&SketchEntityConstraintState::Projected)
    );
    assert_eq!(
        states.get(&circle.center),
        Some(&SketchEntityConstraintState::Projected)
    );
}
