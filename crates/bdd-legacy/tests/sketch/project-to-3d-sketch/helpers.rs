// SPDX-License-Identifier: GPL-2.0-only
//! Helpers for `features/sketch/project-to-3d-sketch` native BDD steps.
use super::super::super::{ApplicationWorld, diagnostics};
use crate::{HeadWindow, work::HeadWork, work_sketch::HeadSketchWork};
use oblikovati_gui::{
    GuiBrowserChoice, GuiInspectAction, GuiProjectTo3dTarget, GuiSketchProjectGeometryAction,
    GuiSketchProjectGeometryMode, GuiSpatialSketchAction, PROJECT_TO_3D_DIALOG_TITLE,
};
use oblikovati_model::document_sketch::DocumentSketchId;
use oblikovati_viewport::{ViewportEvent, ViewportInput, ViewportKey};

/// Point on the top planar circular face of the 30 mm cylinder (centered at (5, 6.2) mm, Z = -9.617 mm).
pub(super) const TARGET_FACE_POINT_CM: [f64; 3] = [0.5, 0.62, -0.9617];
/// Point on the outer projected circle (diameter 8 mm => radius 0.4 cm).
pub(super) const OUTER_CIRCLE_POINT_CM: [f64; 3] = [0.9, 0.62, -0.9617];
/// Point on the inner projected circle (diameter 4 mm => radius 0.2 cm).
pub(super) const INNER_CIRCLE_POINT_CM: [f64; 3] = [0.7, 0.62, -0.9617];

pub(super) fn active_doc(world: &mut ApplicationWorld) -> u64 {
    world.state().document.expect("expected an active document")
}

pub(super) fn sketch_id_by_name(world: &mut ApplicationWorld, name: &str) -> DocumentSketchId {
    world
        .state()
        .browser
        .as_ref()
        .expect("expected model browser")
        .sketches
        .iter()
        .find(|row| row.name == name)
        .unwrap_or_else(|| panic!("expected sketch `{name}` in browser"))
        .id
}

pub(super) fn edit_planar_sketch(world: &mut ApplicationWorld, name: &str) {
    if world.app().owner.active_sketch_edit().is_some() {
        let _ = world.app().owner.finish_sketch_edit();
        world.pump(Vec::new());
    }
    let doc = active_doc(world);
    let id = sketch_id_by_name(world, name);
    world
        .app()
        .owner
        .begin_sketch_edit(doc, id)
        .unwrap_or_else(|e| panic!("edit {name}: {e}"));
    world.pump(Vec::new());
    world.pump(Vec::new());
}

pub(super) fn finish_planar_sketch(world: &mut ApplicationWorld) {
    world
        .app()
        .owner
        .finish_sketch_edit()
        .expect("finish active 2D sketch");
    world.pump(Vec::new());
    world.pump(Vec::new());
}

pub(super) fn open_project_to_3d(world: &mut ApplicationWorld) {
    world
        .app()
        .owner
        .sketch_project_geometry_from_gui(GuiSketchProjectGeometryAction::OpenProjectionFlyout)
        .expect("open projection flyout");
    world.pump(Vec::new());
    world.click_text("Project to 3D Sketch");
    world.pump(Vec::new());
    world.pump(Vec::new());
    assert!(
        diagnostics::window_geometry(PROJECT_TO_3D_DIALOG_TITLE).is_some(),
        "expected Project to 3D Sketch dialog to be visible"
    );
    assert!(
        matches!(
            world.state().sketch_project_geometry,
            Some(GuiSketchProjectGeometryMode::ProjectTo3d(_))
        ),
        "expected ProjectTo3d tool mode"
    );
}

pub(super) fn click_dialog_button(world: &mut ApplicationWorld, label: &str) {
    let center = world
        .run_in_window(PROJECT_TO_3D_DIALOG_TITLE, label)
        .center();
    world.click(diagnostics::pointer_pixels(center));
    world.pump(Vec::new());
    world.pump(Vec::new());
}

pub(super) fn click_viewport(world: &mut ApplicationWorld, position: [i32; 2]) {
    world.click(position);
    world.pump(Vec::new());
}

pub(super) fn click_model_point(world: &mut ApplicationWorld, point_cm: [f64; 3]) {
    let pixel = world
        .app()
        .window
        .model_pixel(point_cm)
        .unwrap_or_else(|e| panic!("expected model pixel for {point_cm:?}: {e}"));
    click_viewport(world, pixel);
}

pub(super) fn select_target_face(world: &mut ApplicationWorld) {
    click_model_point(world, TARGET_FACE_POINT_CM);
    assert!(
        matches!(
            world.state().sketch_project_geometry,
            Some(GuiSketchProjectGeometryMode::ProjectTo3d(status))
                if status.target == GuiProjectTo3dTarget::Face { count: 1 }
        ),
        "expected target circular face selected, got {:?}",
        world.state().sketch_project_geometry
    );
}

pub(super) fn project_sketch3_and_finish(world: &mut ApplicationWorld) {
    edit_planar_sketch(world, "Sketch3");
    open_project_to_3d(world);
    select_target_face(world);
    click_dialog_button(world, "OK");
    finish_planar_sketch(world);
}

pub(super) fn set_sketch_visibility(world: &mut ApplicationWorld, name: &str, visible: bool) {
    let doc = active_doc(world);
    let index = {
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
            .position(|s| s.name() == name)
            .unwrap_or_else(|| panic!("expected sketch {name:?}")) as i64
    };
    oblikovati_api::client::Client::new(world.app().owner.document_host())
        .sketch()
        .set_property(&oblikovati_api::wire::SetSketchPropertyArgs {
            sketch_index: index,
            property: "visible".into(),
            value: visible.to_string(),
        })
        .expect("set sketch visibility");
    world.pump(Vec::new());
}

pub(super) fn set_solid1_visibility(world: &mut ApplicationWorld, visible: bool) {
    let doc = active_doc(world);
    let key = world
        .state()
        .browser
        .as_ref()
        .expect("expected browser")
        .bodies
        .first()
        .expect("expected Solid1 in browser")
        .key
        .clone();
    world
        .app()
        .owner
        .browser_choice_from_gui(doc, &GuiBrowserChoice::BodyVisible { key, visible })
        .expect("toggle Solid1 visibility");
    world.pump(Vec::new());
}

pub(super) fn edit_spatial_sketch(world: &mut ApplicationWorld, name: &str) {
    let id = sketch_id_by_name(world, name);
    world
        .app()
        .owner
        .spatial_sketch_from_gui(GuiSpatialSketchAction::Edit(id))
        .unwrap_or_else(|e| panic!("edit {name}: {e}"));
    world.pump(Vec::new());
    world.pump(Vec::new());
}

pub(super) fn has_projection_child(world: &mut ApplicationWorld, label: &str) -> bool {
    world
        .state()
        .browser
        .as_ref()
        .is_some_and(|b| b.projected_2d_sketches.iter().any(|row| row.label == label))
}

pub(super) fn spatial_circle_count(world: &mut ApplicationWorld, sketch_name: &str) -> usize {
    let doc = active_doc(world);
    let id = sketch_id_by_name(world, sketch_name);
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
        .spatial(id)
        .map_or(0, |s| s.circles().len())
}

pub(super) fn start_part_measure(world: &mut ApplicationWorld) {
    world
        .app()
        .owner
        .inspect_from_gui(GuiInspectAction::StartMeasure)
        .expect("start Measure");
    world.pump(Vec::new());
}

pub(super) fn send_undo(world: &mut ApplicationWorld) {
    world.pump(vec![ViewportEvent::Input(ViewportInput::Key {
        key: ViewportKey::Undo,
        pressed: true,
    })]);
    world.pump(Vec::new());
}
