// SPDX-License-Identifier: GPL-2.0-only
//! Shared fixture, path picking, glyph bounds, and Geometry-Text UI helpers.
use super::super::super::{ApplicationWorld, diagnostics, x11_input};
use crate::{HeadWindow as _, work_sketch::HeadSketchWork as _};
use oblikovati_api::types::{
    Color, OVERRIDE_COLOR_SOURCE, RIGHT_VIEW_ORIENTATION, SketchTextRun, TEXT_ALIGN_CENTER,
    TEXT_ALIGN_LEFT, TEXT_ALIGN_RIGHT,
};
use oblikovati_automation::PartViewDisplayAccess as _;
use oblikovati_gui::{GuiSketchGeometryTextAction, GuiSketchGeometryTextDraft, GuiSketchTool};
use oblikovati_martensite::planar_curve::sketch::{SketchSamplingOptionsV1, sample_geometry_text};
use oblikovati_model::sketch::{
    GeometryTextCharacterRun, GeometryTextDirection, SketchEntityId, SketchText2D,
};
use std::cell::RefCell;

thread_local! {
    pub(super) static OBSERVED_BOUNDS: RefCell<Option<[f64; 4]>> = const { RefCell::new(None) };
    pub(super) static OBSERVED_TEXT_SNAPSHOT: RefCell<Option<Vec<SketchText2D>>> = const { RefCell::new(None) };
    pub(super) static OBSERVED_HISTORY_STATES: RefCell<Vec<Option<GeometryTextDirection>>> = const { RefCell::new(Vec::new()) };
    pub(super) static OBSERVED_SAVED_PATH: RefCell<Option<std::path::PathBuf>> = const { RefCell::new(None) };
    pub(super) static OBSERVED_DOF_COUNT: RefCell<Option<usize>> = const { RefCell::new(None) };
}

pub(super) fn reset_observations() {
    OBSERVED_BOUNDS.with(|b| *b.borrow_mut() = None);
    OBSERVED_TEXT_SNAPSHOT.with(|s| *s.borrow_mut() = None);
    OBSERVED_HISTORY_STATES.with(|h| h.borrow_mut().clear());
    OBSERVED_SAVED_PATH.with(|p| *p.borrow_mut() = None);
    OBSERVED_DOF_COUNT.with(|d| *d.borrow_mut() = None);
}

pub(super) fn open_geometry_text_fixture(
    world: &mut ApplicationWorld,
    relative: &str,
    sketch_name: &str,
) {
    reset_observations();
    let source = super::super::super::scenario_root().join(relative);
    let file_name = source
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("fixture.opd");
    let dest = world.scratch_folder().join(file_name);
    std::fs::copy(&source, &dest)
        .unwrap_or_else(|err| panic!("copy fixture {source:?} -> {dest:?}: {err}"));
    open_opd_and_edit_sketch(world, &dest, sketch_name);
}

pub(super) fn open_opd_and_edit_sketch(
    world: &mut ApplicationWorld,
    path: &std::path::Path,
    sketch_name: &str,
) {
    if world.app().owner.active_sketch_edit().is_some() {
        let _ = world.app().owner.finish_sketch_edit();
    }
    let document = world
        .app()
        .owner
        .document_host()
        .open_path(path, true)
        .unwrap_or_else(|err| panic!("open {path:?}: {err}"));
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
            .unwrap_or_else(|| panic!("expected {sketch_name} in {path:?}"))
            .id()
    };
    world
        .app()
        .owner
        .begin_sketch_edit(document, sketch_id)
        .unwrap_or_else(|err| panic!("begin edit {sketch_name}: {err}"));
    world.pump(Vec::new());
    orient_right_view(world);
    world.remember_edited_sketch(Vec::new());
}

pub(super) fn orient_right_view(world: &mut ApplicationWorld) {
    let mut display = crate::part_view_display::WindowPartViewDisplay(&mut world.app().window);
    if let Ok(current) = display.camera()
        && let Ok(right) = display.orient(&current, RIGHT_VIEW_ORIENTATION)
    {
        let _ = display.apply(&right);
    }
    let _ = world
        .app()
        .window
        .native
        .view
        .navigate(oblikovati_viewport::ViewportNavigation::Fit { margin: 0.25 });
    world.pump(Vec::new());
    world.pump(Vec::new());
}

pub(super) fn horizontal_line_id(world: &mut ApplicationWorld) -> SketchEntityId {
    let geom = world.edited_geometry();
    geom.lines()
        .iter()
        .find(|line| {
            let p0 = geom.point(line.endpoints[0]).unwrap().position;
            let p1 = geom.point(line.endpoints[1]).unwrap().position;
            (p0[1] - p1[1]).abs() < 1e-4
        })
        .expect("expected horizontal line in fixture")
        .id
}

pub(super) fn oblique_line_id(world: &mut ApplicationWorld) -> SketchEntityId {
    let geom = world.edited_geometry();
    geom.lines()
        .iter()
        .find(|line| {
            let p0 = geom.point(line.endpoints[0]).unwrap().position;
            let p1 = geom.point(line.endpoints[1]).unwrap().position;
            (p0[1] - p1[1]).abs() > 1e-3
        })
        .expect("expected oblique line in fixture")
        .id
}

pub(super) fn upper_arc_id(world: &mut ApplicationWorld) -> SketchEntityId {
    let geom = world.edited_geometry();
    geom.arcs()
        .first()
        .expect("expected upper arc in fixture")
        .id
}

pub(super) fn path_midpoint_pixel(world: &mut ApplicationWorld, path: SketchEntityId) -> [i32; 2] {
    let edit = world.app().owner.active_sketch_edit().unwrap();
    let geom = world.edited_geometry();
    let pt = if let Ok(line) = geom.line(path) {
        let p0 = geom.point(line.endpoints[0]).unwrap().position;
        let p1 = geom.point(line.endpoints[1]).unwrap().position;
        // Sample at 25% along the segment so a midpoint point-on-line fixture (e.g. (2,3)) is never hit instead.
        [
            p0[0] + (p1[0] - p0[0]) * 0.25,
            p0[1] + (p1[1] - p0[1]) * 0.25,
        ]
    } else if let Ok(arc) = geom.arc(path) {
        let center = geom.point(arc.center).unwrap().position;
        let start = geom.point(arc.start).unwrap().position;
        let r = (start[0] - center[0]).hypot(start[1] - center[1]);
        [center[0], center[1] + r]
    } else {
        panic!("expected line or arc {path:?}");
    };
    world.app().window.sketch_pixel(edit.plane, pt).unwrap()
}

pub(super) fn start_geometry_text(world: &mut ApplicationWorld) {
    world
        .app()
        .owner
        .place_sketch_tool_from_gui(GuiSketchTool::GeometryText)
        .expect("start Geometry Text tool");
    world.pump(Vec::new());
}

pub(super) fn click_path(world: &mut ApplicationWorld, path: SketchEntityId) {
    let pixel = path_midpoint_pixel(world, path);
    world.click(pixel);
    world.pump(Vec::new());
    world.pump(Vec::new());
}

pub(super) fn current_draft(world: &mut ApplicationWorld) -> GuiSketchGeometryTextDraft {
    world
        .state()
        .sketch_geometry_text
        .expect("expected Geometry-Text dialog open")
}

pub(super) fn send_draft(world: &mut ApplicationWorld, draft: GuiSketchGeometryTextDraft) {
    world
        .app()
        .owner
        .sketch_geometry_text_from_gui(GuiSketchGeometryTextAction::DraftChanged(Box::new(draft)))
        .expect("apply draft change");
    world.pump(Vec::new());
}

pub(super) fn send_action(world: &mut ApplicationWorld, action: GuiSketchGeometryTextAction) {
    world
        .app()
        .owner
        .sketch_geometry_text_from_gui(action)
        .expect("send geometry text action");
    world.pump(Vec::new());
}

pub(super) fn click_dialog_button(world: &mut ApplicationWorld, label: &str) {
    let compact: String = label.chars().filter(|c| !c.is_whitespace()).collect();
    let pos = diagnostics::pointer_pixels(world.run_in_window("Geometry-Text", &compact).center());
    world.click(pos);
    world.pump(Vec::new());
    world.pump(Vec::new());
}

pub(super) fn click_update(world: &mut ApplicationWorld) {
    click_dialog_button(world, "Update");
}

pub(super) fn click_ok(world: &mut ApplicationWorld) {
    click_dialog_button(world, "OK");
}

pub(super) fn click_cancel(world: &mut ApplicationWorld) {
    click_dialog_button(world, "Cancel");
}

pub(super) fn focus_content_editor(world: &mut ApplicationWorld) {
    let label = world.run_in_window("Geometry-Text", "Text").clone();
    let pos = diagnostics::pointer_pixels([label.minimum[0] - 80.0, label.minimum[1] + 10.0]);
    x11_input::focus_window();
    x11_input::click(pos);
    world.pump(Vec::new());
}

pub(super) fn type_ascii(world: &mut ApplicationWorld, text: &str) {
    for b in text.bytes() {
        x11_input::press_keysym(u32::from(b));
        world.pump(Vec::new());
    }
}

pub(super) fn red_color() -> Color {
    Color {
        r: 255,
        g: 0,
        b: 0,
        opacity: 1.0,
        source: OVERRIDE_COLOR_SOURCE,
    }
}

pub(super) fn apply_red_formatting(
    draft: &mut GuiSketchGeometryTextDraft,
    end: u32,
    height_cm: Option<f64>,
    bold: bool,
    italic: bool,
    underline: bool,
) {
    draft.formatting.runs = Some(vec![SketchTextRun {
        start: 0,
        end,
        bold,
        italic,
        underline,
        color: Some(Box::new(red_color())),
        ..Default::default()
    }]);
    if let Some(h) = height_cm {
        draft
            .character_runs
            .retain(|r| r.end <= 0 || r.start >= end);
        draft.character_runs.push(GeometryTextCharacterRun {
            start: 0,
            end,
            family: Some(draft.family.clone()),
            height_cm: Some(h),
        });
    }
}

pub(super) fn sample_text_bounds(world: &mut ApplicationWorld, text: &SketchText2D) -> [f64; 4] {
    let geom = world.edited_geometry();
    let layout = text
        .geometry_path
        .as_ref()
        .expect("expected geometry_path on text");
    let edit = world.app().owner.active_sketch_edit().unwrap();
    let scale = world
        .app()
        .owner
        .documents()
        .workspace()
        .session(edit.document)
        .unwrap()
        .snapshot()
        .parameters
        .units()
        .working_scale();
    let opts = SketchSamplingOptionsV1 {
        working_scale: scale,
        deflection: (text.style.height / scale / 32.0).max(1e-4),
        maximum_curve_points: 4096,
    };
    let index = geom.read_index();
    let paths =
        sample_geometry_text(&index, &text.style, layout, opts).expect("sample geometry text");
    let mut min_x = f64::INFINITY;
    let mut min_y = f64::INFINITY;
    let mut max_x = f64::NEG_INFINITY;
    let mut max_y = f64::NEG_INFINITY;
    for path in &paths {
        for &[x, y] in path {
            min_x = min_x.min(x);
            min_y = min_y.min(y);
            max_x = max_x.max(x);
            max_y = max_y.max(y);
        }
    }
    assert!(min_x.is_finite(), "expected non-empty glyph bounds");
    [min_x, min_y, max_x, max_y]
}

pub(super) fn glyph_hit_pixel(world: &mut ApplicationWorld, text: &SketchText2D) -> [i32; 2] {
    let edit = world.app().owner.active_sketch_edit().unwrap();
    let geom = world.edited_geometry();
    let layout = text.geometry_path.as_ref().expect("expected geometry_path");
    let scale = world
        .app()
        .owner
        .documents()
        .workspace()
        .session(edit.document)
        .unwrap()
        .snapshot()
        .parameters
        .units()
        .working_scale();
    let opts = SketchSamplingOptionsV1 {
        working_scale: scale,
        deflection: (text.style.height / scale / 32.0).max(1e-4),
        maximum_curve_points: 4096,
    };
    let index = geom.read_index();
    let paths = sample_geometry_text(&index, &text.style, layout, opts)
        .expect("sample geometry text for hit");
    let pt = paths
        .first()
        .and_then(|p| p.first())
        .copied()
        .expect("expected at least one glyph point");
    world.app().window.sketch_pixel(edit.plane, pt).unwrap()
}

pub(super) fn run_enabled_in_window(world: &ApplicationWorld, window: &str, label: &str) -> bool {
    world.run_in_window(window, label).alpha == u8::MAX
}

pub(super) fn double_click_text(world: &mut ApplicationWorld, text: &SketchText2D) {
    let pixel = glyph_hit_pixel(world, text);
    let app = world.app();
    let _ = app.owner.edit_sketch_text_at(pixel, &app.window);
    world.pump(Vec::new());
    world.pump(Vec::new());
}

pub(super) fn apply_alignment_check(draft: &mut GuiSketchGeometryTextDraft, align: &str) {
    draft.h_align = match align {
        "center" => TEXT_ALIGN_CENTER,
        "right" => TEXT_ALIGN_RIGHT,
        _ => TEXT_ALIGN_LEFT,
    };
}
