// SPDX-License-Identifier: GPL-2.0-only
//! Shared UI, fixture, and geometry helpers for `features/sketch/points-import`.
use super::super::{ApplicationWorld, diagnostics, scenario_root};
use oblikovati_model::sketch::SketchEntityId;
use oblikovati_viewport::{
    ViewportButton, ViewportEvent, ViewportInput, ViewportModifiers, ViewportNavigation,
    ViewportPhysicalKey,
};
use std::cell::RefCell;
use std::path::{Path, PathBuf};

pub(super) const PICKER_TITLE: &str = "Open";
pub(super) const OPTIONS_TITLE: &str = "File Open Options";
pub(super) const WARNING_TITLE: &str = "Points Import Warning";

#[derive(Default)]
pub(super) struct PointsImportState {
    pub workbook_path: Option<PathBuf>,
    pub staged_win_slash: Option<String>,
    pub staged_win_backslash: Option<String>,
    pub initial_points: usize,
    pub initial_lines: usize,
    pub initial_splines: usize,
    pub existing_line_id: Option<SketchEntityId>,
    pub undo_after_count: Option<usize>,
    pub redo_after_count: Option<usize>,
}

thread_local! {
    static STATE: RefCell<PointsImportState> = RefCell::new(PointsImportState::default());
}

pub(super) fn with_state<R>(f: impl FnOnce(&mut PointsImportState) -> R) -> R {
    STATE.with(|cell| f(&mut cell.borrow_mut()))
}

pub(super) fn reset_state() {
    with_state(|s| *s = PointsImportState::default());
}

pub(super) fn to_i32(point: [f32; 2]) -> [i32; 2] {
    [point[0].round() as i32, point[1].round() as i32]
}

pub(super) fn synthetic_click(world: &mut ApplicationWorld, position: [i32; 2]) {
    synthetic_button(world, position, ViewportButton::Left);
}

pub(super) fn synthetic_right_click(world: &mut ApplicationWorld, position: [i32; 2]) {
    synthetic_button(world, position, ViewportButton::Right);
}

fn synthetic_button(world: &mut ApplicationWorld, position: [i32; 2], button: ViewportButton) {
    let modifiers = ViewportModifiers::default();
    world.pump(vec![
        ViewportEvent::Focus(true),
        ViewportEvent::Input(ViewportInput::Motion {
            position,
            modifiers,
        }),
    ]);
    world.pump(vec![
        ViewportEvent::Focus(true),
        ViewportEvent::Input(ViewportInput::Motion {
            position,
            modifiers,
        }),
        ViewportEvent::Input(ViewportInput::Button {
            button,
            pressed: true,
            position,
            modifiers,
        }),
    ]);
    world.pump(vec![
        ViewportEvent::Focus(true),
        ViewportEvent::Input(ViewportInput::Motion {
            position,
            modifiers,
        }),
        ViewportEvent::Input(ViewportInput::Button {
            button,
            pressed: false,
            position,
            modifiers,
        }),
    ]);
    world.pump(Vec::new());
}

pub(super) fn run_inside_window(title: &str, text: &str) -> diagnostics::RenderedRun {
    let (pos, size) = diagnostics::window_geometry(title)
        .unwrap_or_else(|| panic!("expected window {title:?} to be open"));
    let min_x = pos[0];
    let min_y = pos[1];
    let max_x = pos[0] + size[0];
    let max_y = pos[1] + size[1];
    let needle: String = text.chars().filter(|c| !c.is_whitespace()).collect();
    diagnostics::rendered_frame()
        .runs
        .into_iter()
        .find(|run| {
            let c = run.center();
            let candidate: String = run.text.chars().filter(|ch| !ch.is_whitespace()).collect();
            candidate == needle && c[0] >= min_x && c[0] <= max_x && c[1] >= min_y && c[1] <= max_y
        })
        .unwrap_or_else(|| {
            panic!("expected {text:?} inside window {title:?} bounds ({pos:?}, {size:?})")
        })
}

pub(super) fn open_points_fixture(
    world: &mut ApplicationWorld,
    fixture_name: &str,
    sketch_name: &str,
    right_view: bool,
) {
    reset_state();
    let source = scenario_root()
        .join("fixtures/cad/points-import")
        .join(fixture_name);
    let dest = world.scratch_folder().join(fixture_name);
    std::fs::copy(&source, &dest)
        .unwrap_or_else(|e| panic!("failed to copy fixture {source:?}: {e}"));
    world.open_fixture(&dest);
    let center = world.run_in_window("Model", sketch_name).center();
    let px = diagnostics::pointer_pixels(center);
    world.pump(vec![ViewportEvent::Input(ViewportInput::Motion {
        position: px,
        modifiers: ViewportModifiers::default(),
    })]);
    world.double_click(px);
    world.pump(Vec::new());
    world.pump(Vec::new());
    assert!(
        world.app().owner.active_sketch_edit().is_some(),
        "expected {sketch_name} to be in edit mode"
    );
    if right_view {
        super::super::viewport_orientation::expect_control_shows(world, "Right");
    }
    let _ = world
        .app()
        .window
        .native
        .view
        .navigate(ViewportNavigation::Fit { margin: 0.9 });
    world.pump(Vec::new());
    world.pump(Vec::new());
    let geom = world.edited_geometry();
    let initial_points = geom.points().len();
    let initial_lines = geom.lines().len();
    let initial_splines = geom.splines().len();
    let existing_line_id = geom.lines().first().map(|l| l.id);
    with_state(|s| {
        s.initial_points = initial_points;
        s.initial_lines = initial_lines;
        s.initial_splines = initial_splines;
        s.existing_line_id = existing_line_id;
    });
}

pub(super) fn register_workbook(world: &mut ApplicationWorld, relative: &str) -> PathBuf {
    let source = scenario_root().join(relative);
    assert!(source.is_file(), "expected workbook at {source:?}");
    let dest = world
        .scratch_folder()
        .join(source.file_name().expect("workbook file name"));
    std::fs::copy(&source, &dest)
        .unwrap_or_else(|e| panic!("failed to copy workbook {source:?}: {e}"));
    with_state(|s| s.workbook_path = Some(dest.clone()));
    dest
}

pub(super) fn workbook_path() -> PathBuf {
    with_state(|s| {
        s.workbook_path
            .clone()
            .expect("expected workbook to be registered")
    })
}

pub(super) fn windows_path_for(path: &Path) -> String {
    let raw = path.to_string_lossy();
    let win = raw.replace('/', "\\");
    if win.starts_with('\\') {
        format!("C:{win}")
    } else {
        format!("C:\\{win}")
    }
}

pub(super) fn click_points_in_insert_panel(world: &mut ApplicationWorld) {
    world.pump(Vec::new());
    let insert_panel = world
        .run_in_window("##application-ribbon", "Insert")
        .center();
    let frame = diagnostics::rendered_frame();
    let ribbon_list =
        diagnostics::window_draw_list("##application-ribbon").expect("expected Ribbon draw list");
    let direct = frame
        .runs
        .into_iter()
        .filter(|run| run.list == ribbon_list && run.text.trim() == "Points")
        .min_by(|a, b| {
            let da = (a.center()[0] - insert_panel[0]).abs();
            let db = (b.center()[0] - insert_panel[0]).abs();
            da.total_cmp(&db)
        })
        .filter(|run| (run.center()[0] - insert_panel[0]).abs() < 100.0);
    if let Some(points) = direct {
        synthetic_click(world, to_i32(points.center()));
        return;
    }
    synthetic_click(world, to_i32(insert_panel));
    let popup_points = diagnostics::rendered_frame()
        .runs
        .into_iter()
        .find(|run| run.text.trim() == "Points")
        .expect("expected Points button inside opened Insert panel");
    synthetic_click(world, to_i32(popup_points.center()));
}

pub(super) fn type_file_name_in_open(world: &mut ApplicationWorld, text: &str) {
    assert!(
        diagnostics::window_geometry(PICKER_TITLE).is_some(),
        "expected Open file picker to be open"
    );
    let label = run_inside_window(PICKER_TITLE, "File name");
    let field_px = to_i32([label.maximum[0] + 80.0, label.center()[1]]);
    synthetic_click(world, field_px);
    world.key(ViewportPhysicalKey::A, true);
    world.key(ViewportPhysicalKey::Backspace, false);
    world.type_text(text);
    world.pump(Vec::new());
}

pub(super) fn select_workbook_from_history(world: &mut ApplicationWorld) {
    let history_btn = run_inside_window(PICKER_TITLE, "History").center();
    synthetic_click(world, to_i32(history_btn));
    let frame = diagnostics::rendered_frame();
    let entry = frame
        .runs
        .into_iter()
        .rev()
        .find(|run| run.text.contains("three-points.xlsx"))
        .expect("expected three-points.xlsx in filename history popup");
    synthetic_click(world, to_i32(entry.center()));
}

pub(super) fn click_options_button(world: &mut ApplicationWorld) {
    let btn = run_inside_window(PICKER_TITLE, "Options...").center();
    synthetic_click(world, to_i32(btn));
    assert!(
        diagnostics::window_geometry(OPTIONS_TITLE).is_some(),
        "expected File Open Options modal to open"
    );
}

pub(super) fn click_options_radio(world: &mut ApplicationWorld, label: &str) {
    let run = run_inside_window(OPTIONS_TITLE, label);
    synthetic_click(world, to_i32(run.center()));
}

pub(super) fn click_options_ok(world: &mut ApplicationWorld) {
    let ok = run_inside_window(OPTIONS_TITLE, "OK").center();
    synthetic_click(world, to_i32(ok));
    assert!(
        diagnostics::window_geometry(OPTIONS_TITLE).is_none(),
        "expected File Open Options to close after OK"
    );
}

pub(super) fn click_options_cancel(world: &mut ApplicationWorld) {
    let cancel = run_inside_window(OPTIONS_TITLE, "Cancel").center();
    synthetic_click(world, to_i32(cancel));
    assert!(
        diagnostics::window_geometry(OPTIONS_TITLE).is_none(),
        "expected File Open Options to close after Cancel"
    );
}

pub(super) fn click_open_button(world: &mut ApplicationWorld) {
    let options = run_inside_window(PICKER_TITLE, "Options...").center();
    let cancel = run_inside_window(PICKER_TITLE, "Cancel").center();
    let list = diagnostics::window_draw_list(PICKER_TITLE).expect("expected Open draw list");
    let open_btn = diagnostics::rendered_frame()
        .runs
        .into_iter()
        .find(|run| {
            run.list == list
                && run.text.trim() == "Open"
                && (run.center()[1] - cancel[1]).abs() < 12.0
                && run.center()[0] > options[0]
                && run.center()[0] < cancel[0]
        })
        .expect("expected Open button in Open dialog");
    synthetic_click(world, to_i32(open_btn.center()));
}

pub(super) fn click_cancel_in_open(world: &mut ApplicationWorld) {
    let cancel = run_inside_window(PICKER_TITLE, "Cancel").center();
    synthetic_click(world, to_i32(cancel));
    assert!(
        diagnostics::window_geometry(PICKER_TITLE).is_none(),
        "expected Open dialog to close after Cancel"
    );
}

pub(super) fn expect_radio_checked(label: &str, expected: bool) {
    let run = run_inside_window(OPTIONS_TITLE, label);
    let frame = diagnostics::rendered_frame();
    let actual = diagnostics::run_is_checked(&frame, &run);
    assert_eq!(
        actual, expected,
        "expected radio {label:?} checked={expected}, got {actual}"
    );
}

pub(super) fn import_workbook_with_mode(
    world: &mut ApplicationWorld,
    path_text: &str,
    mode_label: &str,
) {
    click_points_in_insert_panel(world);
    type_file_name_in_open(world, path_text);
    click_options_button(world);
    click_options_radio(world, mode_label);
    click_options_ok(world);
    click_open_button(world);
    assert!(
        diagnostics::window_geometry(PICKER_TITLE).is_none(),
        "expected Open dialog to close after importing {path_text:?}"
    );
    assert!(
        diagnostics::window_geometry(WARNING_TITLE).is_none(),
        "expected no warning dialog after importing {path_text:?}"
    );
}

pub(super) fn has_point_at(world: &mut ApplicationWorld, target_cm: [f64; 2]) -> bool {
    world.edited_geometry().points().iter().any(|p| {
        (p.position[0] - target_cm[0]).abs() < 1e-4 && (p.position[1] - target_cm[1]).abs() < 1e-4
    })
}

pub(super) fn expect_three_imported_l_points(world: &mut ApplicationWorld) {
    let initial = with_state(|s| s.initial_points);
    let geom = world.edited_geometry();
    assert!(
        geom.points().len() >= initial + 3,
        "expected at least {} points after import, got {}",
        initial + 3,
        geom.points().len()
    );
    for pt in [[0.0, 0.0], [1.0, 0.0], [1.0, 0.5]] {
        assert!(
            has_point_at(world, pt),
            "expected imported point at {pt:?} cm"
        );
    }
}

pub(super) fn expect_connecting_l_lines(world: &mut ApplicationWorld) {
    let initial_lines = with_state(|s| s.initial_lines);
    let geom = world.edited_geometry();
    assert!(
        geom.lines().len() >= initial_lines + 2,
        "expected at least {} lines after Create lines, got {}",
        initial_lines + 2,
        geom.lines().len()
    );
}

pub(super) fn expect_imported_spline(world: &mut ApplicationWorld) {
    let initial_splines = with_state(|s| s.initial_splines);
    let geom = world.edited_geometry();
    assert!(
        geom.splines().len() > initial_splines,
        "expected at least {} splines after Create spline, got {}",
        initial_splines + 1,
        geom.splines().len()
    );
}

pub(super) fn project_sketch_point(world: &mut ApplicationWorld, pt_cm: [f64; 2]) -> [i32; 2] {
    world.sketch_pixel_of(pt_cm)
}
