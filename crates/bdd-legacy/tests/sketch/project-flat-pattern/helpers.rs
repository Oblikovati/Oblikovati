// SPDX-License-Identifier: GPL-2.0-only
//! Shared setup, camera, picking, and assertion helpers for 2D Sketch `project-flat-pattern`.
use super::super::super::ApplicationWorld;
use crate::{HeadWindow, work_sketch::HeadSketchWork};
use oblikovati_api::{client::Client, wire::CreateWorkPlaneArgs};
use oblikovati_gui::{GuiSketchProjectGeometryAction, GuiSketchProjectGeometryMode};
use oblikovati_model::{
    document_sketch::{DocumentSketchId, SketchPlacement, SketchProjectionSource},
    feature::{
        sketch_prism::{SketchDirectedCurve, SketchPrismDefinition, SketchPrismSelection},
        work_geometry::DatumLength,
    },
    history::DocumentSketchCreation,
    sketch::{SketchEntityConstraintState, SketchEntityId},
};
use oblikovati_viewport::ViewportCamera;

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

pub(super) fn edit_sketch_by_name(world: &mut ApplicationWorld, name: &str) {
    let doc = active_doc(world);
    let id = sketch_id_by_name(world, name);
    if world
        .app()
        .owner
        .active_sketch_edit()
        .is_none_or(|edit| edit.document != doc || edit.sketch != id)
    {
        if world.app().owner.active_sketch_edit().is_some() {
            let _ = world.app().owner.finish_sketch_edit();
        }
        world
            .app()
            .owner
            .begin_sketch_edit(doc, id)
            .expect("enter sketch edit");
    }
    world.pump(Vec::new());
    world.pump(Vec::new());
}

pub(super) fn create_sheet_metal_base_120x80(world: &mut ApplicationWorld) {
    let doc = active_doc(world);
    let (sketch_id, outer) = {
        let session = world
            .app()
            .owner
            .documents()
            .workspace()
            .session(doc)
            .expect("session");
        let sketch = &session.snapshot().sketches.sketches()[0];
        let outer: Vec<_> = sketch
            .geometry()
            .lines()
            .iter()
            .map(|line| SketchDirectedCurve {
                curve: line.id,
                reversed: false,
            })
            .collect();
        (sketch.id(), outer)
    };
    let definition = SketchPrismDefinition::new(
        sketch_id,
        SketchPrismSelection {
            outer,
            holes: Vec::new(),
        },
        [
            DatumLength::Constant(0.0),
            DatumLength::Constant(0.0),
            DatumLength::Constant(0.1),
        ],
    )
    .expect("valid 1 mm base prism definition");
    world
        .app()
        .owner
        .document_commands(doc)
        .create_sketch_prism("Face1", definition)
        .expect("create 1 mm sheet-metal base");
    world.pump(Vec::new());
}

pub(super) fn create_30mm_flange(world: &mut ApplicationWorld) {
    let doc = active_doc(world);
    let wp_reply = Client::new(world.app().owner.document_host())
        .work_planes()
        .create(&CreateWorkPlaneArgs {
            kind: "fixed-frame".into(),
            origin: Some(vec![0.0, 0.0, 0.0]),
            x_axis: Some(vec![1.0, 0.0, 0.0]),
            y_axis: Some(vec![0.0, 0.0, 1.0]),
            ..Default::default()
        })
        .expect("create flange work plane");
    let wp = world
        .app()
        .owner
        .documents()
        .workspace()
        .session(doc)
        .expect("session")
        .snapshot()
        .work_geometry
        .features()
        .iter()
        .find(|f| f.name() == wp_reply.name)
        .expect("flange work plane")
        .id();
    let flange_sketch = world
        .app()
        .owner
        .document_commands(doc)
        .create_sketch(&DocumentSketchCreation {
            name: "FlangeSketch".into(),
            placement: SketchPlacement::WorkPlane(wp),
            orientation: None,
            project_origin: false,
        })
        .expect("create FlangeSketch");
    let line_ids = add_closed_rect(world, doc, flange_sketch, [0.0, 0.1], [12.0, 3.1]);
    let outer = line_ids
        .into_iter()
        .map(|curve| SketchDirectedCurve {
            curve,
            reversed: false,
        })
        .collect();
    let definition = SketchPrismDefinition::new(
        flange_sketch,
        SketchPrismSelection {
            outer,
            holes: Vec::new(),
        },
        [
            DatumLength::Constant(0.0),
            DatumLength::Constant(0.0),
            DatumLength::Constant(0.1),
        ],
    )
    .expect("valid flange prism definition");
    world
        .app()
        .owner
        .document_commands(doc)
        .create_sketch_prism("Flange1", definition)
        .expect("create 30 mm flange");
    world.pump(Vec::new());
}

fn add_closed_rect(
    world: &mut ApplicationWorld,
    doc: u64,
    sketch: DocumentSketchId,
    min: [f64; 2],
    max: [f64; 2],
) -> Vec<SketchEntityId> {
    world
        .app()
        .owner
        .document_commands(doc)
        .run("Add flange rectangle", |snapshot, ids| {
            let mut geo = snapshot
                .sketches
                .get(sketch)
                .map_err(|e| e.to_string())?
                .geometry()
                .clone();
            let corners = [min, [max[0], min[1]], max, [min[0], max[1]]];
            let mut pts = Vec::with_capacity(4);
            for pos in corners {
                let pid = ids.allocate_sketch_entity().map_err(|e| e.to_string())?;
                geo.add_defining_point(pid, pos)
                    .map_err(|e| e.to_string())?;
                pts.push(pid);
            }
            let mut lines = Vec::with_capacity(4);
            for i in 0..4 {
                let lid = ids.allocate_sketch_entity().map_err(|e| e.to_string())?;
                geo.add_line(lid, [pts[i], pts[(i + 1) % 4]])
                    .map_err(|e| e.to_string())?;
                lines.push(lid);
            }
            snapshot
                .sketches
                .replace_geometry(sketch, geo)
                .map_err(|e| e.to_string())?;
            Ok::<_, String>(lines)
        })
        .expect("add closed rect")
}

pub(super) fn create_projection_sketch_and_flat_pattern(world: &mut ApplicationWorld) {
    let doc = active_doc(world);
    let wp_reply = Client::new(world.app().owner.document_host())
        .work_planes()
        .create(&CreateWorkPlaneArgs {
            kind: "fixed-frame".into(),
            origin: Some(vec![0.0, 0.0, 0.1]),
            x_axis: Some(vec![1.0, 0.0, 0.0]),
            y_axis: Some(vec![0.0, 1.0, 0.0]),
            ..Default::default()
        })
        .expect("create base face work plane");
    let wp = world
        .app()
        .owner
        .documents()
        .workspace()
        .session(doc)
        .expect("session")
        .snapshot()
        .work_geometry
        .features()
        .iter()
        .find(|f| f.name() == wp_reply.name)
        .expect("base face work plane")
        .id();
    world
        .app()
        .owner
        .document_commands(doc)
        .create_sketch(&DocumentSketchCreation {
            name: "Projection Sketch".into(),
            placement: SketchPlacement::WorkPlane(wp),
            orientation: None,
            project_origin: false,
        })
        .expect("create Projection Sketch");
    world.pump(Vec::new());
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

pub(super) fn invoke_project_flat_pattern(world: &mut ApplicationWorld) {
    send_project_action(world, GuiSketchProjectGeometryAction::OpenProjectionFlyout);
    send_project_action(world, GuiSketchProjectGeometryAction::ProjectFlatPattern);
    assert_eq!(
        world.state().sketch_project_geometry,
        Some(GuiSketchProjectGeometryMode::ProjectFlatPattern),
        "expected Project Flat Pattern tool to be active"
    );
}

pub(super) fn choose_done_from_context_menu(world: &mut ApplicationWorld) {
    send_project_action(world, GuiSketchProjectGeometryAction::ConfirmOk);
    assert!(
        world.state().sketch_project_geometry.is_none(),
        "expected Project Flat Pattern tool to finish after Done"
    );
}

pub(super) fn set_base_face_view(world: &mut ApplicationWorld) {
    world
        .app()
        .window
        .native
        .view
        .set_camera(ViewportCamera {
            eye: [6.0, 4.0, 22.0],
            target: [6.0, 4.0, 0.1],
            up: [0.0, 1.0, 0.0],
            scale: 16.0,
            near: 0.1,
            far: 200.0,
            perspective: false,
        })
        .expect("set base face camera");
    world.pump(Vec::new());
}

pub(super) fn set_back_flange_view(world: &mut ApplicationWorld) {
    world
        .app()
        .window
        .native
        .view
        .set_camera(ViewportCamera {
            eye: [6.0, -18.0, -8.0],
            target: [6.0, 0.0, 1.5],
            up: [0.0, 0.0, 1.0],
            scale: 16.0,
            near: 0.1,
            far: 200.0,
            perspective: false,
        })
        .expect("set BACK flange camera");
    world.pump(Vec::new());
}

pub(super) fn set_top_overview(world: &mut ApplicationWorld) {
    world
        .app()
        .window
        .native
        .view
        .set_camera(ViewportCamera {
            eye: [6.0, 2.5, 24.0],
            target: [6.0, 2.5, 0.1],
            up: [0.0, 1.0, 0.0],
            scale: 18.0,
            near: 0.1,
            far: 200.0,
            perspective: false,
        })
        .expect("set TOP overview camera");
    world.pump(Vec::new());
}

pub(super) fn click_model_point(world: &mut ApplicationWorld, model_pt: [f64; 3]) {
    let pixel = world
        .app()
        .window
        .model_pixel(model_pt)
        .expect("project 3D model point to pixel");
    click_pixel(world, pixel);
}

pub(super) fn click_pixel(world: &mut ApplicationWorld, pixel: [i32; 2]) {
    world.focus_click(pixel);
    world.pump(Vec::new());
}

pub(super) fn click_empty_canvas(world: &mut ApplicationWorld) {
    click_pixel(world, [20, 20]);
}

pub(super) fn flat_pattern_projected_segments(
    world: &mut ApplicationWorld,
    sketch_name: &str,
) -> Vec<([[f64; 2]; 2], SketchEntityConstraintState)> {
    let doc = active_doc(world);
    let id = sketch_id_by_name(world, sketch_name);
    let session = world
        .app()
        .owner
        .documents()
        .workspace()
        .session(doc)
        .expect("session");
    let snapshot = session.snapshot();
    let placed = snapshot.sketches.get(id).expect("sketch");
    let states = snapshot
        .sketch_entity_constraint_states(id, Default::default())
        .expect("constraint states");
    let mut out = Vec::new();
    for proj in placed.geometry_projections() {
        if !matches!(proj.source, SketchProjectionSource::FlatPatternFace { .. }) {
            continue;
        }
        if let Ok(line) = placed.geometry().line(proj.entity) {
            let a = placed
                .geometry()
                .point(line.endpoints[0])
                .expect("start point")
                .position;
            let b = placed
                .geometry()
                .point(line.endpoints[1])
                .expect("end point")
                .position;
            let state = states
                .get(&proj.entity)
                .copied()
                .unwrap_or(SketchEntityConstraintState::UnderConstrained);
            out.push(([a, b], state));
        }
    }
    out
}

pub(super) fn has_base_contour(segments: &[([[f64; 2]; 2], SketchEntityConstraintState)]) -> bool {
    let in_base: Vec<_> = segments
        .iter()
        .filter(|([a, b], state)| {
            *state == SketchEntityConstraintState::Projected
                && a[1] >= -0.05
                && b[1] >= -0.05
                && a[1] <= 8.05
                && b[1] <= 8.05
        })
        .collect();
    in_base.len() >= 4
}

pub(super) fn has_flange_extension(
    segments: &[([[f64; 2]; 2], SketchEntityConstraintState)],
) -> bool {
    let in_flange: Vec<_> = segments
        .iter()
        .filter(|([a, b], state)| {
            *state == SketchEntityConstraintState::Projected && (a[1] < -0.5 || b[1] < -0.5)
        })
        .collect();
    !in_flange.is_empty()
}
