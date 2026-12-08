// SPDX-License-Identifier: GPL-2.0-only
//! Shared helpers for 2D Sketch `project-geometry` native window BDD scenarios.
use super::super::super::{ApplicationWorld, diagnostics, scenario_root};
use crate::{HeadWindow, work::HeadWork};
use oblikovati_api::wire::{CloseDocumentArgs, SaveDocumentAsArgs, SetSketchPropertyArgs};
use oblikovati_gui::GuiBrowserChoice;
use oblikovati_model::{
    document_sketch::DocumentSketchId,
    origin_visibility::OriginItem,
    sketch::{Sketch2D, SketchEntityConstraintState, SketchEntityId, SketchPlane},
};
use oblikovati_viewport::ViewportPhysicalKey;
use std::{cell::RefCell, collections::BTreeMap, path::PathBuf};

#[derive(Default)]
pub(super) struct ProjectMem {
    pub writable_path: Option<PathBuf>,
    pub projected_line_id: Option<SketchEntityId>,
    pub projected_line_pos: Option<[[f64; 2]; 2]>,
    pub projected_axis_id: Option<SketchEntityId>,
    pub projected_axis_pos: Option<[[f64; 2]; 2]>,
    pub extra_source_line_id: Option<SketchEntityId>,
    pub solid_edge_id: Option<SketchEntityId>,
    pub solid_vertex_id: Option<SketchEntityId>,
}

thread_local! {
    pub(super) static PROJECT_MEM: RefCell<ProjectMem> = RefCell::new(ProjectMem::default());
}

pub(super) fn reset_mem() {
    PROJECT_MEM.with(|m| *m.borrow_mut() = ProjectMem::default());
}

pub(super) fn open_writable_fixture(world: &mut ApplicationWorld, relative: &str) {
    reset_mem();
    let src = scenario_root().join(relative);
    let file_name = src
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("fixture.opd");
    let dst = world.scratch_folder().join(file_name);
    std::fs::copy(&src, &dst).expect("copy fixture to writable temp path");
    if world.app().owner.active_sketch_edit().is_some() {
        let _ = world.app().owner.finish_sketch_edit();
    }
    let doc = world
        .app()
        .owner
        .document_host()
        .open_path(&dst, true)
        .expect("open writable fixture");
    let _ = doc;
    PROJECT_MEM.with(|m| m.borrow_mut().writable_path = Some(dst));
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

pub(super) fn sketch_geometry(world: &mut ApplicationWorld, name: &str) -> Sketch2D {
    let doc = active_doc(world);
    let id = sketch_id_by_name(world, name);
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
        .get(id)
        .expect("placed sketch")
        .geometry()
        .clone()
}

pub(super) fn sketch_plane(world: &mut ApplicationWorld, name: &str) -> SketchPlane {
    let doc = active_doc(world);
    let id = sketch_id_by_name(world, name);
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
        .expect("sketch plane")
}

pub(super) fn sketch_visible(world: &mut ApplicationWorld, name: &str) -> bool {
    let doc = active_doc(world);
    let id = sketch_id_by_name(world, name);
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
        .get(id)
        .expect("placed sketch")
        .visible()
}

pub(super) fn entity_states(
    world: &mut ApplicationWorld,
    name: &str,
) -> BTreeMap<SketchEntityId, SketchEntityConstraintState> {
    let doc = active_doc(world);
    let id = sketch_id_by_name(world, name);
    let session = world
        .app()
        .owner
        .documents()
        .workspace()
        .session(doc)
        .expect("session");
    session
        .snapshot()
        .sketch_entity_constraint_states(id, None)
        .expect("constraint states")
}

pub(super) fn edit_sketch_by_name(world: &mut ApplicationWorld, name: &str) {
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
        .expect("begin sketch edit");
    world.pump(Vec::new());
    world.remember_edited_sketch(Vec::new());
    zoom_all(world);
}

pub(super) fn finish_active_sketch(world: &mut ApplicationWorld) {
    world
        .app()
        .owner
        .finish_sketch_edit()
        .expect("finish sketch edit");
    world.pump(Vec::new());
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
        .set_property(&SetSketchPropertyArgs {
            sketch_index: index,
            property: "visible".into(),
            value: visible.to_string(),
        })
        .expect("set sketch visibility");
    world.pump(Vec::new());
}

pub(super) fn zoom_all(world: &mut ApplicationWorld) {
    world.key(ViewportPhysicalKey::Home, false);
    world.pump(Vec::new());
}

pub(super) fn start_project_geometry(world: &mut ApplicationWorld) {
    world.click_text("Project Geometry");
    world.pump(Vec::new());
    assert_eq!(
        world.state().sketch_project_geometry,
        Some(oblikovati_gui::GuiSketchProjectGeometryMode::Project),
        "expected Project Geometry tool active"
    );
}

pub(super) fn sketch_point_pixel(
    world: &mut ApplicationWorld,
    plane: SketchPlane,
    pt: [f64; 2],
) -> [i32; 2] {
    world
        .app()
        .window
        .sketch_pixel(plane, pt)
        .expect("sketch pixel")
}

pub(super) fn model_point_pixel(world: &mut ApplicationWorld, pt: [f64; 3]) -> [i32; 2] {
    world.app().window.model_pixel(pt).expect("model pixel")
}

pub(super) fn click_sketch_curve_in(
    world: &mut ApplicationWorld,
    source_sketch: &str,
    pt: [f64; 2],
) {
    let plane = sketch_plane(world, source_sketch);
    let px = sketch_point_pixel(world, plane, pt);
    world.sketch_click(px);
    world.pump(Vec::new());
}

pub(super) fn save_writable_document(world: &mut ApplicationWorld) {
    let path = PROJECT_MEM.with(|m| m.borrow().writable_path.clone().expect("writable path"));
    let doc = active_doc(world);
    oblikovati_api::client::Client::new(world.app().owner.document_host())
        .documents()
        .save_as(&SaveDocumentAsArgs {
            document: doc,
            new_full_document_name: path.to_string_lossy().into_owned(),
        })
        .expect("save writable document");
    world.pump(Vec::new());
}

pub(super) fn close_and_reopen_writable_document(world: &mut ApplicationWorld) {
    let doc = active_doc(world);
    oblikovati_api::client::Client::new(world.app().owner.document_host())
        .documents()
        .close(&CloseDocumentArgs {
            id: doc,
            force: true,
        })
        .expect("close document");
    world.pump(Vec::new());
    let path = PROJECT_MEM.with(|m| m.borrow().writable_path.clone().expect("writable path"));
    let _ = world
        .app()
        .owner
        .document_host()
        .open_path(&path, true)
        .expect("reopen writable document");
    world.pump(Vec::new());
}

pub(super) fn set_origin_item_visibility(
    world: &mut ApplicationWorld,
    item: OriginItem,
    visible: bool,
) {
    let doc = active_doc(world);
    world
        .app()
        .owner
        .browser_choice_from_gui(doc, &GuiBrowserChoice::OriginVisible { item, visible })
        .expect("toggle origin item visibility");
    world.pump(Vec::new());
}

pub(super) fn set_solid1_visibility(world: &mut ApplicationWorld, visible: bool) {
    let doc = active_doc(world);
    let key = world
        .state()
        .browser
        .as_ref()
        .and_then(|b| b.bodies.first())
        .map(|b| b.key.clone())
        .expect("expected Solid1 in browser");
    world
        .app()
        .owner
        .browser_choice_from_gui(doc, &GuiBrowserChoice::BodyVisible { key, visible })
        .expect("toggle Solid1 visibility");
    world.pump(Vec::new());
}

pub(super) fn open_measure(world: &mut ApplicationWorld) {
    world.right_click([900, 500]);
    world.pump(Vec::new());
    let pos = diagnostics::pointer_pixels(world.run("Measure").center());
    world.click(pos);
    world.pump(Vec::new());
}

pub(super) fn projected_line_midpoint(world: &mut ApplicationWorld, sketch_name: &str) -> [f64; 2] {
    let g = sketch_geometry(world, sketch_name);
    let line = g.lines().first().expect("expected projected line");
    let a = g.point(line.endpoints[0]).expect("p0").position;
    let b = g.point(line.endpoints[1]).expect("p1").position;
    [(a[0] + b[0]) * 0.5, (a[1] + b[1]) * 0.5]
}

pub(super) fn project_arc_and_line_into_sketch3(world: &mut ApplicationWorld) {
    let src = sketch_geometry(world, "Sketch2");
    let arc = src.arcs().first().copied().expect("Sketch2 arc");
    let c = src.point(arc.center).expect("arc center").position;
    let a = src.point(arc.start).expect("arc start").position;
    let r = (a[0] - c[0]).hypot(a[1] - c[1]);
    let arc_pick = [c[0], c[1] + r];
    let line = src.lines().first().copied().expect("Sketch2 line");
    let p0 = src.point(line.endpoints[0]).expect("line p0").position;
    let p1 = src.point(line.endpoints[1]).expect("line p1").position;
    let line_pick = [(p0[0] + p1[0]) * 0.5, (p0[1] + p1[1]) * 0.5];
    start_project_geometry(world);
    click_sketch_curve_in(world, "Sketch2", arc_pick);
    click_sketch_curve_in(world, "Sketch2", line_pick);
    world.escape();
    world.pump(Vec::new());
    let dst = sketch_geometry(world, "Sketch3");
    if let Some(pl) = dst.lines().first() {
        let lp0 = dst.point(pl.endpoints[0]).expect("lp0").position;
        let lp1 = dst.point(pl.endpoints[1]).expect("lp1").position;
        PROJECT_MEM.with(|m| {
            let mut mem = m.borrow_mut();
            mem.projected_line_id = Some(pl.id);
            mem.projected_line_pos = Some([lp0, lp1]);
        });
    }
}
