// SPDX-License-Identifier: GPL-2.0-only
//! Canonical BDD steps for 3D Sketch -> Insert -> Points (`sketch3d/insert-points`).
use super::*;
use cucumber::{given, then, when};
use oblikovati_model::spatial_sketch::SpatialSketch;

const PICKER_TITLE: &str = "Open";
const OPTIONS_TITLE: &str = "File Open Options";

fn active_spatial_sketch(world: &mut ApplicationWorld) -> SpatialSketch {
    let doc = world.state().document.expect("expected active document");
    world
        .app()
        .owner
        .active_spatial_sketch_snapshot_for_test(doc)
        .expect("expected active 3D sketch in document")
}

fn to_i32(point: [f32; 2]) -> [i32; 2] {
    [point[0].round() as i32, point[1].round() as i32]
}

fn run_inside_window(
    world: &mut ApplicationWorld,
    title: &str,
    text: &str,
) -> diagnostics::RenderedRun {
    let (pos, size) = diagnostics::window_geometry(title)
        .unwrap_or_else(|| panic!("expected window {title:?} to be open"));
    let min_x = pos[0];
    let min_y = pos[1];
    let max_x = pos[0] + size[0];
    let max_y = pos[1] + size[1];
    let needle: String = text.chars().filter(|c| !c.is_whitespace()).collect();
    let frame = diagnostics::rendered_frame();
    frame
        .runs
        .into_iter()
        .find(|run| {
            let c = run.center();
            let candidate: String = run.text.chars().filter(|ch| !ch.is_whitespace()).collect();
            candidate == needle
                && c[0] >= min_x
                && c[0] <= max_x
                && c[1] >= min_y
                && c[1] <= max_y
        })
        .unwrap_or_else(|| {
            let _ = world;
            panic!("expected {text:?} inside window {title:?} bounds ({pos:?}, {size:?})")
        })
}

fn click_points_in_insert_panel(world: &mut ApplicationWorld) {
    world.pump(Vec::new());
    let insert_panel = world.run_in_window("##application-ribbon", "Insert").center();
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
        .filter(|run| (run.center()[0] - insert_panel[0]).abs() < 80.0);
    if let Some(points) = direct {
        world.click(to_i32(points.center()));
        world.pump(Vec::new());
        return;
    }
    // Insert panel is collapsed to a compact ribbon button: open it, then click Points.
    world.click(to_i32(insert_panel));
    world.pump(Vec::new());
    let popup_points = diagnostics::rendered_frame()
        .runs
        .into_iter()
        .find(|run| run.text.trim() == "Points")
        .expect("expected Points button inside opened Insert panel");
    world.click(to_i32(popup_points.center()));
    world.pump(Vec::new());
}

#[when("the user clicks Points in the 3D Sketch ribbon's Insert panel")]
fn user_clicks_points_in_insert_panel(world: &mut ApplicationWorld) {
    click_points_in_insert_panel(world);
}

#[given("the point-data file picker is open")]
fn point_data_file_picker_is_open(world: &mut ApplicationWorld) {
    click_points_in_insert_panel(world);
    assert!(
        diagnostics::window_geometry(PICKER_TITLE).is_some(),
        "expected Open file picker to be open"
    );
}

#[then("a file picker opens")]
fn file_picker_opens(world: &mut ApplicationWorld) {
    assert!(
        diagnostics::window_geometry(PICKER_TITLE).is_some(),
        "expected Open file picker window to be open"
    );
    let _ = run_inside_window(world, PICKER_TITLE, "Look in");
    let _ = run_inside_window(world, PICKER_TITLE, "File name");
    let _ = run_inside_window(world, PICKER_TITLE, "Files of type");
}

#[then("the dialog title is \"Open\"")]
fn dialog_title_is_open(world: &mut ApplicationWorld) {
    assert!(
        diagnostics::window_geometry(PICKER_TITLE).is_some(),
        "expected dialog titled \"Open\""
    );
    let _ = run_inside_window(world, PICKER_TITLE, PICKER_TITLE);
}

#[then("the file type filter is \"Excel Files (*.xls;*.xlsx)\"")]
fn file_type_filter_is_excel(world: &mut ApplicationWorld) {
    let _ = run_inside_window(world, PICKER_TITLE, "Excel Files (*.xls;*.xlsx)");
}

#[then("the file name field is empty")]
fn file_name_field_is_empty(world: &mut ApplicationWorld) {
    let label = run_inside_window(world, PICKER_TITLE, "File name");
    let list = diagnostics::window_draw_list(PICKER_TITLE).expect("expected Open draw list");
    let frame = diagnostics::rendered_frame();
    let texts_on_row: Vec<String> = frame
        .runs
        .into_iter()
        .filter(|run| {
            run.list == list
                && run.minimum[0] > label.maximum[0]
                && (run.center()[1] - label.center()[1]).abs() < 12.0
                && !run.text.trim().is_empty()
        })
        .map(|run| run.text)
        .collect();
    assert!(
        texts_on_row.is_empty(),
        "expected empty file name field, found {texts_on_row:?}"
    );
}

#[then("the file name field has input focus")]
fn file_name_field_has_input_focus(_world: &mut ApplicationWorld) {
    assert!(
        diagnostics::window_input_active(PICKER_TITLE, "##file-name"),
        "expected File name field in Open dialog to have input focus"
    );
}

#[then("a question-mark Help control is displayed at the lower-left")]
fn help_control_at_lower_left(world: &mut ApplicationWorld) {
    let (title, anchor_label) = if diagnostics::window_geometry(OPTIONS_TITLE).is_some() {
        (OPTIONS_TITLE, "OK")
    } else {
        (PICKER_TITLE, "Options...")
    };
    let (pos, size) = diagnostics::window_geometry(title)
        .unwrap_or_else(|| panic!("expected {title:?} window to be open"));
    let help = run_inside_window(world, title, "?").center();
    let anchor = run_inside_window(world, title, anchor_label).center();
    assert!(
        help[0] < anchor[0],
        "expected Help control to the left of {anchor_label} in {title}, saw help={help:?}, anchor={anchor:?}"
    );
    assert!(
        help[1] > pos[1] + size[1] * 0.5,
        "expected Help control in lower half of {title}, saw help={help:?}, bounds=({pos:?}, {size:?})"
    );
}

#[then("the picker offers an \"Options...\" control")]
fn picker_offers_options_control(world: &mut ApplicationWorld) {
    let _ = run_inside_window(world, PICKER_TITLE, "Options...");
}

#[then("the picker offers Open and Cancel controls")]
fn picker_offers_open_and_cancel(world: &mut ApplicationWorld) {
    let options = run_inside_window(world, PICKER_TITLE, "Options...").center();
    let cancel = run_inside_window(world, PICKER_TITLE, "Cancel").center();
    let list = diagnostics::window_draw_list(PICKER_TITLE).expect("expected Open draw list");
    let frame = diagnostics::rendered_frame();
    let open_btn = frame.runs.into_iter().find(|run| {
        run.list == list
            && run.text.trim() == "Open"
            && (run.center()[1] - cancel[1]).abs() < 12.0
            && run.center()[0] > options[0]
            && run.center()[0] < cancel[0]
    });
    assert!(
        open_btn.is_some(),
        "expected Open button between Options... and Cancel in Open picker"
    );
}

#[when("the user clicks the \"Options...\" control")]
fn user_clicks_options_control(world: &mut ApplicationWorld) {
    let target = run_inside_window(world, PICKER_TITLE, "Options...").center();
    world.click(to_i32(target));
    world.pump(Vec::new());
}

#[then("a File Open Options dialog appears")]
fn file_open_options_appears(world: &mut ApplicationWorld) {
    assert!(
        diagnostics::window_geometry(OPTIONS_TITLE).is_some(),
        "expected File Open Options dialog to be open"
    );
    let _ = run_inside_window(world, OPTIONS_TITLE, OPTIONS_TITLE);
}

#[then("the original file picker remains visible behind it")]
fn original_file_picker_remains_visible(_world: &mut ApplicationWorld) {
    assert!(
        diagnostics::window_geometry(OPTIONS_TITLE).is_some(),
        "expected File Open Options dialog to be open"
    );
    assert!(
        diagnostics::window_geometry(PICKER_TITLE).is_some(),
        "expected original Open file picker to remain visible behind File Open Options"
    );
}

#[then(
    "the Import Options group contains radio choices \"Create points\", \"Create lines\", and \"Create spline\""
)]
fn import_options_contains_radio_choices(world: &mut ApplicationWorld) {
    let _ = run_inside_window(world, OPTIONS_TITLE, "Import Options");
    let _ = run_inside_window(world, OPTIONS_TITLE, "Create points");
    let _ = run_inside_window(world, OPTIONS_TITLE, "Create lines");
    let _ = run_inside_window(world, OPTIONS_TITLE, "Create spline");
}

#[then("\"Create points\" is selected by default")]
fn create_points_selected_by_default(world: &mut ApplicationWorld) {
    let points_run = run_inside_window(world, OPTIONS_TITLE, "Create points");
    let lines_run = run_inside_window(world, OPTIONS_TITLE, "Create lines");
    let spline_run = run_inside_window(world, OPTIONS_TITLE, "Create spline");
    let frame = diagnostics::rendered_frame();
    assert!(
        diagnostics::run_is_checked(&frame, &points_run),
        "expected Create points radio choice to be selected by default"
    );
    assert!(
        !diagnostics::run_is_checked(&frame, &lines_run),
        "expected Create lines radio choice not to be selected by default"
    );
    assert!(
        !diagnostics::run_is_checked(&frame, &spline_run),
        "expected Create spline radio choice not to be selected by default"
    );
}

#[then("its selected radio indicator is blue")]
fn selected_radio_indicator_is_blue(world: &mut ApplicationWorld) {
    let points_run = run_inside_window(world, OPTIONS_TITLE, "Create points");
    let capture = capture_framebuffer(&mut world.app().window.native);
    let [width, height] = capture.extent;
    // Radio circle sits immediately to the left of the "Create points" label.
    let x0 = (points_run.minimum[0] - 26.0).max(0.0) as u32;
    let x1 = (points_run.minimum[0] - 2.0).max(0.0) as u32;
    let y0 = (points_run.center()[1] - 10.0).max(0.0) as u32;
    let y1 = (points_run.center()[1] + 10.0).max(0.0) as u32;
    let mut blue_pixels = 0usize;
    for y in y0..=y1.min(height.saturating_sub(1)) {
        for x in x0..=x1.min(width.saturating_sub(1)) {
            let idx = ((y * width + x) * 4) as usize;
            if idx + 3 < capture.rgba.len() {
                let r = capture.rgba[idx];
                let g = capture.rgba[idx + 1];
                let b = capture.rgba[idx + 2];
                if b > 140 && b > r.saturating_add(45) && b > g.saturating_add(20) {
                    blue_pixels += 1;
                }
            }
        }
    }
    assert!(
        blue_pixels >= 4,
        "expected blue radio indicator pixels left of Create points, found {blue_pixels}"
    );
}

#[then("the options dialog offers OK and Cancel controls")]
fn options_dialog_offers_ok_and_cancel(world: &mut ApplicationWorld) {
    let ok = run_inside_window(world, OPTIONS_TITLE, "OK").center();
    let cancel = run_inside_window(world, OPTIONS_TITLE, "Cancel").center();
    assert!(
        ok[0] < cancel[0],
        "expected OK to the left of Cancel in File Open Options, saw ok={ok:?}, cancel={cancel:?}"
    );
}

#[when("the user clicks Cancel in the File Open Options dialog")]
fn user_clicks_cancel_in_options_dialog(world: &mut ApplicationWorld) {
    let cancel = run_inside_window(world, OPTIONS_TITLE, "Cancel").center();
    world.click(to_i32(cancel));
    world.pump(Vec::new());
}

#[then("the point-data file picker remains open")]
fn point_data_file_picker_remains_open(_world: &mut ApplicationWorld) {
    assert!(
        diagnostics::window_geometry(OPTIONS_TITLE).is_none(),
        "expected File Open Options dialog to close"
    );
    assert!(
        diagnostics::window_geometry(PICKER_TITLE).is_some(),
        "expected Open file picker to remain open"
    );
}

#[when("the user clicks Cancel in the \"Open\" file picker")]
fn user_clicks_cancel_in_open_picker(world: &mut ApplicationWorld) {
    let cancel = run_inside_window(world, PICKER_TITLE, "Cancel").center();
    world.click(to_i32(cancel));
    world.pump(Vec::new());
}

#[then("no imported geometry is added")]
fn no_imported_geometry_is_added(world: &mut ApplicationWorld) {
    let sketch = active_spatial_sketch(world);
    assert!(sketch.points().is_empty(), "expected no imported points");
    assert!(sketch.lines().is_empty(), "expected no imported lines");
    assert!(sketch.arcs().is_empty(), "expected no imported arcs");
    assert!(sketch.splines().is_empty(), "expected no imported splines");
    assert!(sketch.helices().is_empty(), "expected no imported helices");
}
