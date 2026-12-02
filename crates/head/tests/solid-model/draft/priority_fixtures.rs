// SPDX-License-Identifier: GPL-2.0-only
//! Programmatic Metric (mm) part fixtures and analytic assertions for priority Draft scenarios (draft-07..draft-11).
use super::super::super::*;
use super::setup::{DRAFT_WINDOW, frame_solid_clear_of_panel, solid_volume};
use oblikovati_api::{
    client::Client,
    json::JsonValue,
    wire::{AddFeatureArgs, AddSketchEntityArgs, CreateSketchArgs, CreateWorkPlaneArgs},
};
use oblikovati_gui::GuiTemplateKind;
use oblikovati_model::feature::FeatureEvaluationStatus;
use oblikovati_viewport::ViewportNavigation;
use serde_json::json;

pub(super) fn open_metric_part(world: &mut ApplicationWorld) -> u64 {
    let doc = world.add_template(GuiTemplateKind::Part);
    world.pump(Vec::new());
    doc
}

pub(super) fn add_rect_extrude(
    world: &mut ApplicationWorld,
    plane: &str,
    p0: [f64; 2],
    p1: [f64; 2],
    distance: &str,
    operation: &str,
) {
    let client = Client::new(world.app().owner.document_host());
    let sk = client
        .sketch()
        .create(&CreateSketchArgs {
            plane: plane.into(),
            ..Default::default()
        })
        .expect("create sketch");
    client
        .sketch()
        .add_entity(&AddSketchEntityArgs {
            sketch_index: sk.sketch_index,
            kind: "rectangle".into(),
            points: Some(vec![Some(p0.to_vec()), Some(p1.to_vec())]),
            ..Default::default()
        })
        .expect("add rectangle");
    client
        .features()
        .add(&AddFeatureArgs {
            kind: "extrude".into(),
            args: JsonValue(Some(json!({
                "sketchIndex": sk.sketch_index,
                "profileIndex": 0,
                "distance": distance,
                "operation": operation,
            }))),
        })
        .expect("extrude rectangle");
    world.pump(Vec::new());
}

pub(super) fn add_circle_extrude(
    world: &mut ApplicationWorld,
    work_plane_index: Option<i64>,
    center: [f64; 2],
    radius: &str,
    distance: &str,
    operation: &str,
) {
    let client = Client::new(world.app().owner.document_host());
    let args = match work_plane_index {
        Some(idx) => CreateSketchArgs {
            work_plane_index: Some(Box::new(idx)),
            ..Default::default()
        },
        None => CreateSketchArgs {
            plane: "XY".into(),
            ..Default::default()
        },
    };
    let sk = client.sketch().create(&args).expect("create circle sketch");
    client
        .sketch()
        .add_entity(&AddSketchEntityArgs {
            sketch_index: sk.sketch_index,
            kind: "circle".into(),
            points: Some(vec![Some(center.to_vec())]),
            radius: radius.into(),
            ..Default::default()
        })
        .expect("add circle");
    client
        .features()
        .add(&AddFeatureArgs {
            kind: "extrude".into(),
            args: JsonValue(Some(json!({
                "sketchIndex": sk.sketch_index,
                "profileIndex": 0,
                "distance": distance,
                "operation": operation,
            }))),
        })
        .expect("extrude circle");
    world.pump(Vec::new());
}

pub(super) fn add_vertical_fillets(world: &mut ApplicationWorld, edges: &[[f64; 3]], radius: &str) {
    let edges_geom: Vec<_> = edges
        .iter()
        .map(|pt| json!({ "midpoint": [pt[0], pt[1], pt[2]], "direction": [0.0, 0.0, 1.0] }))
        .collect();
    Client::new(world.app().owner.document_host())
        .features()
        .add(&AddFeatureArgs {
            kind: "fillet".into(),
            args: JsonValue(Some(json!({
                "radius": radius,
                "edgesGeom": edges_geom,
            }))),
        })
        .expect("fillet vertical edges");
    world.pump(Vec::new());
}

pub(super) fn add_tapered_stadium_extrude(world: &mut ApplicationWorld) {
    // Center-to-center slot from (10, 10) to (40, 10) mm with width 20 mm (R = 10 mm),
    // extruded 8 mm with -4 deg taper -> tilted planar flanks tangent to conical ends.
    let client = Client::new(world.app().owner.document_host());
    let sk = client
        .sketch()
        .create(&CreateSketchArgs {
            plane: "XY".into(),
            ..Default::default()
        })
        .expect("create stadium sketch");
    client
        .sketch()
        .add_entity(&AddSketchEntityArgs {
            sketch_index: sk.sketch_index,
            kind: "slot".into(),
            points: Some(vec![Some(vec![10.0, 10.0]), Some(vec![40.0, 10.0])]),
            width: "20 mm".into(),
            ..Default::default()
        })
        .expect("add stadium slot");
    client
        .features()
        .add(&AddFeatureArgs {
            kind: "extrude".into(),
            args: JsonValue(Some(json!({
                "sketchIndex": sk.sketch_index,
                "profileIndex": 0,
                "distance": "8 mm",
                "taper": "-4 deg",
                "operation": "new",
            }))),
        })
        .expect("extrude tapered stadium");
    world.pump(Vec::new());
}

pub(super) fn add_offset_work_plane_z(world: &mut ApplicationWorld, z_mm: f64) -> i64 {
    let wp = Client::new(world.app().owner.document_host())
        .work_planes()
        .create(&CreateWorkPlaneArgs {
            kind: "fixed-frame".into(),
            origin: Some(vec![0.0, 0.0, z_mm]),
            x_axis: Some(vec![1.0, 0.0, 0.0]),
            y_axis: Some(vec![0.0, 1.0, 0.0]),
            ..Default::default()
        })
        .expect("create offset work plane");
    assert!(wp.healthy, "expected healthy work plane at z={z_mm} mm");
    world.pump(Vec::new());
    wp.index
}

pub(super) fn pick_browser_origin_plane(world: &mut ApplicationWorld, plane_label: &str) {
    let squeezed = super::super::super::world::squeezed(plane_label);
    if !world.frame.runs.iter().any(|run| run.text == squeezed) {
        let origin = world.run("Origin").clone();
        let arrow = super::super::super::diagnostics::pointer_pixels([
            origin.minimum[0] - 10.,
            origin.center()[1],
        ]);
        world.click(arrow);
        world.pump(Vec::new());
        if !world.frame.runs.iter().any(|run| run.text == squeezed) {
            world.click_text("Origin");
            world.pump(Vec::new());
        }
    }
    let center = super::super::super::diagnostics::pointer_pixels(world.run(&squeezed).center());
    world.click(center);
    world.pump(Vec::new());
    world.pump(Vec::new());
}

pub(super) fn pick_browser_work_plane(world: &mut ApplicationWorld, name: &str) {
    let squeezed = super::super::super::world::squeezed(name);
    let center = super::super::super::diagnostics::pointer_pixels(
        world.run_in_window("Model", &squeezed).center(),
    );
    world.click(center);
    world.pump(Vec::new());
    world.pump(Vec::new());
}

fn frame_for_pick(world: &mut ApplicationWorld, yaw: f64) {
    crate::HeadWindow::navigate_view(
        &mut world.app().window.native,
        ViewportNavigation::Home { margin: 0.35 },
    )
    .unwrap();
    if yaw.abs() > 1e-6 {
        crate::HeadWindow::navigate_view(
            &mut world.app().window.native,
            ViewportNavigation::Orbit { yaw, pitch: 0.0 },
        )
        .unwrap();
    }
    crate::HeadWindow::navigate_view(
        &mut world.app().window.native,
        ViewportNavigation::Pan([220, 0]),
    )
    .unwrap();
    world.pump(Vec::new());
}

fn pixel_overlaps_draft_window(pixel: [i32; 2]) -> bool {
    let Some((origin, size)) = super::super::super::diagnostics::window_geometry(DRAFT_WINDOW)
    else {
        return false;
    };
    let min = super::super::super::diagnostics::pointer_pixels(origin);
    let max = super::super::super::diagnostics::pointer_pixels([
        origin[0] + size[0],
        origin[1] + size[1],
    ]);
    pixel[0] >= min[0] && pixel[0] <= max[0] && pixel[1] >= min[1] && pixel[1] <= max[1]
}

pub(super) fn click_model_face_for_draft(
    world: &mut ApplicationWorld,
    points_cm: &[[f64; 3]],
    expected_min_faces: usize,
) {
    let yaws = [
        0.0,
        std::f64::consts::FRAC_PI_4,
        -std::f64::consts::FRAC_PI_4,
        std::f64::consts::FRAC_PI_2,
        -std::f64::consts::FRAC_PI_2,
        std::f64::consts::PI,
    ];
    for yaw in yaws {
        frame_for_pick(world, yaw);
        for &point in points_cm {
            let Ok(pixel) = crate::HeadWindow::model_pixel(&world.app().window.native, point)
            else {
                continue;
            };
            if pixel_overlaps_draft_window(pixel) {
                continue;
            }
            world.click(pixel);
            world.pump(Vec::new());
            world.pump(Vec::new());
            if world
                .state()
                .draft_preview
                .as_ref()
                .is_some_and(|p| p.request.faces.len() >= expected_min_faces)
            {
                return;
            }
        }
    }
    frame_solid_clear_of_panel(world);
    panic!(
        "expected model click on {points_cm:?} to reach {expected_min_faces} drafted faces; preview={:?}",
        world.state().draft_preview
    );
}

pub(super) fn click_model_pull_face_for_draft(
    world: &mut ApplicationWorld,
    points_cm: &[[f64; 3]],
) {
    frame_solid_clear_of_panel(world);
    for &point in points_cm {
        let Ok(pixel) = crate::HeadWindow::model_pixel(&world.app().window.native, point) else {
            continue;
        };
        world.click(pixel);
        world.pump(Vec::new());
        world.pump(Vec::new());
        if world
            .state()
            .draft_preview
            .as_ref()
            .is_some_and(|p| p.request.pull_direction.is_some())
        {
            return;
        }
    }
    panic!(
        "expected model click on {points_cm:?} to set pull direction; preview={:?}",
        world.state().draft_preview
    );
}

pub(super) fn assert_all_features_healthy(world: &mut ApplicationWorld) {
    let doc = world.active_id();
    let app = world.app();
    let eval = app.owner.part_scenes_current(doc).unwrap();
    for record in eval.health() {
        assert_eq!(
            record.status,
            FeatureEvaluationStatus::Healthy,
            "expected every feature healthy, got {record:?}"
        );
    }
}

pub(super) fn planar_face_normals(world: &mut ApplicationWorld) -> Vec<[f64; 3]> {
    let doc = world.active_id();
    let app = world.app();
    let ws = app.owner.documents().workspace();
    let session = ws.session(doc).unwrap();
    let guid = ws.identity(doc).unwrap().internal_name;
    let eval = app.owner.part_scenes_current(doc).unwrap();
    let body = eval.ordered_bodies().next().expect("expected solid body");
    body.face_reference_keys(session.history(), guid)
        .unwrap()
        .into_iter()
        .filter_map(|key| body.face_plane(session.history(), guid, &key).ok())
        .map(|plane| plane.normal())
        .collect()
}

pub(super) fn face_kinds(world: &mut ApplicationWorld) -> Vec<String> {
    let keys = Client::new(world.app().owner.document_host())
        .model()
        .reference_keys()
        .expect("reference_keys");
    let body = keys
        .bodies
        .and_then(|mut b| b.drain(..).next())
        .expect("expected solid body");
    body.faces
        .unwrap_or_default()
        .into_iter()
        .map(|f| f.kind)
        .collect()
}

pub(super) fn measure_volume(world: &mut ApplicationWorld) -> f64 {
    solid_volume(world)
}
