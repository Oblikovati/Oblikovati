// SPDX-License-Identifier: GPL-2.0-only
//! Sheet-metal and solid-face projection setup helpers for `region-properties` BDD scenarios.
use super::super::super::ApplicationWorld;
use super::helpers as h;
use oblikovati_api::{client::Client, wire::CreateWorkPlaneArgs};
use oblikovati_model::{
    document_sketch::{DocumentSketchId, SketchPlacement, SketchProjectionSource},
    feature::{
        sketch_prism::{SketchDirectedCurve, SketchPrismDefinition, SketchPrismSelection},
        work_geometry::DatumLength,
    },
    history::DocumentSketchCreation,
    sketch::SketchEntityId,
};
use oblikovati_viewport::ViewportCamera;

pub(super) fn create_30mm_flange(world: &mut ApplicationWorld) {
    let doc = h::active_doc(world);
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

pub(super) fn create_base_sketch_and_flat_pattern(world: &mut ApplicationWorld) {
    let doc = h::active_doc(world);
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
    let _ = world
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

pub(super) fn set_camera(
    world: &mut ApplicationWorld,
    eye: [f64; 3],
    target: [f64; 3],
    up: [f64; 3],
    scale: f64,
) {
    world
        .app()
        .window
        .native
        .view
        .set_camera(ViewportCamera {
            eye,
            target,
            up,
            scale,
            near: 0.1,
            far: 200.0,
            perspective: false,
        })
        .expect("set viewport camera");
    world.pump(Vec::new());
}

pub(super) fn flat_pattern_segments(world: &mut ApplicationWorld) -> Vec<[[f64; 2]; 2]> {
    let edit = world
        .app()
        .owner
        .active_sketch_edit()
        .expect("active sketch edit");
    let session = world
        .app()
        .owner
        .documents()
        .workspace()
        .session(edit.document)
        .expect("session");
    let placed = session
        .snapshot()
        .sketches
        .get(edit.sketch)
        .expect("sketch");
    let geo = placed.geometry();
    placed
        .geometry_projections()
        .iter()
        .filter(|p| matches!(p.source, SketchProjectionSource::FlatPatternFace { .. }))
        .filter_map(|p| {
            let line = geo.line(p.entity).ok()?;
            let a = geo.point(line.endpoints[0]).ok()?.position;
            let b = geo.point(line.endpoints[1]).ok()?.position;
            Some([a, b])
        })
        .collect()
}
