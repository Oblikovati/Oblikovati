// SPDX-License-Identifier: GPL-2.0-only
//! Shared helpers for the `snap-to-grid` native BDD scenarios.
use super::super::super::{ApplicationWorld, diagnostics, scenario_root};
use crate::HeadWindow;
use crate::work_sketch::HeadSketchWork;
use oblikovati_api::types::SketchSettings;
use oblikovati_viewport::{ViewportCamera, ViewportEvent, ViewportInput, ViewportPhysicalKey};
use std::cell::Cell;

pub(super) const EMPTY_CANVAS: [i32; 2] = [1080, 660];

thread_local! {
    static CALIBRATED_PIXEL: Cell<Option<[i32; 2]>> = const { Cell::new(None) };
    static LAST_PLACED_POINT: Cell<Option<[f64; 2]>> = const { Cell::new(None) };
}

pub(super) fn set_calibrated_pixel(pixel: [i32; 2]) {
    CALIBRATED_PIXEL.with(|cell| cell.set(Some(pixel)));
}

pub(super) fn calibrated_pixel() -> [i32; 2] {
    CALIBRATED_PIXEL.with(|cell| cell.get().expect("calibrated pointer pixel not set"))
}

pub(super) fn set_last_placed_point(point: Option<[f64; 2]>) {
    LAST_PLACED_POINT.with(|cell| cell.set(point));
}

pub(super) fn last_placed_point() -> [f64; 2] {
    LAST_PLACED_POINT.with(|cell| cell.get().expect("last placed sketch point not recorded"))
}

pub(super) fn open_writable_part(world: &mut ApplicationWorld, relative: &str) -> u64 {
    let source = scenario_root().join(relative);
    let name = source
        .file_name()
        .and_then(|n| n.to_str())
        .expect("fixture file name");
    let path = world.scratch_folder().join(name);
    std::fs::copy(&source, &path)
        .unwrap_or_else(|error| panic!("copy fixture {source:?} to {path:?}: {error}"));
    if world.app().owner.active_sketch_edit().is_some() {
        let _ = world.app().owner.finish_sketch_edit();
    }
    let document = world
        .app()
        .owner
        .document_host()
        .open_path(&path, true)
        .unwrap_or_else(|error| panic!("open {path:?}: {error}"));
    world.pump(Vec::new());
    if world.app().owner.documents().workspace().active_document() != Some(document) {
        world.activate_through_tab(document);
        world.pump(Vec::new());
    }
    document
}

pub(super) fn enter_sketch1(world: &mut ApplicationWorld) {
    let center = world.run_in_window("Model", "Sketch1").center();
    let position = diagnostics::pointer_pixels(center);
    world.pump(vec![ViewportEvent::Input(ViewportInput::Motion {
        position,
        modifiers: Default::default(),
    })]);
    world.double_click(position);
    world.pump(Vec::new());
    world.pump(Vec::new());
    world.expect_ready();
}

pub(super) fn open_sketch1_fixture(world: &mut ApplicationWorld, relative: &str) {
    open_writable_part(world, relative);
    enter_sketch1(world);
}

pub(super) fn apply_sketch_options(
    world: &mut ApplicationWorld,
    mutate: impl FnOnce(&mut oblikovati_model::application_options::SketchApplicationOptions),
) {
    let mut options = world
        .state()
        .sketch_options
        .expect("expected sketch options");
    mutate(&mut options);
    world
        .app()
        .owner
        .set_sketch_options_from_gui(options)
        .expect("set sketch options");
    world.pump(Vec::new());
}

pub(super) fn apply_document_sketch_settings(
    world: &mut ApplicationWorld,
    mutate: impl FnOnce(&mut SketchSettings),
) {
    let state = world.state();
    let document = state.document.expect("expected active document");
    let original = state
        .document_sketch_settings
        .expect("expected document sketch settings");
    let mut updated = original.clone();
    mutate(&mut updated);
    world
        .app()
        .owner
        .set_document_sketch_settings_from_gui(document, &original, &updated)
        .expect("set document sketch settings");
    world.pump(Vec::new());
}

pub(super) fn open_document_settings_sketch(world: &mut ApplicationWorld) {
    if diagnostics::window_geometry("Document Settings").is_none() {
        world.click_text("Tools");
        world.pump(Vec::new());
        world.click_text("Document Settings");
        world.pump(Vec::new());
    }
    let sketch_tab = world.run_in_window("Document Settings", "Sketch").center();
    world.click(diagnostics::pointer_pixels(sketch_tab));
    world.pump(Vec::new());
}

pub(super) fn click_window_button(world: &mut ApplicationWorld, window: &str, label: &str) {
    let center = world.run_in_window(window, label).center();
    world.click(diagnostics::pointer_pixels(center));
    world.pump(Vec::new());
}

pub(super) fn click_field_for_property(world: &mut ApplicationWorld, window: &str, label: &str) {
    let run = world.run_in_window(window, label).clone();
    // `theme::property_label` places the input widget at 40% of the 640px dialog width.
    let click_at = diagnostics::pointer_pixels([run.minimum[0] + 280., run.center()[1]]);
    world.click(click_at);
    world.pump(Vec::new());
}

pub(super) fn replace_focused_field(world: &mut ApplicationWorld, text: &str) {
    world.key(ViewportPhysicalKey::A, true);
    world.key(ViewportPhysicalKey::Backspace, false);
    world.type_text(text);
    world.pump(Vec::new());
}

pub(super) fn calibrate_pointer_for_global_mm(
    world: &mut ApplicationWorld,
    target_mm: [f64; 3],
) -> [i32; 2] {
    let edit = world
        .app()
        .owner
        .active_sketch_edit()
        .expect("expected active sketch edit");
    let plane = edit.plane;
    let target_cm = target_mm.map(|v| v / 10.0);
    let bounds = world.viewport_bounds();
    let pixel = [
        (bounds[0] + bounds[2] / 2) as i32,
        (bounds[1] + bounds[3] / 2) as i32,
    ];
    let normal = plane.normal();
    let up = plane.recipe().y_axis;
    let distance = 20.0;
    let mut cam_target = target_cm;
    for _ in 0..3 {
        let eye = std::array::from_fn(|i| cam_target[i] + normal[i] * distance);
        let camera = ViewportCamera {
            eye,
            target: cam_target,
            up,
            ..ViewportCamera::default()
        };
        world
            .app()
            .window
            .set_view_camera(camera)
            .expect("set calibrated camera");
        world.pump(Vec::new());
        let unprojected = world
            .app()
            .window
            .native
            .sketch_point(pixel, plane)
            .expect("sketch_point")
            .expect("expected ray hit on sketch plane");
        let model = plane.to_model(unprojected).expect("to_model");
        let err: [f64; 3] = std::array::from_fn(|i| target_cm[i] - model[i]);
        if err.iter().all(|e| e.abs() < 1e-5) {
            break;
        }
        cam_target = std::array::from_fn(|i| cam_target[i] + err[i]);
    }
    let verify_sk = world
        .app()
        .window
        .native
        .sketch_point(pixel, plane)
        .expect("verify sketch_point")
        .expect("expected calibrated hit");
    let verify_mm = plane
        .to_model(verify_sk)
        .expect("verify to_model")
        .map(|v| v * 10.0);
    for axis in 0..3 {
        assert!(
            (verify_mm[axis] - target_mm[axis]).abs() < 0.0005,
            "calibrated global axis {axis}: got {:.4} mm, expected {:.4} mm",
            verify_mm[axis],
            target_mm[axis]
        );
    }
    set_calibrated_pixel(pixel);
    pixel
}

pub(super) fn place_point_and_record(world: &mut ApplicationWorld, pixel: [i32; 2]) {
    let before: Vec<_> = world
        .edited_geometry()
        .points()
        .iter()
        .map(|p| p.id)
        .collect();
    world.select_point_tool();
    world.sketch_click(pixel);
    world.pump(Vec::new());
    let after = world.edited_geometry();
    let created = after
        .points()
        .iter()
        .find(|p| !before.contains(&p.id))
        .expect("expected a newly placed sketch point");
    set_last_placed_point(Some(created.position));
}

pub(super) fn measure_last_placed_point(world: &mut ApplicationWorld) {
    world.escape();
    world.pump(Vec::new());
    world.key(ViewportPhysicalKey::M, false);
    world.pump(Vec::new());
    assert!(
        diagnostics::window_geometry("Measure").is_some(),
        "expected Measure window open"
    );
    let pt = last_placed_point();
    let px = world.sketch_pixel_of(pt);
    world.click(px);
    world.pump(Vec::new());
    world.pump(Vec::new());
}

pub(super) fn expect_measure_global_mm(world: &ApplicationWorld, x: &str, y: &str, z: &str) {
    let expected = format!("Position X {x} Y {y} Z {z} mm");
    world.expect_measure(&expected);
}

pub(super) fn ensure_active_sketch_with_dof(
    world: &mut ApplicationWorld,
    origin: oblikovati_model::feature::work_plane::WorkPlaneOrigin,
    target_dof: usize,
) {
    use oblikovati_model::document_sketch::SketchPlacement;
    use oblikovati_model::history::DocumentSketchCreation;
    use oblikovati_model::sketch::{SketchPointInput, SketchPrimitiveCreation};
    if world.app().owner.active_sketch_edit().is_none() {
        if origin == oblikovati_model::feature::work_plane::WorkPlaneOrigin::XY {
            world.start_empty_sketch();
        } else {
            world.click_text("New Part");
            world.pump(Vec::new());
            let doc = world.active_id();
            let sketch = world
                .app()
                .owner
                .document_commands(doc)
                .create_sketch(&DocumentSketchCreation {
                    name: "Sketch1".into(),
                    placement: SketchPlacement::OriginPlane(origin),
                    orientation: None,
                    project_origin: true,
                })
                .expect("create sketch");
            world
                .app()
                .owner
                .begin_sketch_edit(doc, sketch)
                .expect("begin sketch edit");
            world.pump(Vec::new());
        }
    }
    let edit = world
        .app()
        .owner
        .active_sketch_edit()
        .expect("active sketch edit");
    let lines_needed = target_dof / 4;
    let rem = target_dof % 4;
    let mut cmds = world.app().owner.document_commands(edit.document);
    for i in 0..lines_needed {
        let y = (i as f64 + 1.0) * 0.5;
        cmds.create_sketch_primitive(
            edit.sketch,
            &SketchPrimitiveCreation::Line {
                endpoints: [
                    SketchPointInput::New([1.0, y]),
                    SketchPointInput::New([3.0, y + 0.2]),
                ],
                construction: false,
                centerline: false,
            },
        )
        .expect("seed dof line");
    }
    if rem == 3 {
        cmds.create_sketch_primitive(
            edit.sketch,
            &SketchPrimitiveCreation::Circle {
                center: SketchPointInput::New([5.0, 5.0]),
                radius: 1.0,
                construction: false,
            },
        )
        .expect("seed dof circle");
    }
    world.pump(Vec::new());
    if target_dof > 0 {
        assert_eq!(world.state().dimensions_needed, Some(target_dof));
    }
}

pub(super) fn add_axis_aligned_rect(
    world: &mut ApplicationWorld,
    document: u64,
    sketch: oblikovati_model::document_sketch::DocumentSketchId,
    min: [f64; 2],
    max: [f64; 2],
    fixed: bool,
) -> Vec<oblikovati_model::sketch::SketchEntityId> {
    use oblikovati_model::sketch::{
        PlanarConstraint, SketchGeometricConstraintCreation, SketchPointInput,
        SketchPrimitiveCreation,
    };
    let corners = [
        [min[0], min[1]],
        [max[0], min[1]],
        [max[0], max[1]],
        [min[0], max[1]],
    ];
    let mut point_ids = Vec::with_capacity(4);
    for corner in corners {
        let report = world
            .app()
            .owner
            .document_commands(document)
            .create_sketch_primitive(sketch, &SketchPrimitiveCreation::Point { position: corner })
            .expect("create rect corner");
        point_ids.push(report.created[0]);
    }
    let mut line_ids = Vec::with_capacity(4);
    for i in 0..4 {
        let next = (i + 1) % 4;
        let report = world
            .app()
            .owner
            .document_commands(document)
            .create_sketch_primitive(
                sketch,
                &SketchPrimitiveCreation::Line {
                    endpoints: [
                        SketchPointInput::Owned(point_ids[i]),
                        SketchPointInput::Owned(point_ids[next]),
                    ],
                    construction: fixed,
                    centerline: false,
                },
            )
            .expect("create rect edge");
        line_ids.push(report.created[0]);
    }
    let mut cmds = world.app().owner.document_commands(document);
    if fixed {
        for pid in point_ids {
            cmds.create_sketch_geometric_constraint(
                sketch,
                &SketchGeometricConstraintCreation::Fix { point: pid },
            )
            .expect("fix projected corner");
        }
    } else {
        for i in 0..4 {
            let next = (i + 1) % 4;
            let relation = if i % 2 == 0 {
                PlanarConstraint::Horizontal {
                    points: [point_ids[i], point_ids[next]],
                }
            } else {
                PlanarConstraint::Vertical {
                    points: [point_ids[i], point_ids[next]],
                }
            };
            cmds.create_sketch_geometric_constraint(
                sketch,
                &SketchGeometricConstraintCreation::Relation(relation),
            )
            .expect("constrain rect edge");
        }
    }
    line_ids
}
