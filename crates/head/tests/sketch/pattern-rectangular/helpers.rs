// SPDX-License-Identifier: GPL-2.0-only
//! Shared helpers for 2D Sketch `pattern-rectangular` native window BDD scenarios.
use super::super::super::{ApplicationWorld, diagnostics, scenario_root};
use crate::{HeadWindow, work_sketch::HeadSketchWork};
use oblikovati_api::wire::{CloseDocumentArgs, SaveDocumentAsArgs};
use oblikovati_model::{
    document_sketch::DocumentSketchId,
    sketch::{Sketch2D, SketchEntityId, SketchPlane},
};
use oblikovati_viewport::{
    ViewportButton, ViewportEvent, ViewportInput, ViewportModifiers, ViewportPhysicalKey,
};
use std::{cell::RefCell, path::PathBuf};

pub(super) const PATTERN_WIN: &str = "Rectangular Pattern";
pub(super) const WARNING_WIN: &str = "Rectangular Pattern Warning";

#[derive(Default)]
pub(super) struct PatternMem {
    pub writable_path: Option<PathBuf>,
    pub preview_positions_before: Vec<[f64; 2]>,
}

thread_local! {
    pub(super) static PATTERN_MEM: RefCell<PatternMem> = RefCell::new(PatternMem::default());
}

pub(super) fn reset_mem() {
    PATTERN_MEM.with(|m| *m.borrow_mut() = PatternMem::default());
}

pub(super) fn open_fixture(world: &mut ApplicationWorld, relative: &str) {
    reset_mem();
    let src = scenario_root().join(relative);
    let file_name = src
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("fixture.opd");
    let dst = world.scratch_folder().join(file_name);
    std::fs::copy(&src, &dst).expect("copy pattern-rectangular fixture");
    if world.app().owner.active_sketch_edit().is_some() {
        let _ = world.app().owner.finish_sketch_edit();
    }
    let doc = world
        .app()
        .owner
        .document_host()
        .open_path(&dst, true)
        .expect("open pattern-rectangular fixture");
    PATTERN_MEM.with(|m| m.borrow_mut().writable_path = Some(dst));
    world.pump(Vec::new());
    let sketch_id = first_sketch_id(world, doc);
    world
        .app()
        .owner
        .begin_sketch_edit(doc, sketch_id)
        .expect("begin Sketch1 edit");
    world.pump(Vec::new());
    world.remember_edited_sketch(Vec::new());
    zoom_all(world);
}

pub(super) fn zoom_all(world: &mut ApplicationWorld) {
    use oblikovati_automation::PartViewDisplayAccess;
    let sketch = sketch_geometry(world);
    let mut max_coord = 4.0_f64;
    for pt in sketch.points() {
        max_coord = max_coord
            .max(pt.position[0].abs())
            .max(pt.position[1].abs());
    }
    for c in sketch.circles() {
        if let Ok(center) = sketch.point(c.center) {
            max_coord = max_coord
                .max(center.position[0].abs() + c.radius)
                .max(center.position[1].abs() + c.radius);
        }
    }
    let mut display = crate::part_view_display::WindowPartViewDisplay(&mut world.app().window);
    if let Ok(mut camera) = display.camera() {
        camera.scale = (max_coord * 3.5).max(16.0);
        let _ = display.apply(&camera);
    }
    world.pump(Vec::new());
}

pub(super) fn pattern_overlay(
    world: &mut ApplicationWorld,
) -> oblikovati_gui::GuiSketchPatternOverlay {
    let app = world.app();
    app.owner.projected_sketch_pattern_overlay(&app.window)
}

pub(super) fn first_sketch_id(world: &mut ApplicationWorld, doc: u64) -> DocumentSketchId {
    let session = world
        .app()
        .owner
        .documents()
        .workspace()
        .session(doc)
        .expect("session");
    session
        .snapshot()
        .sketches
        .sketches()
        .first()
        .expect("Sketch1")
        .id()
}

pub(super) fn active_doc_sketch(
    world: &mut ApplicationWorld,
) -> (u64, DocumentSketchId, SketchPlane) {
    let edit = world
        .app()
        .owner
        .active_sketch_edit()
        .expect("active sketch edit");
    (edit.document, edit.sketch, edit.plane)
}

pub(super) fn sketch_geometry(world: &mut ApplicationWorld) -> Sketch2D {
    let (doc, sketch, _) = active_doc_sketch(world);
    world
        .app()
        .owner
        .documents()
        .workspace()
        .session(doc)
        .expect("session")
        .snapshot()
        .sketches
        .get(sketch)
        .expect("sketch")
        .geometry()
        .clone()
}

pub(super) fn open_pattern_dialog(world: &mut ApplicationWorld) {
    if diagnostics::window_geometry(PATTERN_WIN).is_some() {
        return;
    }
    world.click_text("Sketch");
    world.pump(Vec::new());
    let pattern_label = super::super::super::rendered_label_center("Pattern");
    world.click([pattern_label[0], pattern_label[1] - 35]);
    world.pump(Vec::new());
    world.click_text("Rectangular");
    world.pump(Vec::new());
    world.pump(Vec::new());
    assert!(
        diagnostics::window_geometry(PATTERN_WIN).is_some(),
        "expected Rectangular Pattern dialog to open"
    );
}

pub(super) fn open_edit_pattern(world: &mut ApplicationWorld, ordinal: usize) {
    let label = format!("Rectangular Pattern{ordinal}");
    let pos = super::super::super::rendered_label_center(&label);
    let events = [true, false]
        .map(|pressed| {
            ViewportEvent::Input(ViewportInput::Button {
                button: ViewportButton::Right,
                pressed,
                position: pos,
                modifiers: ViewportModifiers::default(),
            })
        })
        .into_iter()
        .collect();
    world.pump(events);
    world.pump(Vec::new());
    world.click_text("Edit Pattern");
    world.pump(Vec::new());
    world.pump(Vec::new());
    assert!(
        diagnostics::window_geometry(PATTERN_WIN).is_some(),
        "expected Edit Pattern dialog to open for {label}"
    );
}

pub(super) fn squeeze(s: &str) -> String {
    s.chars().filter(|c| !c.is_whitespace()).collect()
}

pub(super) fn has_window_text(world: &mut ApplicationWorld, win: &str, needle: &str) -> bool {
    squeeze(&world.window_text(win)).contains(&squeeze(needle))
}

pub(super) fn assert_window_has(world: &mut ApplicationWorld, win: &str, needles: &[&str]) {
    let text = squeeze(&world.window_text(win));
    for needle in needles {
        assert!(
            text.contains(&squeeze(needle)),
            "expected {needle:?} in {win:?}, saw: {text}"
        );
    }
}

pub(super) fn run_center_in_window(win: &str, label: &str) -> [f32; 2] {
    let (pos, size) =
        diagnostics::window_geometry(win).unwrap_or_else(|| panic!("expected window {win:?}"));
    let wanted = squeeze(label);
    let frame = diagnostics::rendered_frame();
    frame
        .runs
        .iter()
        .filter(|r| squeeze(&r.text) == wanted)
        .find(|r| {
            let c = r.center();
            c[0] >= pos[0] && c[0] <= pos[0] + size[0] && c[1] >= pos[1] && c[1] <= pos[1] + size[1]
        })
        .map(|r| r.center())
        .unwrap_or_else(|| {
            let shown: Vec<_> = frame
                .runs
                .iter()
                .filter(|r| {
                    let c = r.center();
                    c[0] >= pos[0]
                        && c[0] <= pos[0] + size[0]
                        && c[1] >= pos[1]
                        && c[1] <= pos[1] + size[1]
                })
                .map(|r| r.text.as_str())
                .collect();
            panic!("expected {label:?} in window {win:?}, which shows {shown:?}")
        })
}

pub(super) fn click_dialog(world: &mut ApplicationWorld, label: &str) {
    let center = run_center_in_window(PATTERN_WIN, label);
    world.click(diagnostics::pointer_pixels(center));
    world.pump(Vec::new());
    world.pump(Vec::new());
}

pub(super) fn click_warning_ok(world: &mut ApplicationWorld) {
    assert!(
        diagnostics::window_geometry(WARNING_WIN).is_some(),
        "expected range warning modal to be open"
    );
    let center = run_center_in_window(WARNING_WIN, "OK");
    world.click(diagnostics::pointer_pixels(center));
    world.pump(Vec::new());
    world.pump(Vec::new());
}

pub(super) fn expand_options(world: &mut ApplicationWorld) {
    if has_window_text(world, PATTERN_WIN, "Options >>") {
        click_dialog(world, "Options >>");
    }
}

pub(super) fn set_field(world: &mut ApplicationWorld, label: &str, value: &str) {
    let center = run_center_in_window(PATTERN_WIN, label);
    let px = diagnostics::pointer_pixels([center[0], center[1] + 22.0]);
    world.click(px);
    world.pump(Vec::new());
    world.key(ViewportPhysicalKey::A, true);
    world.pump(Vec::new());
    world.key(ViewportPhysicalKey::Backspace, false);
    world.pump(Vec::new());
    world.type_text(value);
    world.pump(Vec::new());
    world.key(ViewportPhysicalKey::Tab, false);
    world.pump(Vec::new());
    world.pump(Vec::new());
}

pub(super) fn sketch_pixel(world: &mut ApplicationWorld, pt_cm: [f64; 2]) -> [i32; 2] {
    let (_, _, plane) = active_doc_sketch(world);
    world
        .app()
        .window
        .sketch_pixel(plane, pt_cm)
        .expect("project sketch point to pixel")
}

pub(super) fn pick_sketch_cm(world: &mut ApplicationWorld, pt_cm: [f64; 2]) {
    let px = sketch_pixel(world, pt_cm);
    world.sketch_click(px);
    world.pump(Vec::new());
    world.pump(Vec::new());
}

pub(super) fn right_click_sketch_cm(world: &mut ApplicationWorld, pt_cm: [f64; 2]) {
    let px = sketch_pixel(world, pt_cm);
    let events = [true, false]
        .map(|pressed| {
            ViewportEvent::Input(ViewportInput::Button {
                button: ViewportButton::Right,
                pressed,
                position: px,
                modifiers: ViewportModifiers::default(),
            })
        })
        .into_iter()
        .collect();
    world.pump(events);
    world.pump(Vec::new());
    world.pump(Vec::new());
}

pub(super) fn pick_circle_by_id(world: &mut ApplicationWorld, id: SketchEntityId) {
    let g = sketch_geometry(world);
    let c = g.circle(id).expect("circle");
    let center = g.point(c.center).expect("center").position;
    pick_sketch_cm(world, [center[0], center[1] + c.radius]);
}

pub(super) fn pick_line_by_id(world: &mut ApplicationWorld, id: SketchEntityId) {
    let g = sketch_geometry(world);
    let l = g.line(id).expect("line");
    let a = g.point(l.endpoints[0]).expect("start").position;
    let b = g.point(l.endpoints[1]).expect("end").position;
    pick_sketch_cm(world, [0.5 * (a[0] + b[0]), 0.5 * (a[1] + b[1])]);
}

pub(super) fn select_direction(world: &mut ApplicationWorld, axis: usize, line_id: SketchEntityId) {
    let label = if axis == 0 {
        "Direction 1"
    } else {
        "Direction 2"
    };
    if has_window_text(world, PATTERN_WIN, &format!("{label} (Set)")) {
        click_dialog(world, &format!("{label} (Set)"));
    } else {
        click_dialog(world, label);
    }
    pick_line_by_id(world, line_id);
}

pub(super) fn find_circle_near(g: &Sketch2D, pos_cm: [f64; 2], tol_cm: f64) -> SketchEntityId {
    g.circles()
        .iter()
        .find(|c| {
            g.point(c.center).is_ok_and(|p| {
                (p.position[0] - pos_cm[0]).hypot(p.position[1] - pos_cm[1]) <= tol_cm
            })
        })
        .map(|c| c.id)
        .unwrap_or_else(|| panic!("expected circle near {pos_cm:?}"))
}

pub(super) fn find_line_by_dir(g: &Sketch2D, dir: [f64; 2], tol: f64) -> SketchEntityId {
    g.lines()
        .iter()
        .find(|l| {
            let Ok(a) = g.point(l.endpoints[0]) else {
                return false;
            };
            let Ok(b) = g.point(l.endpoints[1]) else {
                return false;
            };
            let dx = b.position[0] - a.position[0];
            let dy = b.position[1] - a.position[1];
            let len = dx.hypot(dy);
            if len <= 1e-9 {
                return false;
            }
            let dot = ((dx / len) * dir[0] + (dy / len) * dir[1]).abs();
            (1.0 - dot) <= tol
        })
        .map(|l| l.id)
        .unwrap_or_else(|| panic!("expected line with direction {dir:?}"))
}

pub(super) fn preview_circle_centers(world: &mut ApplicationWorld) -> Vec<[f64; 2]> {
    let Some(oblikovati_viewport::ViewportSketchPreview::Resolved { geometry, .. }) =
        world.app().owner.sketch_preview()
    else {
        return Vec::new();
    };
    geometry
        .circles()
        .iter()
        .filter_map(|c| geometry.point(c.center).ok().map(|p| p.position))
        .collect()
}

pub(super) fn finish_save_close_reopen(world: &mut ApplicationWorld, re_edit: bool) {
    let _ = world.app().owner.finish_sketch_edit();
    world.pump(Vec::new());
    let path = PATTERN_MEM.with(|m| m.borrow().writable_path.clone().expect("writable path"));
    let doc = world.active_id();
    oblikovati_api::client::Client::new(world.app().owner.document_host())
        .documents()
        .save_as(&SaveDocumentAsArgs {
            document: doc,
            new_full_document_name: path.to_string_lossy().into_owned(),
        })
        .expect("save part");
    world.pump(Vec::new());
    oblikovati_api::client::Client::new(world.app().owner.document_host())
        .documents()
        .close(&CloseDocumentArgs {
            id: doc,
            force: true,
        })
        .expect("close part");
    world.pump(Vec::new());
    if re_edit {
        let reopened = world
            .app()
            .owner
            .document_host()
            .open_path(&path, true)
            .expect("reopen saved part");
        world.pump(Vec::new());
        let sketch_id = first_sketch_id(world, reopened);
        world
            .app()
            .owner
            .begin_sketch_edit(reopened, sketch_id)
            .expect("re-edit Sketch1");
        world.pump(Vec::new());
        world.remember_edited_sketch(Vec::new());
        zoom_all(world);
    }
}

pub(super) fn start_measure(world: &mut ApplicationWorld) {
    zoom_all(world);
    let _ = world
        .app()
        .owner
        .inspect_from_gui(oblikovati_gui::GuiInspectAction::FinishMeasure);
    world.pump(Vec::new());
    let _ = world
        .app()
        .owner
        .inspect_from_gui(oblikovati_gui::GuiInspectAction::StartMeasure);
    world.pump(Vec::new());
    world.pump(Vec::new());
}

pub(super) fn measure_rows(world: &mut ApplicationWorld) -> Vec<String> {
    world.state().measure.map(|m| m.rows).unwrap_or_default()
}
