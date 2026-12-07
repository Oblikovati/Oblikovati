// SPDX-License-Identifier: GPL-2.0-only
//! Shared UI and measurement helpers for `features/sketch/acad-import` scenarios.
use super::super::super::{ApplicationWorld, diagnostics};
use oblikovati_viewport::ViewportPhysicalKey;
use std::cell::RefCell;
use std::path::PathBuf;

pub(super) const FILE_PICKER_TITLE: &str = "Open";
pub(super) const OPTIONS_TITLE: &str = "Import Destination Options";
pub(super) const DXF_RELATIVE: &str = "fixtures/cad/acad-import/drw/a.dxf";

#[derive(Default)]
pub(super) struct AcadScratch {
    pub baseline_line_count: usize,
    pub baseline_circle_count: usize,
    pub measured_horiz_edge: String,
    pub measured_vert_edge: String,
    pub measured_corner_pair: String,
    pub measured_circle: String,
    pub measured_circle_center: String,
}

thread_local! {
    static SCRATCH: RefCell<AcadScratch> = RefCell::new(AcadScratch::default());
}

pub(super) fn reset_scratch() {
    SCRATCH.with(|cell| *cell.borrow_mut() = AcadScratch::default());
}

pub(super) fn with_scratch<R>(f: impl FnOnce(&mut AcadScratch) -> R) -> R {
    SCRATCH.with(|cell| f(&mut cell.borrow_mut()))
}

pub(super) fn dxf_path(relative: &str) -> PathBuf {
    super::super::super::scenario_root().join(relative)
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
    let geom = world.edited_geometry();
    with_scratch(|s| {
        s.baseline_line_count = geom.lines().len();
        s.baseline_circle_count = geom.circles().len();
    });
}

pub(super) fn click_acad_ribbon(world: &mut ApplicationWorld) {
    if let Some(pos) = find_run_center_in_window(world, "##application-ribbon", "ACAD") {
        world.focus_click(pos);
        world.pump(Vec::new());
        return;
    }
    if let Some(pos) = find_run_center_in_window(world, "##application-ribbon", "Insert") {
        world.focus_click(pos);
        world.pump(Vec::new());
        let acad = world
            .frame
            .runs
            .iter()
            .find(|run| run.text == "ACAD")
            .expect("expected ACAD button after opening collapsed Insert panel")
            .center();
        world.focus_click(diagnostics::pointer_pixels(acad));
        world.pump(Vec::new());
        return;
    }
    panic!("expected ACAD or Insert button in 2D Sketch ribbon");
}

pub(super) fn select_dxf_through_command(world: &mut ApplicationWorld, relative: &str) {
    click_acad_ribbon(world);
    assert!(
        diagnostics::window_geometry(FILE_PICKER_TITLE).is_some(),
        "expected Open file picker after clicking ACAD"
    );
    let full = dxf_path(relative);
    let folder = full
        .parent()
        .expect("expected DXF parent folder")
        .to_str()
        .expect("utf-8 folder path")
        .to_owned();
    let file_name = full
        .file_name()
        .expect("expected DXF file name")
        .to_str()
        .expect("utf-8 file name")
        .to_owned();
    world.enter_in_field("Look in", &folder);
    world.pump(Vec::new());
    world.enter_in_field("File name", &file_name);
    world.pump(Vec::new());
    if diagnostics::window_geometry(OPTIONS_TITLE).is_none() {
        click_in_window(world, FILE_PICKER_TITLE, "Open");
    }
    world.pump(Vec::new());
    assert!(
        diagnostics::window_geometry(OPTIONS_TITLE).is_some(),
        "expected Import Destination Options modal after selecting {relative}"
    );
}

pub(super) fn click_in_window(world: &mut ApplicationWorld, title: &str, label: &str) {
    let pos = find_run_center_in_window(world, title, label)
        .unwrap_or_else(|| panic!("expected {label:?} inside window {title:?}"));
    world.focus_click(pos);
    world.pump(Vec::new());
}

pub(super) fn find_run_center_in_window(
    world: &ApplicationWorld,
    title: &str,
    label: &str,
) -> Option<[i32; 2]> {
    let (pos, size) = diagnostics::window_geometry(title)?;
    let target = label.replace(' ', "");
    world
        .frame
        .runs
        .iter()
        .find(|run| {
            let c = run.center();
            c[0] >= pos[0]
                && c[0] <= pos[0] + size[0]
                && c[1] >= pos[1]
                && c[1] <= pos[1] + size[1]
                && (run.text == target || run.text.contains(&target))
        })
        .map(|run| diagnostics::pointer_pixels(run.center()))
}

pub(super) fn press_f8(world: &mut ApplicationWorld) {
    #[cfg(target_os = "linux")]
    {
        super::super::super::x11_input::focus_window();
        super::super::super::x11_input::press_keysym(0xffc5);
    }
    #[cfg(not(target_os = "linux"))]
    world.key(ViewportPhysicalKey::F8, false);
    world.pump(Vec::new());
    world.pump(Vec::new());
}

pub(super) fn open_measure(world: &mut ApplicationWorld) {
    if diagnostics::window_geometry("Measure").is_none() {
        world.key(ViewportPhysicalKey::M, false);
        world.pump(Vec::new());
        world.pump(Vec::new());
    }
    assert!(
        diagnostics::window_geometry("Measure").is_some(),
        "expected Measure panel to open"
    );
}

pub(super) fn close_measure(world: &mut ApplicationWorld) {
    if diagnostics::window_geometry("Measure").is_some() {
        click_in_window(world, "Measure", "Done");
        world.pump(Vec::new());
    }
    assert!(
        diagnostics::window_geometry("Measure").is_none(),
        "expected Measure panel to close"
    );
}

pub(super) fn measure_imported_geometry(world: &mut ApplicationWorld) {
    open_measure(world);
    // Pick bottom horizontal rectangle edge off-midpoint: (6 mm, 0 mm) = (0.6, 0.0) cm
    let horiz_px = world.sketch_pixel_of([0.6, 0.0]);
    click_viewport(world, horiz_px);
    let horiz_text = world.window_text("Measure");

    // Pick right vertical rectangle edge off-midpoint: (20 mm, 3 mm) = (2.0, 0.3) cm
    // Second pick adds the two-line angle (90.00 deg) alongside the first pick.
    let vert_px = world.sketch_pixel_of([2.0, 0.3]);
    click_viewport(world, vert_px);
    let pair_text = world.window_text("Measure");

    // Third pick restarts Measure on the vertical edge alone (Length 10.000 mm).
    let vert_only_px = world.sketch_pixel_of([2.0, 0.7]);
    click_viewport(world, vert_only_px);
    let vert_text = world.window_text("Measure");

    // Clear selection and pick circle curve at (33 mm, 5 mm) = (3.3, 0.5) cm.
    clear_measure_selection(world);
    let circle_px = world.sketch_pixel_of([3.3, 0.5]);
    click_viewport(world, circle_px);
    let circle_text = world.window_text("Measure");

    // Clear selection and pick circle center point at (30 mm, 5 mm) = (3.0, 0.5) cm.
    clear_measure_selection(world);
    let center_px = world.sketch_pixel_of([3.0, 0.5]);
    click_viewport(world, center_px);
    let center_text = world.window_text("Measure");

    with_scratch(|s| {
        s.measured_horiz_edge = horiz_text;
        s.measured_vert_edge = vert_text;
        s.measured_corner_pair = pair_text;
        s.measured_circle = circle_text;
        s.measured_circle_center = center_text;
    });
}

fn clear_measure_selection(world: &mut ApplicationWorld) {
    let empty_px = world.sketch_pixel_of([-4.0, 4.0]);
    click_viewport(world, empty_px);
}

fn click_viewport(world: &mut ApplicationWorld, position: [i32; 2]) {
    #[cfg(target_os = "linux")]
    super::super::super::x11_input::click(position);
    #[cfg(not(target_os = "linux"))]
    world.click(position);
    world.pump(Vec::new());
}

pub(super) fn assert_imported_curves_present(world: &mut ApplicationWorld) {
    let geom = world.edited_geometry();
    let (base_lines, base_circles) =
        with_scratch(|s| (s.baseline_line_count, s.baseline_circle_count));
    assert_eq!(
        geom.lines().len(),
        base_lines + 4,
        "expected 4 imported rectangle lines on top of {base_lines}"
    );
    assert_eq!(
        geom.circles().len(),
        base_circles + 1,
        "expected 1 imported circle on top of {base_circles}"
    );
    for line in &geom.lines()[base_lines..] {
        assert!(
            !geom.is_construction(line.id).unwrap(),
            "expected imported rectangle edge to be continuous (non-construction)"
        );
    }
    let circle = &geom.circles()[base_circles];
    assert!(
        !geom.is_construction(circle.id).unwrap(),
        "expected imported circle to be continuous (non-construction)"
    );
}

pub(super) fn assert_no_imported_curves(world: &mut ApplicationWorld) {
    let geom = world.edited_geometry();
    let (base_lines, base_circles) =
        with_scratch(|s| (s.baseline_line_count, s.baseline_circle_count));
    assert_eq!(
        geom.lines().len(),
        base_lines,
        "expected no imported rectangle lines"
    );
    assert_eq!(
        geom.circles().len(),
        base_circles,
        "expected no imported circle"
    );
}
