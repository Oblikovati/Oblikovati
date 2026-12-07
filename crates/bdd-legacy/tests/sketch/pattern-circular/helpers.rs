// SPDX-License-Identifier: GPL-2.0-only
//! Shared fixture, UI, picking, and persistence helpers for `features/sketch/pattern-circular`.
use super::{ApplicationWorld, diagnostics};
use crate::work::HeadWork;
use crate::work_sketch::HeadSketchWork;
use cucumber::given;
use oblikovati_gui::{
    GuiBrowserCircularPattern, GuiSketchCircularPatternAction, GuiSketchCircularPatternStage,
    GuiSketchCircularPatternStatus,
};
use oblikovati_model::sketch::{Sketch2D, SketchEntityId, SketchPatternBoundaryMode};
use oblikovati_viewport::ViewportPhysicalKey;
use std::cell::RefCell;
use std::path::PathBuf;

pub(super) const CIRCULAR_WINDOW: &str = "Circular Pattern###sketch-circular-pattern";

#[derive(Default)]
pub(super) struct PatternCircularMemory {
    pub saved_path: Option<PathBuf>,
    pub active_sketch_name: String,
    pub preview_before: Option<Vec<[f64; 2]>>,
    pub geometry_before: Option<Sketch2D>,
    pub geometry_after: Option<Sketch2D>,
    pub measured_radii: Vec<f64>,
    pub measured_diameters: Vec<f64>,
    pub measured_centers: Vec<[f64; 3]>,
}

thread_local! {
    pub(super) static MEM: RefCell<PatternCircularMemory> =
        RefCell::new(PatternCircularMemory::default());
}

pub(super) fn open_fixture(world: &mut ApplicationWorld, relative: &str, sketch_name: &str) {
    let source = super::super::super::scenario_root().join(relative);
    let file_name = source
        .file_name()
        .expect("fixture file name")
        .to_string_lossy()
        .into_owned();
    let dest = world.scratch_folder().join(file_name);
    std::fs::copy(&source, &dest)
        .unwrap_or_else(|err| panic!("copy fixture {source:?} -> {dest:?}: {err}"));
    MEM.with(|slot| {
        *slot.borrow_mut() = PatternCircularMemory {
            saved_path: Some(dest.clone()),
            active_sketch_name: sketch_name.to_string(),
            ..Default::default()
        };
    });
    if world.app().owner.active_sketch_edit().is_some() {
        let _ = world.app().owner.finish_sketch_edit();
    }
    let document = world
        .app()
        .owner
        .document_host()
        .open_path(&dest, true)
        .unwrap_or_else(|err| panic!("open fixture {dest:?}: {err}"));
    world.pump(Vec::new());
    let sketch_id = {
        let session = world
            .app()
            .owner
            .documents()
            .workspace()
            .session(document)
            .expect("opened fixture session");
        session
            .snapshot()
            .sketches
            .sketches()
            .iter()
            .find(|s| s.name() == sketch_name)
            .unwrap_or_else(|| panic!("expected {sketch_name} in {relative}"))
            .id()
    };
    world
        .app()
        .owner
        .begin_sketch_edit(document, sketch_id)
        .unwrap_or_else(|err| panic!("begin edit {sketch_name} in {relative}: {err}"));
    world.pump(Vec::new());
    world.remember_edited_sketch(Vec::new());
}

#[given(
    regex = r"^a (?:writable )?copy of `(fixtures/cad/(?:sketch-pattern-circular|pattern-circular)/[^`]+\.opd)` is open with (Sketch\d+) being edited(?: in (?:FRONT|RIGHT) view)?$"
)]
fn open_fixture_step(world: &mut ApplicationWorld, relative: String, sketch_name: String) {
    open_fixture(world, &relative, &sketch_name);
}

pub(super) fn dispatch(world: &mut ApplicationWorld, action: GuiSketchCircularPatternAction) {
    world
        .app()
        .owner
        .sketch_circ_pattern(action)
        .expect("circular pattern command");
    world.pump(Vec::new());
}

pub(super) fn open_circular_pattern(world: &mut ApplicationWorld) {
    if world.frame.runs.iter().any(|run| run.text == "Circular") {
        world.click_text("Circular");
    } else {
        dispatch(world, GuiSketchCircularPatternAction::Start);
    }
    assert!(
        world.state().sketch_circular_pattern.is_some(),
        "Circular Pattern dialog did not open"
    );
}

pub(super) fn status(world: &mut ApplicationWorld) -> GuiSketchCircularPatternStatus {
    world
        .state()
        .sketch_circular_pattern
        .clone()
        .expect("Circular Pattern dialog expected open")
}

pub(super) fn browser_circular_patterns(
    world: &mut ApplicationWorld,
) -> Vec<GuiBrowserCircularPattern> {
    world
        .state()
        .browser
        .as_ref()
        .map(|b| b.circular_patterns.clone())
        .unwrap_or_default()
}

pub(super) fn browser_rectangular_pattern_count(world: &mut ApplicationWorld) -> usize {
    world
        .state()
        .browser
        .as_ref()
        .map_or(0, |b| b.rectangular_patterns.len())
}

pub(super) fn open_edit_pattern(world: &mut ApplicationWorld, one_based_ordinal: usize) {
    let rows = browser_circular_patterns(world);
    let row = rows
        .iter()
        .find(|r| r.ordinal == one_based_ordinal)
        .unwrap_or_else(|| {
            rows.last()
                .expect("expected at least one circular pattern in browser")
        })
        .clone();
    dispatch(
        world,
        GuiSketchCircularPatternAction::Edit {
            sketch: row.sketch,
            pattern: row.pattern.id,
        },
    );
    assert!(
        world.state().sketch_circular_pattern.is_some(),
        "Edit Pattern dialog did not open"
    );
}

pub(super) fn select_browser_pattern(world: &mut ApplicationWorld, one_based_ordinal: usize) {
    let rows = browser_circular_patterns(world);
    let row = rows
        .iter()
        .find(|r| r.ordinal == one_based_ordinal)
        .unwrap_or_else(|| rows.last().expect("expected circular pattern"))
        .clone();
    dispatch(
        world,
        GuiSketchCircularPatternAction::SelectBrowserEntry {
            sketch: row.sketch,
            pattern: row.pattern.id,
        },
    );
}

pub(super) fn ensure_expanded(world: &mut ApplicationWorld) {
    if !status(world).expanded {
        dispatch(world, GuiSketchCircularPatternAction::ToggleExpanded);
    }
    assert!(status(world).expanded, "expected expanded options");
}

pub(super) fn pick_circle(world: &mut ApplicationWorld, index: usize) {
    if status(world).stage != GuiSketchCircularPatternStage::Geometry {
        dispatch(world, GuiSketchCircularPatternAction::SelectGeometry);
    }
    let geom = world.edited_geometry();
    let circle = &geom.circles()[index];
    let center = geom.point(circle.center).expect("circle center").position;
    let px = world.sketch_pixel_of([center[0] + circle.radius, center[1]]);
    world.sketch_click(px);
    world.pump(Vec::new());
}

pub(super) fn pick_ellipse(world: &mut ApplicationWorld, index: usize) {
    if status(world).stage != GuiSketchCircularPatternStage::Geometry {
        dispatch(world, GuiSketchCircularPatternAction::SelectGeometry);
    }
    let geom = world.edited_geometry();
    let ellipse = &geom.ellipses()[index];
    let center = geom
        .point(ellipse.center())
        .expect("ellipse center")
        .position;
    let [major, _] = ellipse.radii();
    let axis = ellipse.major_axis();
    let px = world.sketch_pixel_of([center[0] + axis[0] * major, center[1] + axis[1] * major]);
    world.sketch_click(px);
    world.pump(Vec::new());
}

pub(super) fn pick_independent_line(world: &mut ApplicationWorld) -> SketchEntityId {
    if status(world).stage != GuiSketchCircularPatternStage::Geometry {
        dispatch(world, GuiSketchCircularPatternAction::SelectGeometry);
    }
    let geom = world.edited_geometry();
    let line = geom
        .lines()
        .iter()
        .find(|l| {
            let a = geom.point(l.endpoints[0]).expect("p0").position;
            let b = geom.point(l.endpoints[1]).expect("p1").position;
            (a[1] + 3.0).abs() < 0.2 && (b[1] + 3.0).abs() < 0.2
        })
        .unwrap_or_else(|| geom.lines().last().expect("expected line"));
    let a = geom.point(line.endpoints[0]).expect("p0").position;
    let b = geom.point(line.endpoints[1]).expect("p1").position;
    let id = line.id;
    let px = world.sketch_pixel_of([(a[0] + b[0]) * 0.5, (a[1] + b[1]) * 0.5]);
    world.sketch_click(px);
    world.pump(Vec::new());
    id
}

pub(super) fn pick_axis(world: &mut ApplicationWorld, point: [f64; 2]) {
    dispatch(world, GuiSketchCircularPatternAction::SelectAxis);
    let px = world.sketch_pixel_of(point);
    world.sketch_click(px);
    world.pump(Vec::new());
    assert!(status(world).has_axis, "Axis selection did not register");
}

pub(super) fn pick_boundary(world: &mut ApplicationWorld, point: [f64; 2]) {
    ensure_expanded(world);
    dispatch(world, GuiSketchCircularPatternAction::SelectBoundary);
    let px = world.sketch_pixel_of(point);
    world.sketch_click(px);
    world.pump(Vec::new());
    assert!(
        status(world).has_boundary,
        "Boundary selection did not register at {point:?}"
    );
}

pub(super) fn pick_base_point(world: &mut ApplicationWorld, point: [f64; 2]) {
    ensure_expanded(world);
    dispatch(world, GuiSketchCircularPatternAction::SelectBasePoint);
    let px = world.sketch_pixel_of(point);
    world.sketch_click(px);
    world.pump(Vec::new());
    assert!(status(world).has_base_point, "Base point did not register");
}

pub(super) fn click_suppress_at(world: &mut ApplicationWorld, point: [f64; 2]) {
    ensure_expanded(world);
    dispatch(world, GuiSketchCircularPatternAction::SelectSuppress);
    let px = world.sketch_pixel_of(point);
    world.sketch_click(px);
    world.pump(Vec::new());
}

pub(super) fn set_count(world: &mut ApplicationWorld, text: &str) {
    dispatch(
        world,
        GuiSketchCircularPatternAction::SetCount(text.to_string()),
    );
}

pub(super) fn set_angle(world: &mut ApplicationWorld, text: &str) {
    dispatch(
        world,
        GuiSketchCircularPatternAction::SetAngle(text.to_string()),
    );
}

pub(super) fn click_ok(world: &mut ApplicationWorld) {
    if world.state().sketch_circular_pattern.is_some() {
        let at = diagnostics::pointer_pixels(world.run_in_window(CIRCULAR_WINDOW, "OK").center());
        world.click(at);
        world.pump(Vec::new());
    }
}

pub(super) fn click_cancel(world: &mut ApplicationWorld) {
    if world.state().sketch_circular_pattern.is_some() {
        let at =
            diagnostics::pointer_pixels(world.run_in_window(CIRCULAR_WINDOW, "Cancel").center());
        world.click(at);
        world.pump(Vec::new());
    }
}

pub(super) fn dismiss_warning(world: &mut ApplicationWorld) {
    dispatch(world, GuiSketchCircularPatternAction::DismissRangeWarning);
}

pub(super) fn set_boundary_mode(world: &mut ApplicationWorld, mode: SketchPatternBoundaryMode) {
    ensure_expanded(world);
    dispatch(world, GuiSketchCircularPatternAction::SetBoundaryMode(mode));
}

pub(super) fn interior_point(world: &mut ApplicationWorld) -> [f64; 2] {
    let geom = world.edited_geometry();
    geom.points()
        .iter()
        .find(|p| p.position[0].abs() < 0.5 && (p.position[1] - 0.1).abs() < 0.05)
        .map(|p| p.position)
        .unwrap_or([0.0, 0.1])
}

pub(super) fn preview_circle_centers(world: &mut ApplicationWorld) -> Vec<[f64; 2]> {
    let Some(oblikovati_viewport::ViewportSketchPreview::Resolved { geometry, .. }) =
        world.app().owner.sketch_preview()
    else {
        return Vec::new();
    };
    let mut centers: Vec<[f64; 2]> = geometry
        .circles()
        .iter()
        .filter_map(|c| Some(geometry.point(c.center).ok()?.position))
        .collect();
    centers.sort_by(|a, b| a[0].total_cmp(&b[0]).then(a[1].total_cmp(&b[1])));
    centers
}

pub(super) fn finish_and_save(world: &mut ApplicationWorld) {
    if world.app().owner.active_sketch_edit().is_some() {
        world
            .app()
            .owner
            .finish_sketch_edit()
            .expect("finish sketch edit");
        world.pump(Vec::new());
    }
    world.key(ViewportPhysicalKey::S, true);
    world.pump(Vec::new());
    if let Some(path) = MEM.with(|m| m.borrow().saved_path.clone()) {
        let doc = world.state().document.expect("active document");
        world
            .app()
            .owner
            .document_host()
            .save_as_path(doc, &path)
            .expect("save working native document");
        world.pump(Vec::new());
    }
}

pub(super) fn close_active_document(world: &mut ApplicationWorld) {
    if let Some(doc) = world.state().document {
        let _ =
            world
                .app()
                .owner
                .close_document_from_gui(&oblikovati_api::wire::CloseDocumentArgs {
                    id: doc,
                    force: true,
                });
        world.pump(Vec::new());
    }
}

pub(super) fn close_and_reopen_saved(world: &mut ApplicationWorld) {
    let (path, sketch_name) = MEM.with(|m| {
        let b = m.borrow();
        (
            b.saved_path.clone().expect("saved path"),
            b.active_sketch_name.clone(),
        )
    });
    close_active_document(world);
    let document = world
        .app()
        .owner
        .document_host()
        .open_path(&path, true)
        .expect("reopen saved part from disk");
    world.pump(Vec::new());
    let sketch_id = {
        let session = world
            .app()
            .owner
            .documents()
            .workspace()
            .session(document)
            .expect("reopened session");
        session
            .snapshot()
            .sketches
            .sketches()
            .iter()
            .find(|s| s.name() == sketch_name)
            .expect("reopened sketch")
            .id()
    };
    world
        .app()
        .owner
        .begin_sketch_edit(document, sketch_id)
        .expect("begin edit reopened sketch");
    world.pump(Vec::new());
}

pub(super) fn create_pattern1_and_pattern2_base(
    world: &mut ApplicationWorld,
    boundary_mode: SketchPatternBoundaryMode,
) {
    // Pattern1: independent horizontal line about origin
    open_circular_pattern(world);
    pick_independent_line(world);
    pick_axis(world, [0.0, 0.0]);
    click_ok(world);
    // Pattern2: crossing circle about separate interior point, rectangle as Boundary
    let center = interior_point(world);
    open_circular_pattern(world);
    pick_circle(world, 0);
    pick_axis(world, center);
    pick_boundary(world, [0.0, 0.0]);
    set_boundary_mode(world, boundary_mode);
}
