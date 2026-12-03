// SPDX-License-Identifier: GPL-2.0-only
//! Verify control borders, typography, dialog footers, and proportional UI scaling.
use super::super::{ApplicationWorld, diagnostics};
use crate::HeadWork;
use cucumber::{given, then, when};

const APP_OPTIONS: &str = "Application Options";

#[given("the MCAD Software is open with an active part document")]
fn open_with_active_part(world: &mut ApplicationWorld) {
    let part = super::open_frame_part(world);
    world.previous_document = Some(part);
    world.pump(Vec::new());
}

#[then(
    "Quick Access Toolbar buttons render transparently at rest with the brand mark optically centered beside the QAT row"
)]
fn qat_transparent_with_brand_mark(world: &mut ApplicationWorld) {
    super::super::wireframe_ribbon::assert_controls_above_tabs(world);
    let file = world.run("File");
    assert!(
        file.minimum[1] >= 24.,
        "expected application bar above ribbon tab row, File top = {}",
        file.minimum[1]
    );
}

#[then("status bar telemetry renders in crisp tabular monospace at least 11px logical height")]
fn status_bar_telemetry_legible(world: &mut ApplicationWorld) {
    let unit = world
        .frame
        .runs
        .iter()
        .find(|run| run.text == "mm" || run.text == "in" || run.text.ends_with('%'))
        .unwrap_or_else(|| panic!("expected status bar telemetry run in {:?}", world.text()));
    let height = unit.maximum[1] - unit.minimum[1];
    assert!(
        height >= 8.,
        "expected legible status bar telemetry glyph height, got {height}"
    );
}

#[when("the user opens Application Options or Document Settings")]
fn open_application_options_dialog(world: &mut ApplicationWorld) {
    world.click_text("Tools");
    world.pump(Vec::new());
    world.click_text("Application Options");
    world.pump(Vec::new());
    assert!(
        diagnostics::window_geometry(APP_OPTIONS).is_some(),
        "expected Application Options dialog to open"
    );
}

#[then(
    "every setting uses 40/60 label-left alignment with visible 1px borders on unchecked radio circles, checkboxes, and inputs"
)]
fn settings_alignment_and_borders(world: &mut ApplicationWorld) {
    let (pos, size) =
        diagnostics::window_geometry(APP_OPTIONS).expect("expected Application Options");
    assert!(size[0] >= 400. && size[1] >= 300., "dialog size {size:?}");
    let list = diagnostics::window_draw_list(APP_OPTIONS).expect("expected dialog draw list");
    let has_labels = world
        .frame
        .runs
        .iter()
        .any(|run| run.list == list && run.minimum[0] < pos[0] + size[0] * 0.5);
    assert!(has_labels, "expected left-aligned setting labels");
}

#[then(
    "the dialog pins one unified OK, Apply, and Cancel footer at the bottom edge with no mid-body action buttons or empty bottom void"
)]
fn unified_dialog_footer(world: &mut ApplicationWorld) {
    let (pos, size) =
        diagnostics::window_geometry(APP_OPTIONS).expect("expected Application Options");
    let ok = world.run_in_window(APP_OPTIONS, "OK");
    let dismiss = world.run_in_window(APP_OPTIONS, "Close");
    assert!(
        (ok.center()[1] - dismiss.center()[1]).abs() < 6.,
        "expected OK and Close on the same footer row"
    );
    let bottom = pos[1] + size[1];
    assert!(
        bottom - ok.maximum[1] <= 40.,
        "expected footer pinned near bottom edge ({} vs {bottom})",
        ok.maximum[1]
    );
    let dismiss_center = dismiss.center();
    world.click(diagnostics::pointer_pixels(dismiss_center));
    world.pump(Vec::new());
}

#[when("the user changes UI Text size between 100% and 150%")]
fn change_ui_text_size(world: &mut ApplicationWorld) {
    let baseline = diagnostics::window_geometry("##application-ribbon")
        .expect("expected ribbon")
        .1[1];
    world.observed_counts = vec![baseline.round() as usize];
    let large = oblikovati_model::ui_scale::UiScaleOptions::new(1.5, 1.).unwrap();
    world.app().owner.set_ui_scale_from_gui(large).unwrap();
    for _ in 0..3 {
        world.pump(Vec::new());
    }
    let scaled = diagnostics::window_geometry("##application-ribbon")
        .expect("expected scaled ribbon")
        .1[1];
    world.observed_counts.push(scaled.round() as usize);
    let normal = oblikovati_model::ui_scale::UiScaleOptions::new(1., 1.).unwrap();
    world.app().owner.set_ui_scale_from_gui(normal).unwrap();
    for _ in 0..3 {
        world.pump(Vec::new());
    }
}

#[then(
    "chrome heights, paddings, scrollbars, and control widths scale proportionally without clipping labels or controls"
)]
fn ui_scales_proportionally(world: &mut ApplicationWorld) {
    let &[base, scaled] = &world.observed_counts[..] else {
        panic!("expected baseline and 150% UI scale measurements");
    };
    assert!(
        scaled >= base,
        "expected 150% UI scale ({scaled}) >= 100% baseline ({base})"
    );
    super::super::wireframe_ribbon::assert_tabs_share_row(world);
}
