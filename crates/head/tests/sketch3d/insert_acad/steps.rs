// SPDX-License-Identifier: GPL-2.0-only
//! Canonical BDD steps for 3D Sketch -> Insert -> ACAD (`sketch3d/insert-acad`).
use super::*;
use cucumber::{given, then, when};
use oblikovati_model::spatial_sketch::SpatialSketch;
use oblikovati_viewport::{ViewportButton, ViewportEvent, ViewportInput, ViewportModifiers};

const PICKER_WINDOW: &str = "Open";

fn active_doc(world: &mut ApplicationWorld) -> u64 {
    world.state().document.expect("expected an active document")
}

fn active_spatial_sketch(world: &mut ApplicationWorld) -> SpatialSketch {
    let doc = active_doc(world);
    world
        .app()
        .owner
        .active_spatial_sketch_snapshot_for_test(doc)
        .expect("expected active 3D sketch in document")
}

fn click_pixel(world: &mut ApplicationWorld, pixel: [i32; 2]) {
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
        ViewportEvent::Input(ViewportInput::Button {
            button: ViewportButton::Left,
            pressed: false,
            position: pixel,
            modifiers,
        }),
    ]);
    world.pump(Vec::new());
}

fn find_run_bounds_in_window(
    world: &ApplicationWorld,
    window: &str,
    needle: &str,
) -> Option<([f32; 2], [f32; 2])> {
    let (pos, size) = diagnostics::window_geometry(window)?;
    let compact: String = needle.chars().filter(|c| !c.is_whitespace()).collect();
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
                && (run.text.contains(needle) || run.text.contains(&compact))
        })
        .map(|run| (run.minimum, run.maximum))
}

fn bounds_center((min, max): ([f32; 2], [f32; 2])) -> [f32; 2] {
    [(min[0] + max[0]) * 0.5, (min[1] + max[1]) * 0.5]
}

fn picker_text(world: &ApplicationWorld) -> String {
    world.window_text(PICKER_WINDOW)
}

#[given("3D Sketch1 is active and no command is running")]
fn sketch3d_1_active_no_command(world: &mut ApplicationWorld) {
    assert_eq!(active_spatial_sketch(world).name(), Some("3D Sketch1"));
    let st = world
        .state()
        .spatial_line
        .expect("expected active 3D Sketch state");
    assert!(!st.active && !st.transform.active && !st.mirror.active);
    assert!(diagnostics::window_geometry(PICKER_WINDOW).is_none());
}

#[when("the user clicks ACAD in the 3D Sketch ribbon's Insert panel")]
fn click_acad_in_insert_panel(world: &mut ApplicationWorld) {
    world.pump(Vec::new());
    let target = if let Some(bounds) = find_run_bounds_in_window(world, "##application-ribbon", "ACAD") {
        bounds_center(bounds)
    } else {
        let insert_btn = find_run_bounds_in_window(world, "##application-ribbon", "Insert")
            .expect("expected Insert panel or ACAD button in 3D Sketch ribbon");
        click_pixel(world, diagnostics::pointer_pixels(bounds_center(insert_btn)));
        world
            .frame
            .runs
            .iter()
            .find(|run| run.text.contains("ACAD"))
            .expect("expected ACAD button after opening collapsed Insert panel")
            .center()
    };
    click_pixel(world, diagnostics::pointer_pixels(target));
    world.pump(Vec::new());
}

#[then("a file picker opens")]
fn file_picker_opens(world: &mut ApplicationWorld) {
    assert!(
        diagnostics::window_geometry(PICKER_WINDOW).is_some(),
        "expected Open file picker window to be visible"
    );
    let text = picker_text(world);
    assert!(
        text.contains("Lookin") && text.contains("Filename"),
        "expected file picker controls in Open window, got {text:?}"
    );
}

#[then("the dialog title is \"Open\"")]
fn dialog_title_is_open(world: &mut ApplicationWorld) {
    assert!(
        diagnostics::window_geometry(PICKER_WINDOW).is_some(),
        "expected dialog window titled {PICKER_WINDOW:?}"
    );
    let text = picker_text(world);
    assert!(
        text.contains("Open"),
        "expected Open dialog title, got {text:?}"
    );
}

#[then("the picker opens in the Documents folder")]
fn picker_opens_in_documents(world: &mut ApplicationWorld) {
    let text = picker_text(world);
    assert!(
        text.contains("Documents"),
        "expected file picker to open in Documents folder, got {text:?}"
    );
}

#[then("the file type filter identifies files matching \"*.dwg\"")]
fn file_type_filter_matches_dwg(world: &mut ApplicationWorld) {
    let text = picker_text(world);
    assert!(
        text.contains("*.dwg"),
        "expected *.dwg file type filter in Open picker, got {text:?}"
    );
}

#[then("the file name field is empty")]
fn file_name_field_is_empty(world: &mut ApplicationWorld) {
    let (label_min, label_max) = find_run_bounds_in_window(world, PICKER_WINDOW, "File name")
        .expect("expected File name label in Open picker");
    let (pos, size) =
        diagnostics::window_geometry(PICKER_WINDOW).expect("expected Open picker geometry");
    let row_min_y = label_min[1] - 4.0;
    let row_max_y = label_max[1] + 4.0;
    let field_runs: Vec<&str> = world
        .frame
        .runs
        .iter()
        .filter(|run| {
            let c = run.center();
            c[0] > label_max[0] + 4.0
                && c[0] <= pos[0] + size[0]
                && c[1] >= row_min_y
                && c[1] <= row_max_y
        })
        .map(|run| run.text.as_str())
        .collect();
    assert!(
        field_runs.is_empty(),
        "expected empty File name field, found text runs {field_runs:?}"
    );
}

#[then("a Help control is displayed")]
fn help_control_displayed(world: &mut ApplicationWorld) {
    assert!(
        find_run_bounds_in_window(world, PICKER_WINDOW, "Help").is_some(),
        "expected Help control in Open picker, got {:?}",
        picker_text(world)
    );
}

#[then("the picker offers Open and Cancel controls")]
fn picker_offers_open_and_cancel(world: &mut ApplicationWorld) {
    let (pos, size) =
        diagnostics::window_geometry(PICKER_WINDOW).expect("expected Open picker geometry");
    let footer_y = pos[1] + size[1] - 48.0;
    let has_open_btn = world.frame.runs.iter().any(|run| {
        let c = run.center();
        c[0] >= pos[0]
            && c[0] <= pos[0] + size[0]
            && c[1] >= footer_y
            && c[1] <= pos[1] + size[1]
            && run.text == "Open"
    });
    let has_cancel_btn = world.frame.runs.iter().any(|run| {
        let c = run.center();
        c[0] >= pos[0]
            && c[0] <= pos[0] + size[0]
            && c[1] >= footer_y
            && c[1] <= pos[1] + size[1]
            && run.text == "Cancel"
    });
    assert!(
        has_open_btn && has_cancel_btn,
        "expected Open and Cancel controls in picker footer, got {:?}",
        picker_text(world)
    );
}

#[then("the \"Open\" drawing file picker appears")]
fn open_drawing_file_picker_appears(world: &mut ApplicationWorld) {
    file_picker_opens(world);
    file_type_filter_matches_dwg(world);
}

#[when("the user clicks Cancel in the \"Open\" file picker")]
fn click_cancel_in_open_picker(world: &mut ApplicationWorld) {
    let cancel = find_run_bounds_in_window(world, PICKER_WINDOW, "Cancel")
        .expect("expected Cancel button in Open file picker");
    click_pixel(world, diagnostics::pointer_pixels(bounds_center(cancel)));
    world.pump(Vec::new());
}

#[then("no drawing geometry is inserted")]
fn no_drawing_geometry_inserted(world: &mut ApplicationWorld) {
    let sketch = active_spatial_sketch(world);
    assert!(
        sketch.points().is_empty()
            && sketch.lines().is_empty()
            && sketch.arcs().is_empty()
            && sketch.splines().is_empty()
            && sketch.helices().is_empty(),
        "expected active 3D sketch to remain empty after canceling drawing import"
    );
}
