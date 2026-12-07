// SPDX-License-Identifier: GPL-2.0-only
//! Shared helpers for `@priority` extrusion BDD scenarios (`extrusion-25`..`35`).
use super::super::ApplicationWorld;
use super::super::diagnostics;
use super::viewport_interaction::click_at;
use oblikovati_api::{
    client::Client,
    wire::{
        AddFeatureArgs, AddSketchEntityArgs, BodyPhysicalPropertiesArgs, CreateSketchArgs,
        CreateWorkPlaneArgs, ModelHealthArgs, ModelHealthResult,
    },
};
use oblikovati_viewport::ViewportPhysicalKey;

pub(super) fn new_metric_part(world: &mut ApplicationWorld) {
    world.key(ViewportPhysicalKey::N, true);
    world.click_text("Standard metric part");
    world.expect_text("millimeters (mm)");
    world.click_text("Create");
    world.pump(Vec::new());
}

pub(super) fn body_volume_mm3(world: &mut ApplicationWorld, body_index: i64) -> f64 {
    let client = Client::new(world.app().owner.document_host());
    client
        .body()
        .physical_properties(&BodyPhysicalPropertiesArgs {
            body_index,
            ..Default::default()
        })
        .expect("body physical properties")
        .volume_mm3
}

pub(super) fn assert_model_healthy(world: &mut ApplicationWorld) -> ModelHealthResult {
    let client = Client::new(world.app().owner.document_host());
    let health = client
        .analysis()
        .model_health(&ModelHealthArgs::default())
        .expect("model health");
    assert!(
        health.overall == "ok" && health.sick_count == 0,
        "expected healthy model, got overall={:?} sick={} unhealthy={:?}",
        health.overall,
        health.sick_count,
        health.unhealthy
    );
    health
}

pub(super) fn add_circle(
    world: &mut ApplicationWorld,
    sketch_index: i64,
    center_mm: [f64; 2],
    radius_mm: f64,
) {
    let client = Client::new(world.app().owner.document_host());
    client
        .sketch()
        .add_entity(&AddSketchEntityArgs {
            sketch_index,
            kind: "circle".into(),
            points: Some(vec![Some(vec![center_mm[0], center_mm[1]])]),
            radius: format!("{radius_mm} mm"),
            ..Default::default()
        })
        .expect("add circle");
}

pub(super) fn add_rect_mm(
    world: &mut ApplicationWorld,
    sketch_index: i64,
    min_mm: [f64; 2],
    max_mm: [f64; 2],
) {
    let client = Client::new(world.app().owner.document_host());
    client
        .sketch()
        .add_entity(&AddSketchEntityArgs {
            sketch_index,
            kind: "rectangle".into(),
            points: Some(vec![
                Some(vec![min_mm[0], min_mm[1]]),
                Some(vec![max_mm[0], max_mm[1]]),
            ]),
            ..Default::default()
        })
        .expect("add rectangle");
}

pub(super) fn create_sketch_on_plane(world: &mut ApplicationWorld, plane: &str) -> i64 {
    let client = Client::new(world.app().owner.document_host());
    client
        .sketch()
        .create(&CreateSketchArgs {
            plane: plane.into(),
            ..Default::default()
        })
        .expect("create sketch")
        .sketch_index
}

pub(super) fn create_sketch_on_work_plane(world: &mut ApplicationWorld, wp_index: i64) -> i64 {
    let client = Client::new(world.app().owner.document_host());
    client
        .sketch()
        .create(&CreateSketchArgs {
            work_plane_index: Some(Box::new(wp_index)),
            ..Default::default()
        })
        .expect("create sketch on work plane")
        .sketch_index
}

pub(super) fn create_offset_plane(
    world: &mut ApplicationWorld,
    base_plane: &str,
    offset_mm: f64,
) -> i64 {
    use oblikovati_api::types::{WORK_REF_XY_PLANE, WORK_REF_XZ_PLANE, WORK_REF_YZ_PLANE};
    let plane_ref = match base_plane {
        "YZ" => WORK_REF_YZ_PLANE,
        "XZ" => WORK_REF_XZ_PLANE,
        _ => WORK_REF_XY_PLANE,
    };
    let client = Client::new(world.app().owner.document_host());
    let wp = client
        .work_planes()
        .create(&CreateWorkPlaneArgs {
            kind: "plane-offset".into(),
            refs: Some(vec![plane_ref.into()]),
            offset: format!("{offset_mm} mm"),
            ..Default::default()
        })
        .expect("create offset work plane");
    world.pump(Vec::new());
    wp.index
}

pub(super) fn add_extrude_json(world: &mut ApplicationWorld, value: serde_json::Value) {
    let client = Client::new(world.app().owner.document_host());
    client
        .features()
        .add(&AddFeatureArgs {
            kind: "extrude".into(),
            args: serde_json::from_value(value).expect("encode extrude args"),
        })
        .expect("add extrude feature");
    world.pump(Vec::new());
}

pub(super) fn find_face_key(
    world: &mut ApplicationWorld,
    body_index: usize,
    predicate: impl Fn(&oblikovati_api::wire::TopologyRef) -> bool,
) -> String {
    let client = Client::new(world.app().owner.document_host());
    let refs = client
        .model()
        .reference_keys()
        .expect("model reference_keys");
    let bodies = refs.bodies.expect("bodies in reference_keys");
    let faces = bodies[body_index].faces.as_ref().expect("faces on body");
    faces
        .iter()
        .find(|face| predicate(face))
        .expect("expected matching face key")
        .key
        .clone()
}

pub(super) fn select_browser_sketch(world: &mut ApplicationWorld, name: &str) {
    world.click_text(name);
    world.pump(Vec::new());
}

pub(super) fn click_extrude_button(world: &mut ApplicationWorld, label: &str) {
    let point = world.run_in_window("Extrude", label).center();
    click_at(world, diagnostics::pointer_pixels(point));
    world.pump(Vec::new());
}

pub(super) fn choose_extrude_combo(world: &mut ApplicationWorld, shown: &str, choice: &str) {
    click_extrude_button(world, shown);
    let row = world
        .frame
        .runs
        .iter()
        .find(|row| row.text == choice && world.frame.is_popup_row(row))
        .unwrap_or_else(|| {
            panic!(
                "expected {choice:?} in popup after clicking {shown:?}; window={}",
                world.window_text("Extrude")
            )
        });
    click_at(world, diagnostics::pointer_pixels(row.center()));
    world.pump(Vec::new());
}

pub(super) fn type_in_extrude_row(world: &mut ApplicationWorld, label: &str, value: &str) {
    let (pos, size) = diagnostics::window_geometry("Extrude").expect("Extrude window");
    let run = world.run_in_window("Extrude", label);
    let pt = diagnostics::pointer_pixels([pos[0] + size[0] * 0.55, run.center()[1]]);
    world.click(pt);
    world.key(ViewportPhysicalKey::A, true);
    world.type_text(value);
    world.pump(Vec::new());
    world.pump(Vec::new());
}

pub(super) fn preview_z_bounds_mm(world: &mut ApplicationWorld) -> (f64, f64) {
    let mut lo = f64::INFINITY;
    let mut hi = f64::NEG_INFINITY;
    for tri in &world.app().window.scene_triangles {
        for p in tri.positions {
            let z_mm = f64::from(p[2]) * 10.0;
            lo = lo.min(z_mm);
            hi = hi.max(z_mm);
        }
    }
    (lo, hi)
}
