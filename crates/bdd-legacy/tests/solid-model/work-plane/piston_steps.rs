// SPDX-License-Identifier: GPL-2.0-only
//! Desktop Wayland BDD bindings for Work Plane piston requirements (work-plane-13..14, #4228).

use super::super::super::*;
use super::setup::{choose_plane_menu_item, ensure_origin_expanded};
use cucumber::{given, then, when};
use oblikovati_api::{client::Client, types::WORK_AXIS_LINE, wire::CreateWorkAxisArgs};
use oblikovati_model::{document_sketch::SketchPlacement, feature::work_plane::WorkPlaneResolver};
use oblikovati_viewport::ViewportPhysicalKey;

fn open_blank_metric_part(world: &mut ApplicationWorld) {
    let source = super::super::super::scenario_root().join("fixtures/cad/blank-metric-part.opd");
    let copy = world
        .scratch_folder()
        .join(source.file_name().unwrap().to_str().unwrap());
    std::fs::copy(&source, &copy)
        .unwrap_or_else(|error| panic!("work-plane fixture {source:?}: {error}"));
    let document = world
        .app()
        .owner
        .document_host()
        .open_path(&copy, true)
        .unwrap();
    world.pump(Vec::new());
    world.activate_through_tab(document);
    world.pump(Vec::new());
}

#[given("a part with a work axis and a reference plane containing it")]
fn part_with_work_axis_and_reference_plane(world: &mut ApplicationWorld) {
    open_blank_metric_part(world);
    let request = CreateWorkAxisArgs {
        kind: WORK_AXIS_LINE.0.into(),
        origin: Some(vec![0.0, 0.0, 0.0]),
        direction: Some(vec![1.0, 0.0, 0.0]),
        ..Default::default()
    };
    Client::new(world.app().owner.document_host())
        .work_axes()
        .create(&request)
        .expect("expected Work Axis1 creation");
    world.pump(Vec::new());
    world.pump(Vec::new());
    ensure_origin_expanded(world);
    world.expect_text("XY Plane");
    world.expect_text("Work Axis1");
}

#[when("the user creates a work plane at 20 degrees to the reference plane about the work axis")]
fn create_work_plane_20_deg_about_work_axis(world: &mut ApplicationWorld) {
    choose_plane_menu_item(world, "Angle to Plane around Edge");
    ensure_origin_expanded(world);
    world.click_text("XY Plane");
    world.pump(Vec::new());
    world.click_text("Work Axis1");
    world.pump(Vec::new());
    world.pump(Vec::new());
    world.expect_text("Angle");
    world.click_text("90 degrees");
    world.key(ViewportPhysicalKey::A, true);
    world.type_text("20 degrees");
    world.pump(Vec::new());
    world.key(ViewportPhysicalKey::Enter, false);
    world.pump(Vec::new());
    world.pump(Vec::new());
}

#[then("the plane contains the axis and makes 20 degrees with the reference plane")]
fn plane_contains_axis_and_makes_20_degrees(world: &mut ApplicationWorld) {
    let browser = world.state().browser.expect("expected browser");
    let wp = browser
        .features
        .iter()
        .find(|f| f.name == "Work Plane1" && f.kind == "Work Plane")
        .expect("expected Work Plane1 in model browser");
    let wa = browser
        .features
        .iter()
        .find(|f| f.name == "Work Axis1" && f.kind == "Work Axis")
        .expect("expected Work Axis1 in model browser");
    let wp_id = wp.id;
    let wa_id = wa.id;
    let doc = world.active_id();
    let eval = world
        .app()
        .owner
        .part_scenes_current(doc)
        .expect("expected evaluated part scene");
    let datums = eval.datum_evaluation();
    let plane = datums.plane(wp_id).expect("expected resolved Work Plane1");
    let axis = datums.axis(wa_id).expect("expected resolved Work Axis1");

    let n = plane.normal();
    let o = plane.recipe().origin;
    let ao = axis.origin();
    let ad = axis.direction();

    let origin_dist = ((ao[0] - o[0]) * n[0] + (ao[1] - o[1]) * n[1] + (ao[2] - o[2]) * n[2]).abs();
    assert!(
        origin_dist < 1e-6,
        "expected axis origin on plane, signed distance = {origin_dist}"
    );
    let dir_dot_n = (ad[0] * n[0] + ad[1] * n[1] + ad[2] * n[2]).abs();
    assert!(
        dir_dot_n < 1e-6,
        "expected axis direction in plane, |dir · n| = {dir_dot_n}"
    );
    let cos_angle = n[2].abs().clamp(0.0, 1.0);
    let deg = cos_angle.acos().to_degrees();
    assert!(
        (deg - 20.0).abs() < 1e-3,
        "expected 20 deg with XY Plane, got {deg} deg (normal = {n:?})"
    );
}

#[given("a part with an offset work plane")]
fn part_with_offset_work_plane(world: &mut ApplicationWorld) {
    open_blank_metric_part(world);
    ensure_origin_expanded(world);
    choose_plane_menu_item(world, "Offset from Plane");
    world.click_text("XY Plane");
    world.pump(Vec::new());
    world.pump(Vec::new());
    world.click_text("10 mm");
    world.key(ViewportPhysicalKey::A, true);
    world.type_text("15 mm");
    world.pump(Vec::new());
    world.key(ViewportPhysicalKey::Enter, false);
    world.pump(Vec::new());
    world.pump(Vec::new());
    world.expect_text("Work Plane1");
}

#[when("the user starts a sketch on that plane and extrudes a closed profile")]
fn start_sketch_on_work_plane_and_extrude(world: &mut ApplicationWorld) {
    world.click_text("Work Plane1");
    world.pump(Vec::new());
    world.click_text("Start 2D Sketch");
    world.pump(Vec::new());
    world.pump(Vec::new());
    world.draw_rectangle();
    assert_eq!(world.edited_geometry().lines().len(), 4);
    world.finish_sketch();
    world.pump(Vec::new());
    world.pump(Vec::new());

    world.click_text("Extrude");
    world.pump(Vec::new());
    world.pump(Vec::new());
    let ok = world.run_in_window("Extrude", "OK").center();
    world.click(super::super::super::diagnostics::pointer_pixels(ok));
    world.pump(Vec::new());
    world.pump(Vec::new());
}

#[then("the sketch axes follow the plane orientation and the extrusion starts on the plane")]
fn sketch_axes_and_extrusion_start_on_plane(world: &mut ApplicationWorld) {
    let browser = world.state().browser.expect("expected browser");
    let wp = browser
        .features
        .iter()
        .find(|f| f.name == "Work Plane1" && f.kind == "Work Plane")
        .expect("expected Work Plane1");
    let wp_id = wp.id;
    assert!(
        browser
            .features
            .iter()
            .any(|f| f.kind == "Extrusion" && !f.suppressed),
        "expected Extrusion feature in browser: {:?}",
        browser.features
    );
    assert_eq!(browser.bodies.len(), 1, "expected 1 solid body");

    let doc = world.active_id();
    let app = world.app();
    let ws = app.owner.documents().workspace();
    let session = ws.session(doc).unwrap();
    let guid = ws.identity(doc).unwrap().internal_name;
    let eval = app.owner.part_scenes_current(doc).unwrap();
    let datums = eval.datum_evaluation();
    let wp_plane = datums.plane(wp_id).expect("expected Work Plane1 datum");

    let sketch = session
        .snapshot()
        .sketches
        .sketches()
        .first()
        .expect("expected Sketch1");
    assert_eq!(
        sketch.placement(),
        SketchPlacement::WorkPlane(wp_id),
        "expected Sketch1 placed on Work Plane1"
    );
    let sketch_plane = sketch
        .plane(Some(&datums))
        .expect("expected resolved Sketch1 plane");
    let sketch_rec = sketch_plane.recipe();
    let wp_rec = wp_plane.recipe();
    for i in 0..3 {
        assert!(
            (sketch_rec.origin[i] - wp_rec.origin[i]).abs() < 1e-6,
            "sketch origin mismatch at {i}: {:?} vs {:?}",
            sketch_rec.origin,
            wp_rec.origin
        );
        assert!(
            (sketch_rec.x_axis[i] - wp_rec.x_axis[i]).abs() < 1e-6,
            "sketch x_axis mismatch at {i}"
        );
        assert!(
            (sketch_rec.y_axis[i] - wp_rec.y_axis[i]).abs() < 1e-6,
            "sketch y_axis mismatch at {i}"
        );
        assert!(
            (sketch_plane.normal()[i] - wp_plane.normal()[i]).abs() < 1e-6,
            "sketch normal mismatch at {i}"
        );
    }

    let bounds = eval
        .ordered_bodies()
        .next()
        .expect("expected solid body")
        .bounding_box(session.history(), guid)
        .expect("expected solid bounding box");
    let wp_z = wp_rec.origin[2];
    assert!(
        (bounds[2] - wp_z).abs() < 1e-3,
        "expected extrusion to start on Work Plane1 z={wp_z}, got z_min={}",
        bounds[2]
    );
    assert!(
        bounds[5] > wp_z + 0.5,
        "expected positive extrusion depth above z={wp_z}, got z_max={}",
        bounds[5]
    );
}
