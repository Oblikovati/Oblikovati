// SPDX-License-Identifier: GPL-2.0-only
//! Shared helpers for 2D Sketch `edit-coordinate-system` native window BDD scenarios.
use super::super::super::{ApplicationWorld, diagnostics, scenario_root};
use crate::HeadWindow;
use oblikovati_gui::GuiSketchCoordView;
use oblikovati_model::{
    document_sketch::DocumentSketchId,
    sketch::{SketchEntityId, SketchPlane},
};
use std::cell::RefCell;

pub(super) const FIXTURE_REL: &str = "fixtures/cad/edit-coordinate-system/starting-solid.opd";

#[derive(Default)]
pub(super) struct CoordMem {
    pub initial_plane: Option<SketchPlane>,
    pub initial_corner_world: Option<[f64; 3]>,
    pub initial_solid_center: Option<[f64; 3]>,
    pub initial_slot_line_world: Option<[[f64; 3]; 2]>,
    pub relocated_corner_world: Option<[f64; 3]>,
    pub rotated_slot_line_world: Option<[[f64; 3]; 2]>,
}

thread_local! {
    pub(super) static COORD_MEM: RefCell<CoordMem> = RefCell::new(CoordMem::default());
}

pub(super) fn reset_mem() {
    COORD_MEM.with(|m| *m.borrow_mut() = CoordMem::default());
}

pub(super) fn open_starting_solid(world: &mut ApplicationWorld, editing_sketch3: bool) {
    reset_mem();
    let src = scenario_root().join(FIXTURE_REL);
    let raw = std::fs::read_to_string(&src).expect("read starting-solid.opd");
    let normalized = normalize_starting_solid_yaml(&raw);
    let dst = world.scratch_folder().join("starting-solid.opd");
    std::fs::write(&dst, normalized).expect("write disposable starting-solid.opd");
    if world.app().owner.active_sketch_edit().is_some() {
        let _ = world.app().owner.finish_sketch_edit();
    }
    world
        .app()
        .owner
        .document_host()
        .open_path(&dst, true)
        .expect("open starting-solid.opd");
    world.pump(Vec::new());
    set_right_view(world);
    record_baseline(world);
    if editing_sketch3 {
        open_sketch3_browser_context_menu(world);
        world.click_text("Edit Sketch");
        world.pump(Vec::new());
    }
}

/// Align Work Plane1 of the disposable copy to X=(0,1,0), Y=(0,0,1) while keeping
/// Sketch1's extruded cylinder and Sketch3's tracked circle at global (0, 30, 5) mm
/// and Sketch3's rectangle & slot upright in RIGHT view.
fn normalize_starting_solid_yaml(raw: &str) -> String {
    let mut out = raw.replace(
        "              x_axis:\n              - 0.0\n              - 0.0\n              - 1.0\n              y_axis:\n              - 0.0\n              - -1.0\n              - 0.0",
        "              x_axis:\n              - 0.0\n              - 1.0\n              - 0.0\n              y_axis:\n              - 0.0\n              - 0.0\n              - 1.0",
    );
    // Sketch1 & Sketch3 circle centers: (0.5, -3.0) in old frame == (3.0, 0.5) in new frame => global (0, 30, 5) mm.
    out = out.replace(
        "            position:\n            - 0.5\n            - -3.0",
        "            position:\n            - 3.0\n            - 0.5",
    );
    // Keep slot upright along local X (+Y in RIGHT view) by swapping its (u, v) coordinates
    // and changing its two line_vertical constraints to line_horizontal.
    out = out.replace(
        "            position:\n            - 4.0\n            - 1.2999999999999996",
        "            position:\n            - 1.3\n            - -4.0",
    );
    out = out.replace(
        "            position:\n            - 3.7\n            - 1.3",
        "            position:\n            - 1.3\n            - -3.7",
    );
    out = out.replace(
        "            position:\n            - 4.3\n            - 1.3",
        "            position:\n            - 1.3\n            - -4.3",
    );
    out = out.replace(
        "            position:\n            - 4.3\n            - 2.7",
        "            position:\n            - 2.7\n            - -4.3",
    );
    out = out.replace(
        "            position:\n            - 4.0\n            - 2.6999999999999997",
        "            position:\n            - 2.7\n            - -4.0",
    );
    out = out.replace(
        "            position:\n            - 3.7\n            - 2.7",
        "            position:\n            - 2.7\n            - -3.7",
    );
    out = out.replace("relation: !line_vertical", "relation: !line_horizontal");
    out
}

pub(super) fn set_right_view(world: &mut ApplicationWorld) {
    let mut cam = HeadWindow::view_camera(&world.app().window.native).expect("camera");
    cam.eye = [25.0, 1.5, 0.0];
    cam.target = [0.0, 1.5, 0.0];
    cam.up = [0.0, 1.0, 0.0];
    cam.scale = 12.0;
    cam.perspective = false;
    HeadWindow::set_view_camera(&mut world.app().window.native, cam).expect("set RIGHT camera");
    world.pump(Vec::new());
}

pub(super) fn active_doc(world: &mut ApplicationWorld) -> u64 {
    world
        .app()
        .owner
        .active_sketch_edit()
        .map(|e| e.document)
        .or_else(|| world.app().owner.documents().workspace().active_document())
        .expect("active document")
}

pub(super) fn sketch_id_by_name(world: &mut ApplicationWorld, name: &str) -> DocumentSketchId {
    let doc = active_doc(world);
    let session = world
        .app()
        .owner
        .documents()
        .workspace()
        .session(doc)
        .expect("session");
    session
        .snapshot()
        .sketches
        .sketches()
        .iter()
        .find(|s| s.name() == name)
        .unwrap_or_else(|| panic!("expected sketch named {name:?}"))
        .id()
}

pub(super) fn sketch3_plane(world: &mut ApplicationWorld) -> SketchPlane {
    let id = sketch_id_by_name(world, "Sketch3");
    if let Some(scene) = world.app().window.native.sketch_scene.as_ref()
        && let Some(display) = scene.sketches.iter().find(|s| s.sketch == id)
    {
        return display.plane;
    }
    let doc = active_doc(world);
    let session = world
        .app()
        .owner
        .documents()
        .workspace()
        .session(doc)
        .expect("session");
    session
        .snapshot()
        .resolve_sketch_plane(id)
        .expect("resolve Sketch3 plane")
}

pub(super) fn sketch3_point_world(world: &mut ApplicationWorld, id: SketchEntityId) -> [f64; 3] {
    let plane = sketch3_plane(world);
    let doc = active_doc(world);
    let sketch_id = sketch_id_by_name(world, "Sketch3");
    let session = world
        .app()
        .owner
        .documents()
        .workspace()
        .session(doc)
        .expect("session");
    let point = session
        .snapshot()
        .sketches
        .get(sketch_id)
        .expect("Sketch3")
        .geometry()
        .point(id)
        .expect("point");
    plane.to_model(point.position).expect("to_model")
}

pub(super) fn sketch3_rectangle_corner_world(world: &mut ApplicationWorld) -> [f64; 3] {
    // Point 6 is the (0, 0) corner of the rectangle in starting-solid.opd.
    sketch3_point_world(world, SketchEntityId(6))
}

pub(super) fn sketch3_slot_line_world(world: &mut ApplicationWorld) -> [[f64; 3]; 2] {
    // Points 18 and 19 are the endpoints of straight slot line 20.
    [
        sketch3_point_world(world, SketchEntityId(18)),
        sketch3_point_world(world, SketchEntityId(19)),
    ]
}

pub(super) fn solid_circular_face_center(world: &mut ApplicationWorld) -> [f64; 3] {
    // Front circular face of Extrusion1: Sketch1 circle center translated by 0.5 cm along Sketch1 normal.
    let doc = active_doc(world);
    let sketch1 = sketch_id_by_name(world, "Sketch1");
    let session = world
        .app()
        .owner
        .documents()
        .workspace()
        .session(doc)
        .expect("session");
    let snapshot = session.snapshot();
    let plane = snapshot
        .resolve_sketch_plane(sketch1)
        .expect("Sketch1 plane");
    let placed = snapshot.sketches.get(sketch1).expect("Sketch1");
    let circle = placed.geometry().circles()[0];
    let center_2d = placed
        .geometry()
        .point(circle.center)
        .expect("Sketch1 circle center")
        .position;
    let base = plane.to_model(center_2d).expect("Sketch1 center 3D");
    let normal = plane.normal();
    [
        base[0] + 0.5 * normal[0],
        base[1] + 0.5 * normal[1],
        base[2] + 0.5 * normal[2],
    ]
}

pub(super) fn record_baseline(world: &mut ApplicationWorld) {
    let plane = sketch3_plane(world);
    let corner = sketch3_rectangle_corner_world(world);
    let solid = solid_circular_face_center(world);
    let slot = sketch3_slot_line_world(world);
    COORD_MEM.with(|m| {
        let mut m = m.borrow_mut();
        m.initial_plane = Some(plane);
        m.initial_corner_world = Some(corner);
        m.initial_solid_center = Some(solid);
        m.initial_slot_line_world = Some(slot);
    });
}

pub(super) fn active_coord_view(world: &mut ApplicationWorld) -> Option<GuiSketchCoordView> {
    world.state().sketch_coordinate_system.active
}

pub(super) fn open_sketch3_browser_context_menu(world: &mut ApplicationWorld) {
    let row = world.run("Sketch3").center();
    world.right_click(diagnostics::pointer_pixels(row));
    world.pump(Vec::new());
}

pub(super) fn invoke_edit_coordinate_system_from_browser(world: &mut ApplicationWorld) {
    open_sketch3_browser_context_menu(world);
    world.click_text("Edit Coordinate System");
    world.pump(Vec::new());
}

pub(super) fn open_canvas_context_menu(world: &mut ApplicationWorld) {
    let [left, _, _, bottom] = world.viewport_bounds();
    world.right_click([left as i32 + 80, bottom as i32 - 80]);
    world.pump(Vec::new());
}

pub(super) fn click_canvas_menu_item(world: &mut ApplicationWorld, label: &str) {
    open_canvas_context_menu(world);
    world.click_text(label);
    world.pump(Vec::new());
}

pub(super) fn click_model_point(world: &mut ApplicationWorld, point: [f64; 3]) {
    let pixel = HeadWindow::model_pixel(&world.app().window.native, point).expect("model_pixel");
    world.click(pixel);
    world.pump(Vec::new());
}

pub(super) fn click_triad_origin(world: &mut ApplicationWorld) {
    let view = active_coord_view(world).expect("active Edit Coordinate System view");
    click_model_point(world, view.origin_world);
}

pub(super) fn click_triad_x_arrow(world: &mut ApplicationWorld) {
    let view = active_coord_view(world).expect("active Edit Coordinate System view");
    let mid = [
        0.5 * (view.origin_world[0] + view.x_tip_world[0]),
        0.5 * (view.origin_world[1] + view.x_tip_world[1]),
        0.5 * (view.origin_world[2] + view.x_tip_world[2]),
    ];
    click_model_point(world, mid);
}

pub(super) fn click_triad_y_arrow(world: &mut ApplicationWorld) {
    let view = active_coord_view(world).expect("active Edit Coordinate System view");
    let mid = [
        0.5 * (view.origin_world[0] + view.y_tip_world[0]),
        0.5 * (view.origin_world[1] + view.y_tip_world[1]),
        0.5 * (view.origin_world[2] + view.y_tip_world[2]),
    ];
    click_model_point(world, mid);
}

pub(super) fn click_solid_circular_edge(world: &mut ApplicationWorld) {
    // Point on the front circular edge of Extrusion1: center (0.5, 3.0, 0.5), radius 1.0 cm in YZ plane.
    let center = solid_circular_face_center(world);
    let edge_point = [center[0], center[1] + 1.0, center[2]];
    click_model_point(world, edge_point);
}

pub(super) fn expand_origin_and_click_axis(world: &mut ApplicationWorld, axis_label: &str) {
    if !world.text().contains(axis_label) {
        let origin_row = world.run("Origin").center();
        world.right_click(diagnostics::pointer_pixels(origin_row));
        world.pump(Vec::new());
        world.click_text("Expand All Children");
        world.pump(Vec::new());
    }
    world.click_text(axis_label);
    world.pump(Vec::new());
}

pub(super) fn assert_vec3_near(actual: [f64; 3], expected: [f64; 3], tol: f64, label: &str) {
    let dist = (actual[0] - expected[0])
        .hypot(actual[1] - expected[1])
        .hypot(actual[2] - expected[2]);
    assert!(
        dist <= tol,
        "{label}: expected {expected:?}, got {actual:?} (dist {dist:.6} > {tol})"
    );
}
