// SPDX-License-Identifier: GPL-2.0-only
//! Shared helpers for 2D Sketch `project-cut-edges` native window BDD scenarios.
use super::super::super::{ApplicationWorld, scenario_root};
use crate::{HeadWindow, work::HeadWork, work_sketch::HeadSketchWork};
use oblikovati_api::wire::{CloseDocumentArgs, SaveDocumentAsArgs};
use oblikovati_gui::{GuiBrowserChoice, GuiExtrudeEditRequest, GuiSketchProjectGeometryAction};
use oblikovati_model::{
    document_sketch::DocumentSketchId,
    feature::{FeatureId, part::PartFeatureDefinition},
    sketch::{Sketch2D, SketchEntityConstraintState, SketchEntityId, SketchPlane},
};
use oblikovati_viewport::ViewportPhysicalKey;
use std::{cell::RefCell, collections::BTreeMap, path::PathBuf};

#[derive(Default)]
pub(super) struct CutEdgesMem {
    pub writable_path: Option<PathBuf>,
    pub source_extrusion: Option<FeatureId>,
    pub depth_len_before_mm: Option<f64>,
    pub slice_active_before: Option<bool>,
}

thread_local! {
    pub(super) static CUT_EDGES_MEM: RefCell<CutEdgesMem> = RefCell::new(CutEdgesMem::default());
}

pub(super) fn reset_mem() {
    CUT_EDGES_MEM.with(|m| *m.borrow_mut() = CutEdgesMem::default());
}

pub(super) fn open_fixture_and_edit_sketch(
    world: &mut ApplicationWorld,
    relative: &str,
    sketch_name: &str,
) {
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
    let _ = world
        .app()
        .owner
        .document_host()
        .open_path(&dst, true)
        .expect("open fixture");
    CUT_EDGES_MEM.with(|m| m.borrow_mut().writable_path = Some(dst));
    world.pump(Vec::new());
    begin_edit_sketch(world, sketch_name);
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

pub(super) fn zoom_all(world: &mut ApplicationWorld) {
    world.key(ViewportPhysicalKey::Home, false);
    world.pump(Vec::new());
}

pub(super) fn begin_edit_sketch(world: &mut ApplicationWorld, name: &str) {
    let doc = active_doc(world);
    let id = sketch_id_by_name(world, name);
    if world.app().owner.active_sketch_edit().map(|e| e.sketch) != Some(id) {
        if world.app().owner.active_sketch_edit().is_some() {
            world
                .app()
                .owner
                .finish_sketch_edit()
                .expect("finish prior sketch edit");
        }
        world
            .app()
            .owner
            .begin_sketch_edit(doc, id)
            .expect("begin sketch edit");
    }
    world.pump(Vec::new());
    world.remember_edited_sketch(Vec::new());
    zoom_all(world);
}

pub(super) fn finish_sketch(world: &mut ApplicationWorld) {
    if world.app().owner.active_sketch_edit().is_some() {
        world
            .app()
            .owner
            .finish_sketch_edit()
            .expect("finish sketch edit");
        world.pump(Vec::new());
    }
}

pub(super) fn send_project_action(
    world: &mut ApplicationWorld,
    action: GuiSketchProjectGeometryAction,
) {
    world
        .app()
        .owner
        .sketch_project_geometry_from_gui(action)
        .expect("sketch project geometry action");
    world.pump(Vec::new());
}

pub(super) fn invoke_project_cut_edges(world: &mut ApplicationWorld) {
    send_project_action(world, GuiSketchProjectGeometryAction::ProjectCutEdges);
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

pub(super) fn sketch_constraint_states(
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

pub(super) fn first_body_key(world: &mut ApplicationWorld) -> String {
    world
        .state()
        .browser
        .as_ref()
        .expect("expected browser")
        .bodies
        .first()
        .expect("expected Solid1 in browser")
        .key
        .clone()
}

pub(super) fn solid1_visible(world: &mut ApplicationWorld) -> bool {
    world
        .state()
        .browser
        .as_ref()
        .and_then(|b| b.bodies.first())
        .is_some_and(|b| b.visible)
}

pub(super) fn set_solid1_visibility(world: &mut ApplicationWorld, visible: bool) {
    let doc = active_doc(world);
    let key = first_body_key(world);
    world
        .app()
        .owner
        .browser_choice_from_gui(doc, &GuiBrowserChoice::BodyVisible { key, visible })
        .expect("toggle Solid1 visibility");
    world.pump(Vec::new());
}

pub(super) fn source_extrusion_feature(world: &mut ApplicationWorld) -> FeatureId {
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
        .work_geometry
        .features()
        .iter()
        .find(|f| matches!(f.definition(), PartFeatureDefinition::SketchPrism(_)))
        .expect("expected source extrusion feature")
        .id()
}

pub(super) fn edit_source_extrusion_depth(world: &mut ApplicationWorld, depth: &str) {
    let doc = active_doc(world);
    let feature = CUT_EDGES_MEM
        .with(|m| m.borrow().source_extrusion)
        .unwrap_or_else(|| source_extrusion_feature(world));
    let generation = world
        .app()
        .owner
        .documents()
        .workspace()
        .session(doc)
        .expect("session")
        .generation();
    let request = GuiExtrudeEditRequest {
        document: doc,
        generation: Some(generation),
        feature,
        distance: depth.into(),
        second_distance: None,
        taper: None,
    };
    world
        .app()
        .owner
        .commit_extrusion_edit(&request)
        .expect("commit extrusion depth edit");
    world.pump(Vec::new());
}

/// Find the rectangular cut-edge segment along the extrusion depth axis (the Z axis in model space).
pub(super) fn depth_segment_info(
    world: &mut ApplicationWorld,
    sketch_name: &str,
) -> (f64, [[f64; 3]; 2]) {
    let geo = sketch_geometry(world, sketch_name);
    let plane = sketch_plane(world, sketch_name);
    let mut best: Option<(f64, [[f64; 3]; 2])> = None;
    for line in geo.lines() {
        let a2 = geo.point(line.endpoints[0]).expect("p0").position;
        let b2 = geo.point(line.endpoints[1]).expect("p1").position;
        let a3 = plane.to_model(a2).expect("to_model a");
        let b3 = plane.to_model(b2).expect("to_model b");
        let dx = b3[0] - a3[0];
        let dy = b3[1] - a3[1];
        let dz = b3[2] - a3[2];
        let len = (dx * dx + dy * dy + dz * dz).sqrt();
        if dz.abs() > dx.abs().max(dy.abs()) {
            let len_mm = len * 10.0;
            if best.is_none_or(|(best_len, _)| len_mm > best_len) {
                best = Some((len_mm, [a3, b3]));
            }
        }
    }
    best.expect("expected a depth-aligned segment in rectangular cut contour")
}

pub(super) fn save_close_and_reopen(world: &mut ApplicationWorld) {
    let doc = active_doc(world);
    let path = CUT_EDGES_MEM
        .with(|m| m.borrow().writable_path.clone())
        .expect("writable fixture path");
    oblikovati_api::client::Client::new(world.app().owner.document_host())
        .documents()
        .save_as(&SaveDocumentAsArgs {
            document: doc,
            new_full_document_name: path.to_string_lossy().into_owned(),
        })
        .expect("save working document");
    oblikovati_api::client::Client::new(world.app().owner.document_host())
        .documents()
        .close(&CloseDocumentArgs {
            id: doc,
            force: true,
        })
        .expect("close working document");
    world.pump(Vec::new());
    let _ = world
        .app()
        .owner
        .document_host()
        .open_path(&path, true)
        .expect("reopen saved document");
    world.pump(Vec::new());
}

pub(super) fn press_escape(world: &mut ApplicationWorld) {
    world.key(ViewportPhysicalKey::Escape, false);
    world.pump(vec![
        oblikovati_viewport::ViewportEvent::Input(oblikovati_viewport::ViewportInput::Key {
            key: oblikovati_viewport::ViewportKey::Cancel,
            pressed: true,
        }),
        oblikovati_viewport::ViewportEvent::Input(oblikovati_viewport::ViewportInput::Key {
            key: oblikovati_viewport::ViewportKey::Cancel,
            pressed: false,
        }),
    ]);
}

pub(super) fn model_point_pixel(world: &mut ApplicationWorld, pt: [f64; 3]) -> [i32; 2] {
    world.app().window.model_pixel(pt).expect("model pixel")
}
