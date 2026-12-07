// SPDX-License-Identifier: GPL-2.0-only
//! Shared UI and geometry helpers for `features/sketch/sketch-doctor` scenarios.
use super::super::super::{ApplicationWorld, diagnostics};
use oblikovati_gui::GuiSketchDoctorChecks;
use oblikovati_model::sketch::{Sketch2D, SketchEntityId};
use oblikovati_viewport::{
    ViewportButton, ViewportEvent, ViewportInput, ViewportModifiers, ViewportPhysicalKey,
};
use std::cell::RefCell;

pub(super) const FIVE_CHECKS: [&str; 5] = [
    "Redundant points",
    "Missing coincident constraints",
    "Overlapping curves",
    "Open loops",
    "Self-intersecting loops",
];

#[derive(Default)]
struct DoctorScratch {
    baseline_geometry: Option<Sketch2D>,
    recorded_crossing: Option<[f64; 2]>,
    recorded_arc: Option<SketchEntityId>,
    recorded_region_interior: Option<[f64; 2]>,
}

thread_local! {
    static SCRATCH: RefCell<DoctorScratch> = RefCell::new(DoctorScratch::default());
}

pub(super) fn reset_scratch() {
    SCRATCH.with(|cell| *cell.borrow_mut() = DoctorScratch::default());
}

pub(super) fn save_baseline_geometry(geometry: Sketch2D) {
    SCRATCH.with(|cell| cell.borrow_mut().baseline_geometry = Some(geometry));
}

pub(super) fn baseline_geometry() -> Sketch2D {
    SCRATCH.with(|cell| {
        cell.borrow()
            .baseline_geometry
            .clone()
            .expect("expected saved baseline geometry")
    })
}

pub(super) fn save_crossing(point: [f64; 2]) {
    SCRATCH.with(|cell| cell.borrow_mut().recorded_crossing = Some(point));
}

pub(super) fn recorded_crossing() -> [f64; 2] {
    SCRATCH.with(|cell| {
        cell.borrow()
            .recorded_crossing
            .expect("expected recorded bow-tie crossing")
    })
}

pub(super) fn save_arc(id: SketchEntityId) {
    SCRATCH.with(|cell| cell.borrow_mut().recorded_arc = Some(id));
}

pub(super) fn recorded_arc() -> SketchEntityId {
    SCRATCH.with(|cell| cell.borrow().recorded_arc.expect("expected recorded arc"))
}

pub(super) fn save_region_interior(point: [f64; 2]) {
    SCRATCH.with(|cell| cell.borrow_mut().recorded_region_interior = Some(point));
}

pub(super) fn recorded_region_interior() -> [f64; 2] {
    SCRATCH.with(|cell| {
        cell.borrow()
            .recorded_region_interior
            .expect("expected recorded region interior")
    })
}

pub(super) fn open_fixture_sketch1(world: &mut ApplicationWorld, relative: &str) {
    reset_scratch();
    let source = super::super::super::scenario_root().join(relative);
    let name = source
        .file_name()
        .expect("expected fixture file name")
        .to_owned();
    let path = world.scratch_folder().join(name);
    std::fs::copy(&source, &path)
        .unwrap_or_else(|error| panic!("fixture {source:?}: expected readable Part: {error}"));
    world.open_fixture(&path);
    world.pump(Vec::new());
    let center = world
        .frame
        .runs
        .iter()
        .find(|run| run.text.starts_with("[DOF") || run.text == "Sketch1")
        .expect("expected Sketch1 row in browser")
        .center();
    world.double_click(diagnostics::pointer_pixels(center));
    world.pump(Vec::new());
    world.pump(Vec::new());
    save_baseline_geometry(world.edited_geometry());
}

pub(super) fn synthetic_click(world: &mut ApplicationWorld, pixel: [i32; 2]) {
    let modifiers = ViewportModifiers::default();
    world.pump(vec![
        ViewportEvent::Input(ViewportInput::Motion {
            position: pixel,
            modifiers,
        }),
        ViewportEvent::Input(ViewportInput::Button {
            button: ViewportButton::Left,
            pressed: true,
            position: pixel,
            modifiers,
        }),
    ]);
    world.pump(vec![ViewportEvent::Input(ViewportInput::Button {
        button: ViewportButton::Left,
        pressed: false,
        position: pixel,
        modifiers,
    })]);
    world.pump(Vec::new());
}

pub(super) fn synthetic_right_click(world: &mut ApplicationWorld, pixel: [i32; 2]) {
    let modifiers = ViewportModifiers::default();
    world.pump(vec![
        ViewportEvent::Input(ViewportInput::Motion {
            position: pixel,
            modifiers,
        }),
        ViewportEvent::Input(ViewportInput::Button {
            button: ViewportButton::Right,
            pressed: true,
            position: pixel,
            modifiers,
        }),
    ]);
    world.pump(vec![ViewportEvent::Input(ViewportInput::Button {
        button: ViewportButton::Right,
        pressed: false,
        position: pixel,
        modifiers,
    })]);
    world.pump(Vec::new());
}

pub(super) fn empty_canvas_pixel(world: &mut ApplicationWorld) -> [i32; 2] {
    let bounds = world.viewport_bounds();
    [
        (bounds[0] + bounds[2]).saturating_sub(40) as i32,
        (bounds[1] + 40) as i32,
    ]
}

pub(super) fn click_window_button(world: &mut ApplicationWorld, window: &str, label: &str) {
    let wanted = label.replace(' ', "");
    let center = world.run_in_window(window, &wanted).center();
    synthetic_click(world, diagnostics::pointer_pixels(center));
    world.pump(Vec::new());
}

pub(super) fn click_popup_item(world: &mut ApplicationWorld, label: &str) {
    let wanted = label.replace(' ', "");
    let center = world
        .frame
        .runs
        .iter()
        .rev()
        .find(|run| run.text == wanted)
        .unwrap_or_else(|| panic!("expected popup item {label:?}"))
        .center();
    synthetic_click(world, diagnostics::pointer_pixels(center));
    world.pump(Vec::new());
}

pub(super) fn open_sketch_diagnostics(world: &mut ApplicationWorld) {
    let empty = empty_canvas_pixel(world);
    synthetic_right_click(world, empty);
    click_popup_item(world, "Sketch Diagnostics");
    assert!(
        diagnostics::window_geometry("Sketch Diagnostics").is_some(),
        "expected Sketch Diagnostics window to open"
    );
}

pub(super) fn open_diagnose_sketch(world: &mut ApplicationWorld) {
    if diagnostics::window_geometry("Sketch Diagnostics").is_none() {
        open_sketch_diagnostics(world);
    }
    click_window_button(world, "Sketch Diagnostics", "Diagnose Sketch");
    assert!(
        diagnostics::window_geometry("Diagnose Sketch").is_some(),
        "expected Diagnose Sketch options dialog to open"
    );
}

pub(super) fn toggle_diagnose_checkbox(world: &mut ApplicationWorld, label: &str) {
    let wanted = label.replace(' ', "");
    let center = world.run_in_window("Diagnose Sketch", &wanted).center();
    synthetic_click(world, diagnostics::pointer_pixels(center));
}

pub(super) fn diagnose_checks(world: &mut ApplicationWorld) -> GuiSketchDoctorChecks {
    match world
        .state()
        .sketch_doctor
        .panel
        .as_ref()
        .and_then(|panel| panel.modal.as_ref())
    {
        Some(oblikovati_gui::GuiSketchDoctorModal::DiagnoseOptions(checks)) => *checks,
        other => panic!("expected DiagnoseOptions modal, saw {other:?}"),
    }
}

pub(super) fn run_diagnosis_all_five(world: &mut ApplicationWorld) {
    open_diagnose_sketch(world);
    assert_eq!(diagnose_checks(world), GuiSketchDoctorChecks::all());
    click_window_button(world, "Diagnose Sketch", "OK");
}

pub(super) fn run_diagnosis_only_open_loops(world: &mut ApplicationWorld) {
    open_diagnose_sketch(world);
    for label in [
        "Redundant points",
        "Missing coincident constraints",
        "Overlapping curves",
        "Self-intersecting loops",
    ] {
        toggle_diagnose_checkbox(world, label);
    }
    click_window_button(world, "Diagnose Sketch", "OK");
}

pub(super) fn line_endpoints(geometry: &Sketch2D, id: SketchEntityId) -> [[f64; 2]; 2] {
    let line = geometry.line(id).expect("expected sketch line");
    [
        geometry.point(line.endpoints[0]).expect("start").position,
        geometry.point(line.endpoints[1]).expect("end").position,
    ]
}

pub(super) fn line_fraction_pixel(
    world: &mut ApplicationWorld,
    id: SketchEntityId,
    t: f64,
) -> [i32; 2] {
    let [a, b] = line_endpoints(&world.edited_geometry(), id);
    world.sketch_pixel_of([a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t])
}

pub(super) fn line_midpoint_pixel(world: &mut ApplicationWorld, id: SketchEntityId) -> [i32; 2] {
    line_fraction_pixel(world, id, 0.5)
}

pub(super) fn arc_midpoint_pixel(world: &mut ApplicationWorld, id: SketchEntityId) -> [i32; 2] {
    let geometry = world.edited_geometry();
    let arc = geometry.arc(id).expect("expected sketch arc");
    let c = geometry.point(arc.center).expect("center").position;
    let s = geometry.point(arc.start).expect("start").position;
    let e = geometry.point(arc.end).expect("end").position;
    let r = (s[0] - c[0]).hypot(s[1] - c[1]);
    let from = (s[1] - c[1]).atan2(s[0] - c[0]);
    let to = (e[1] - c[1]).atan2(e[0] - c[0]);
    let sweep = if arc.counter_clockwise {
        (to - from).rem_euclid(std::f64::consts::TAU)
    } else {
        -(from - to).rem_euclid(std::f64::consts::TAU)
    };
    let mid = from + sweep * 0.5;
    world.sketch_pixel_of([c[0] + r * mid.cos(), c[1] + r * mid.sin()])
}

pub(super) fn descending_diagonal_id(geometry: &Sketch2D) -> SketchEntityId {
    geometry
        .lines()
        .iter()
        .find(|line| {
            let [a, b] = line_endpoints(geometry, line.id);
            let dx = b[0] - a[0];
            let dy = b[1] - a[1];
            dx.abs() > 1e-3 && dy.abs() > 1e-3 && (dx * dy) < 0.0
        })
        .expect("expected descending bow-tie diagonal")
        .id
}

pub(super) fn convert_line_to_construction(world: &mut ApplicationWorld, id: SketchEntityId) {
    let pixel = line_fraction_pixel(world, id, 0.25);
    synthetic_right_click(world, pixel);
    click_popup_item(world, "Construction");
    assert!(
        world
            .edited_geometry()
            .is_construction(id)
            .expect("construction flag"),
        "expected line {id:?} to be construction"
    );
}

pub(super) fn press_ctrl_key(world: &mut ApplicationWorld, key: ViewportPhysicalKey) {
    world.key(key, true);
    world.pump(Vec::new());
}
