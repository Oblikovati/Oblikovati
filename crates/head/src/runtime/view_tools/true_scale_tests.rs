// SPDX-License-Identifier: GPL-2.0-only
//! The calibration of the display and the true size on the live runtime (#4405).
use super::*;
use crate::runtime::tests::part_panel_picks_tests::{frame, runtime_over_box};
use oblikovati_workspace::MemoryDocumentFiles;

type Runtime = DesktopRuntime<MemoryDocumentFiles>;

/// The window system tells another display at the next question.
fn move_to(rt: &mut Runtime, display: &str) {
    rt.frame.view_tools.true_scale.display_check = None;
    rt.watch_display(|| Some(display.to_owned()));
    rt.watch_display(|| panic!("{display}: expected no second question at once"));
}

fn toggle(rt: &mut Runtime) -> String {
    rt.start_command(TOGGLE).unwrap();
    rt.status_message().to_owned()
}

/// The panel is open, and the line in it is `displayed` millimeters long.
fn calibrate(rt: &mut Runtime, displayed: &str) -> String {
    rt.start_command("View.CalibrateTrueScale").unwrap();
    frame(rt);
    frame(rt);
    rt.submit_repl_line(displayed).error
}

fn line_pixels(rt: &Runtime) -> f64 {
    let mut widgets = rt.frame.accessible_widgets.iter();
    let [left, _, right, _] = widgets.find(|it| it.label == LINE).unwrap().bounds;
    f64::from(right - left)
}

#[test]
fn the_true_size_needs_a_calibration() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_over_box();
    let before = rt.workspace.camera().clone();
    assert!(toggle(&mut rt).contains("calibrate this display"));
    assert_eq!(*rt.workspace.camera(), before);
    assert!(calibrate(&mut rt, "0").contains("larger than zero"));
    assert!(toggle(&mut rt).contains("calibrate this display"));
}

#[test]
fn a_millimeter_of_the_model_has_the_pixels_of_the_ruler() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_over_box();
    let before = rt.workspace.camera().clone();
    assert_eq!(calibrate(&mut rt, "80"), "");
    let per_mm = line_pixels(&rt) / 80.0;
    assert!(toggle(&mut rt).ends_with("on"));
    let height = rt.workspace.camera().frustum_bounds().0 * MM_PER_CM;
    let drawn = f64::from(rt.view_extent()[1]) / height;
    assert!((drawn - per_mm).abs() < 1e-9, "{drawn} and {per_mm} pixels");
    assert!(toggle(&mut rt).ends_with("off"));
    assert_eq!(*rt.workspace.camera(), before);
}

#[test]
fn the_lengths_of_the_line_are_in_millimeters() {
    assert_eq!(line_view("100"), line_view("10 cm"));
    assert_ne!(line_view("100"), line_view("4 in"));
}

/// The options of the user have the scale of each display that the user measured.
#[test]
fn each_display_has_its_own_scale_in_each_session() {
    let _lease = crate::test_context::acquire();
    let folder = tempfile::tempdir().unwrap();
    let options = Some(folder.path().join("options.yaml"));
    let open = || {
        let rt = runtime_over_box();
        rt.with_prompt_prefs_path(options.clone()).unwrap()
    };
    let mut rt = open();
    move_to(&mut rt, "A");
    assert_eq!(calibrate(&mut rt, "80"), "");
    move_to(&mut rt, "B");
    assert!(toggle(&mut rt).contains("calibrate this display"));
    drop(rt);
    let mut next = open();
    move_to(&mut next, "A");
    assert!(toggle(&mut next).ends_with("on"));
}
