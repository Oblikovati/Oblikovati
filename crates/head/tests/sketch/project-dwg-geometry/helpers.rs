// SPDX-License-Identifier: GPL-2.0-only
//! Shared native UI helpers for `features/sketch/project-dwg-geometry` scenarios.
use super::super::super::{ApplicationWorld, diagnostics};
use crate::work_sketch::HeadSketchWork;
use oblikovati_gui::{
    GuiAcadImportUnit, GuiAcadUnitMode, GuiSketchProjectGeometryAction,
    GuiSketchProjectGeometryMode, PROJECT_DWG_MINI_TOOLBAR_TITLE,
};
use oblikovati_model::sketch::SketchEntityConstraintState;
use std::cell::RefCell;

pub(super) const EMPTY_RIGHT_FIXTURE: &str = "fixtures/cad/empty-planar-sketch-right.opd";
pub(super) const INELIGIBLE_DXF_FIXTURE: &str =
    "fixtures/cad/project-dwg-geometry/ineligible-rectangle-mm.dxf";
const FILE_PICKER_TITLE: &str = "Open";
const OPTIONS_TITLE: &str = "Import Destination Options";

#[derive(Default)]
pub(super) struct ProjectDwgScratch {
    pub baseline_line_count: usize,
    pub baseline_arc_count: usize,
    pub baseline_circle_count: usize,
    pub baseline_point_count: usize,
    pub baseline_projected_count: usize,
}

thread_local! {
    static SCRATCH: RefCell<ProjectDwgScratch> = RefCell::new(ProjectDwgScratch::default());
}

fn current_projected_count(world: &mut ApplicationWorld) -> usize {
    let edit = world
        .app()
        .owner
        .active_sketch_edit()
        .expect("expected active sketch edit");
    let session = world
        .app()
        .owner
        .documents()
        .workspace()
        .session(edit.document)
        .expect("expected active document session");
    session
        .snapshot()
        .sketch_entity_constraint_states(edit.sketch, None)
        .expect("expected sketch entity constraint states")
        .values()
        .filter(|state| **state == SketchEntityConstraintState::Projected)
        .count()
}

pub(super) fn snapshot_baseline(world: &mut ApplicationWorld) {
    let geom = world.edited_geometry();
    let projected = current_projected_count(world);
    SCRATCH.with(|cell| {
        *cell.borrow_mut() = ProjectDwgScratch {
            baseline_line_count: geom.lines().len(),
            baseline_arc_count: geom.arcs().len(),
            baseline_circle_count: geom.circles().len(),
            baseline_point_count: geom.points().len(),
            baseline_projected_count: projected,
        };
    });
}

pub(super) fn baseline() -> (usize, usize, usize, usize, usize) {
    SCRATCH.with(|cell| {
        let s = cell.borrow();
        (
            s.baseline_line_count,
            s.baseline_arc_count,
            s.baseline_circle_count,
            s.baseline_point_count,
            s.baseline_projected_count,
        )
    })
}

pub(super) fn open_empty_right_sketch1(world: &mut ApplicationWorld) {
    let source = super::super::super::scenario_root().join(EMPTY_RIGHT_FIXTURE);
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
    world.expect_ready();
    snapshot_baseline(world);
}

pub(super) fn import_dxf_converted_mm(world: &mut ApplicationWorld, relative: &str) {
    click_acad_ribbon(world);
    assert!(
        diagnostics::window_geometry(FILE_PICKER_TITLE).is_some(),
        "expected Open file picker after clicking ACAD"
    );
    let full = super::super::super::scenario_root().join(relative);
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
    click_in_window(world, OPTIONS_TITLE, "Specify Units");
    let state = world.state().sketch_acad_import;
    assert_eq!(state.unit_mode, GuiAcadUnitMode::Specify);
    assert_eq!(state.specified_unit, GuiAcadImportUnit::Millimeters);
    click_in_window(world, OPTIONS_TITLE, "Finish");
    world.pump(Vec::new());
    world.pump(Vec::new());
    assert_eq!(
        world.edited_geometry().lines().len(),
        4,
        "expected 4 converted rectangle lines from {relative}"
    );
    snapshot_baseline(world);
}

pub(super) fn invoke_project_dwg(world: &mut ApplicationWorld) {
    world
        .app()
        .owner
        .sketch_project_geometry_from_gui(GuiSketchProjectGeometryAction::OpenProjectionFlyout)
        .expect("open projection flyout");
    world.pump(Vec::new());
    world.click_text("Project DWG Geometry");
    world.pump(Vec::new());
    world.pump(Vec::new());
    assert!(
        matches!(
            world.state().sketch_project_geometry,
            Some(GuiSketchProjectGeometryMode::ProjectDwg(status)) if !status.has_eligible_underlay
        ),
        "expected Project DWG Geometry active without an eligible underlay"
    );
    assert!(
        diagnostics::window_geometry(PROJECT_DWG_MINI_TOOLBAR_TITLE).is_some(),
        "expected Project DWG Geometry mini-toolbar window"
    );
}

pub(super) fn click_mini_toolbar(world: &mut ApplicationWorld, label: &str) {
    click_in_window(world, PROJECT_DWG_MINI_TOOLBAR_TITLE, label);
    world.pump(Vec::new());
}

pub(super) fn click_viewport(world: &mut ApplicationWorld, position: [i32; 2]) {
    #[cfg(target_os = "linux")]
    super::super::super::x11_input::click(position);
    #[cfg(not(target_os = "linux"))]
    world.click(position);
    world.pump(Vec::new());
}

pub(super) fn assert_no_projection_added(world: &mut ApplicationWorld) {
    let geom = world.edited_geometry();
    let (lines, arcs, circles, points, projected) = baseline();
    assert_eq!(geom.lines().len(), lines, "expected no projected lines");
    assert_eq!(geom.arcs().len(), arcs, "expected no projected arcs");
    assert_eq!(
        geom.circles().len(),
        circles,
        "expected no projected circles"
    );
    assert_eq!(geom.points().len(), points, "expected no projected points");
    assert_eq!(
        current_projected_count(world),
        projected,
        "expected no newly projected sketch entities"
    );
}

pub(super) fn assert_toolbar_closed_without_projection(world: &mut ApplicationWorld) {
    assert!(
        world.state().sketch_project_geometry.is_none(),
        "expected Project DWG Geometry tool to close"
    );
    assert!(
        diagnostics::window_geometry(PROJECT_DWG_MINI_TOOLBAR_TITLE).is_none(),
        "expected Project DWG Geometry mini-toolbar to close"
    );
    assert_no_projection_added(world);
}

fn click_acad_ribbon(world: &mut ApplicationWorld) {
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

fn click_in_window(world: &mut ApplicationWorld, title: &str, label: &str) {
    let pos = find_run_center_in_window(world, title, label)
        .unwrap_or_else(|| panic!("expected {label:?} inside window {title:?}"));
    world.focus_click(pos);
    world.pump(Vec::new());
}

fn find_run_center_in_window(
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
