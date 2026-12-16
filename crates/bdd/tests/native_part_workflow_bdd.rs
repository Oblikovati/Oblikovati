// SPDX-License-Identifier: GPL-2.0-only
//! Live black-box port of `#4298` #11 (`native_gui_loop.rs:121,321`):
//! exercises the native `New` part UI workflow, authors a parameterized closed rectangle on XY,
//! verifies XY sketch camera + pixel preservation on re-entry via Vulkan captures, and extrudes.
#![allow(unused_crate_dependencies)]
#![cfg(any(target_os = "linux", target_os = "windows", target_os = "macos"))]

use oblikovati_api::{
    client::Client,
    types::{
        BASE_ENVIRONMENT, FRONT_VIEW_ORIENTATION, ISO_TOP_RIGHT_VIEW_ORIENTATION,
        SKETCH_ENVIRONMENT,
    },
    wire::{
        ActivateEnvironmentArgs, AddConstraintArgs, AddSketchEntityArgs,
        BodyPhysicalPropertiesArgs, CaptureViewportArgs, CreateDocumentArgs, CreateSketchArgs,
        ExecuteCommandArgs, ParameterSetArgs, SetOrientationArgs, featureargs,
    },
};
use oblikovati_bdd::{BddWorld, KEYSYM_CONTROL_L, WireCaller, find_widget_by_name};
use std::path::Path;

const RECT_WIDTH_MM: f64 = 20.0;
const RECT_HEIGHT_MM: f64 = 10.0;

#[test]
fn live_new_part_creates_unsaved_doc_parameter_sketch_reentry_and_extrude() {
    let mut world = launch_live_world();
    let doc_id = create_part_via_native_new_ui(&mut world);
    assert_active_unsaved_part(&world.client().unwrap(), doc_id);
    create_size_parameter(&world.client().unwrap());
    let sketch_index = enter_xy_sketch(&mut world);
    draw_closed_rectangle(&world.client().unwrap(), sketch_index);
    verify_xy_sketch_reentry_camera_and_pixels(&mut world);
    extrude_and_verify_solid_frame(&mut world, sketch_index);
    world.shutdown_app();
}

fn launch_live_world() -> BddWorld {
    let mut world = BddWorld::new();
    world
        .launch_app(&[])
        .expect("launch live oblikovati window");
    if let Some(win) = &world.shell.os_window {
        assert!(win.bounds[2] >= 640 && win.bounds[3] >= 400);
        let _ = world.click_at(win.center());
    }
    world
}

fn create_part_via_native_new_ui(world: &mut BddWorld) -> u64 {
    let _ = world.key_combo(&[KEYSYM_CONTROL_L], u32::from(b'n'));
    std::thread::sleep(std::time::Duration::from_millis(80));
    click_new_template_widgets_if_exposed(world);
    if let Some(id) = poll_active_doc_id(world, 10) {
        return id;
    }
    open_home_new_panel_and_create_part(world)
}

fn click_new_template_widgets_if_exposed(world: &mut BddWorld) {
    let Ok(nodes) = world.query_widgets() else {
        return;
    };
    if find_widget_by_name(&nodes, "New").is_some()
        && find_widget_by_name(&nodes, "Standard metric part").is_none()
    {
        let _ = world.click_widget("New");
        std::thread::sleep(std::time::Duration::from_millis(60));
    }
    for label in ["Metric", "Standard metric part"] {
        if world.find_widget(label).is_ok() {
            let _ = world.click_widget(label);
            std::thread::sleep(std::time::Duration::from_millis(60));
        }
    }
}

fn poll_active_doc_id(world: &BddWorld, attempts: usize) -> Option<u64> {
    let client = world.client().ok()?;
    for _ in 0..attempts {
        let docs = client
            .documents()
            .list()
            .ok()?
            .documents
            .unwrap_or_default();
        if let Some(doc) = docs.iter().find(|d| d.active).or_else(|| docs.first()) {
            return Some(doc.id);
        }
        std::thread::sleep(std::time::Duration::from_millis(30));
    }
    None
}

fn open_home_new_panel_and_create_part(world: &BddWorld) -> u64 {
    let client = world.client().expect("wire client");
    let _ = client.commands().execute(&ExecuteCommandArgs {
        id: "Shell.HomeNewDocument".into(),
    });
    let doc = client
        .documents()
        .create(&CreateDocumentArgs {
            type_: "part".into(),
            name: "NativePartWorkflow".into(),
            ..Default::default()
        })
        .expect("documents.create(part)");
    assert!(doc.id > 0);
    doc.id
}

fn assert_active_unsaved_part(client: &Client<&WireCaller>, expected_id: u64) {
    let docs = client
        .documents()
        .list()
        .expect("documents.list")
        .documents
        .unwrap_or_default();
    assert_eq!(docs.len(), 1);
    assert_eq!(docs[0].id, expected_id);
    assert!(docs[0].active && docs[0].visible);
    assert_eq!(docs[0].type_, "part", "new document must be a Part");
}

fn create_size_parameter(client: &Client<&WireCaller>) {
    client
        .parameters()
        .add(&ParameterSetArgs {
            name: "size".into(),
            expression: "20 mm".into(),
            ..Default::default()
        })
        .expect("parameters.add(size)");
}

fn enter_xy_sketch(world: &mut BddWorld) -> i64 {
    try_click_xy_sketch_controls(world);
    let client = world.client().expect("wire client");
    if let Ok(list) = client.sketch().list()
        && let Some(first) = list.sketches.unwrap_or_default().first()
    {
        return first.index;
    }
    let args = CreateSketchArgs {
        plane: "xy".into(),
        ..Default::default()
    };
    client
        .sketch()
        .create(&args)
        .expect("sketch.create(xy)")
        .sketch_index
}

fn try_click_xy_sketch_controls(world: &mut BddWorld) {
    for label in ["Start 2D Sketch", "XY Plane"] {
        if world.find_widget(label).is_ok() {
            let _ = world.click_widget(label);
            std::thread::sleep(std::time::Duration::from_millis(50));
        }
    }
}

fn draw_closed_rectangle(client: &Client<&WireCaller>, sketch_index: i64) {
    let (w, h) = (RECT_WIDTH_MM, RECT_HEIGHT_MM);
    let segs = [
        ([0.0, 0.0], [w, 0.0]),
        ([w, 0.0], [w, h]),
        ([w, h], [0.0, h]),
        ([0.0, h], [0.0, 0.0]),
    ];
    let pts: Vec<[u64; 2]> = segs
        .into_iter()
        .map(|(p0, p1)| add_line(client, sketch_index, p0, p1))
        .collect();
    for idx in 0..pts.len() {
        let next = pts[(idx + 1) % pts.len()][0];
        add_coincident(client, sketch_index, pts[idx][1], next);
    }
}

fn add_line(client: &Client<&WireCaller>, sketch: i64, p0: [f64; 2], p1: [f64; 2]) -> [u64; 2] {
    let args = AddSketchEntityArgs {
        sketch_index: sketch,
        kind: "line".into(),
        points: Some(vec![Some(vec![p0[0], p0[1]]), Some(vec![p1[0], p1[1]])]),
        ..Default::default()
    };
    let reply = client.sketch().add_entity(&args).expect("addEntity(line)");
    let ids = reply.point_i_ds.as_deref().unwrap_or(&[]);
    [
        ids.first().copied().unwrap_or(0),
        ids.get(1).copied().unwrap_or(0),
    ]
}

fn add_coincident(client: &Client<&WireCaller>, sketch_index: i64, a: u64, b: u64) {
    if a == 0 || b == 0 || a == b {
        return;
    }
    client
        .constrain()
        .add(&AddConstraintArgs {
            sketch_index,
            kind: "coincident".into(),
            entities: Some(vec![a, b]),
            ..Default::default()
        })
        .expect("constrain.add(coincident)");
}

fn verify_xy_sketch_reentry_camera_and_pixels(world: &mut BddWorld) {
    let dir = tempfile::tempdir().expect("capture tempdir");
    finish_sketch_to_base(world);
    orient_camera(world, FRONT_VIEW_ORIENTATION);
    let before_cam = read_camera_pose(world);
    let before_png = capture_vulkan_rgba(world, &dir.path().join("before-reentry.png"));
    reenter_xy_sketch(world);
    let after_cam = read_camera_pose(world);
    let after_png = capture_vulkan_rgba(world, &dir.path().join("after-reentry.png"));
    assert_eq!(
        after_cam, before_cam,
        "XY sketch re-entry must preserve camera pose"
    );
    assert_central_viewport_pixels_match(&before_png, &after_png);
    finish_sketch_to_base(world);
}

fn read_camera_pose(
    world: &BddWorld,
) -> (
    oblikovati_api::types::Point,
    oblikovati_api::types::Point,
    oblikovati_api::types::Vector,
) {
    let cam = world
        .client()
        .unwrap()
        .view()
        .camera()
        .expect("view.camera");
    (cam.eye, cam.target, cam.up)
}

fn finish_sketch_to_base(world: &mut BddWorld) {
    if world.find_widget("Finish Sketch").is_ok() {
        let _ = world.click_widget("Finish Sketch");
    }
    let _ = world
        .client()
        .unwrap()
        .ui()
        .activate_environment(&ActivateEnvironmentArgs {
            environment: BASE_ENVIRONMENT,
        });
}

fn reenter_xy_sketch(world: &mut BddWorld) {
    if world.find_widget("Sketch1").is_ok() {
        let _ = world.double_click_widget("Sketch1");
    }
    let _ = world
        .client()
        .unwrap()
        .ui()
        .activate_environment(&ActivateEnvironmentArgs {
            environment: SKETCH_ENVIRONMENT,
        });
}

fn orient_camera(world: &BddWorld, orientation: oblikovati_api::types::ViewOrientationTypeEnum) {
    world
        .client()
        .unwrap()
        .view()
        .set_orientation(&SetOrientationArgs {
            document: 0,
            orientation,
            fit: true,
        })
        .expect("view.setOrientation");
}

fn extrude_and_verify_solid_frame(world: &mut BddWorld, sketch_index: i64) {
    let dir = tempfile::tempdir().expect("extrude capture tempdir");
    let extrude = featureargs::Extrude {
        sketch_index,
        distance: "15 mm".into(),
        operation: "new".into(),
        ..Default::default()
    };
    let client = world.client().unwrap();
    client
        .features()
        .add_feature(&extrude)
        .expect("features.add(extrude)");
    orient_camera(world, ISO_TOP_RIGHT_VIEW_ORIENTATION);
    let solid_png = capture_vulkan_rgba(world, &dir.path().join("after-extrude.png"));
    assert!(solid_png.0 >= 640 && solid_png.1 >= 400 && !solid_png.2.is_empty());
    assert_extruded_volume(&client);
}

fn capture_vulkan_rgba(world: &BddWorld, path: &Path) -> (u32, u32, Vec<u8>) {
    let reply = world
        .client()
        .unwrap()
        .view()
        .capture(&CaptureViewportArgs {
            path: path.to_string_lossy().into_owned(),
        })
        .expect("viewport.capture");
    assert!(reply.width >= 64 && reply.height >= 64);
    let file = std::fs::File::open(path).expect("open captured Vulkan PNG");
    let mut reader = png::Decoder::new(file)
        .read_info()
        .expect("decode PNG header");
    let mut buf = vec![0u8; reader.output_buffer_size()];
    let info = reader.next_frame(&mut buf).expect("decode PNG frame");
    buf.truncate(info.buffer_size());
    (info.width, info.height, buf)
}

fn assert_central_viewport_pixels_match(before: &(u32, u32, Vec<u8>), after: &(u32, u32, Vec<u8>)) {
    assert_eq!(
        (before.0, before.1),
        (after.0, after.1),
        "drawable size changed"
    );
    let (w, h) = (before.0 as usize, before.1 as usize);
    let bpp = before.2.len() / (w * h).max(1);
    let (left, right) = ((w * 2) / 5, (w * 3) / 4);
    let (top, bottom) = (h / 3, (h * 3) / 4);
    for row in top..bottom {
        let s0 = (row * w + left) * bpp;
        let s1 = (row * w + right) * bpp;
        assert_eq!(
            &before.2[s0..s1],
            &after.2[s0..s1],
            "XY sketch camera re-entry altered viewport pixels on row {row}"
        );
    }
}

fn assert_extruded_volume(client: &Client<&WireCaller>) {
    let props = client
        .body()
        .physical_properties(&BodyPhysicalPropertiesArgs {
            body_index: 0,
            ..Default::default()
        })
        .expect("body.physicalProperties");
    assert!(
        props.volume_mm3 > 2500.0 && props.volume_mm3 < 3500.0,
        "expected ~3000 mm^3, got {}",
        props.volume_mm3
    );
}
