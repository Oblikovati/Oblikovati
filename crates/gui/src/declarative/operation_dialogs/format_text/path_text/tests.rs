// SPDX-License-Identifier: GPL-2.0-only
//! The Geometry-Text window without a host.
use super::follow_fields::{Field, read_value};
use super::*;
use crate::GuiAccessibleWidget;
use oblikovati_foundation::UnitsOfMeasure;

fn window(letters: &str) -> GuiPathTextWindow {
    GuiPathTextWindow {
        text: GuiRichText::plain(letters),
        follow: GuiPathFollow {
            start_angle: "0.00 deg".into(),
            offset: "0.000 mm".into(),
            stretch: "100".into(),
            ..Default::default()
        },
        ..Default::default()
    }
}

/// Draw some frames, and collect the widgets of the last one and what the window asks for.
fn draw(shown: GuiPathTextWindow) -> (Vec<GuiAccessibleWidget>, Vec<GuiShellAction>) {
    let mut ctx = crate::test_context::create();
    ctx.io_mut().display_size = [1440., 900.];
    ctx.fonts().build_rgba32_texture();
    let state = GuiCommandState {
        path_text: Some(shown),
        ..Default::default()
    };
    let (mut ui_state, mut actions) = (PathTextUi::default(), Vec::new());
    ui_state.sync_before_docking(&state);
    let mut widgets = Vec::new();
    for _ in 0..3 {
        let guard = crate::accessibility::begin_frame_capture();
        ui_state.draw(ctx.frame(), &state, &mut actions);
        ctx.render();
        widgets = crate::accessibility::finish_frame_capture(guard, [1.; 2]);
    }
    (widgets, actions)
}

fn is_enabled(widgets: &[GuiAccessibleWidget], name: &str) -> bool {
    let found = widgets.iter().rfind(|widget| widget.label == name);
    let found = found.unwrap_or_else(|| panic!("{name}: expected in the window"));
    found.enabled
}

#[test]
fn only_a_text_with_letters_can_go_into_the_sketch() {
    let (empty, asked) = draw(window(""));
    assert!(asked.is_empty(), "{asked:?}");
    assert!(!is_enabled(&empty, "OK") && !is_enabled(&empty, "Update"));
    assert!(is_enabled(&empty, "Cancel"));
    let (written, _) = draw(window("ab"));
    assert!(is_enabled(&written, "OK") && is_enabled(&written, "Update"));
}

#[test]
fn a_line_has_no_start_angle_and_a_fitted_text_no_stretch() {
    let (on_line, _) = draw(window("ab"));
    assert!(!is_enabled(&on_line, "Start Angle") && is_enabled(&on_line, "Stretch"));
    let mut fitted = window("ab");
    (fitted.follow.is_arc, fitted.follow.fits_text) = (true, true);
    let (fitted, _) = draw(fitted);
    assert!(is_enabled(&fitted, "Start Angle"));
    for name in ["Stretch", "Left", "Center", "Right"] {
        assert!(!is_enabled(&fitted, name), "{name}");
    }
}

#[test]
fn larger_letters_are_larger_in_the_sample_up_to_its_room() {
    let scale = |size: &str| {
        sample_scale(&GuiSketchTextControls {
            size: size.into(),
            ..Default::default()
        })
    };
    assert!((scale("3.05 mm") - 1.).abs() < 1e-3); // tol:test
    assert!(scale("4 mm") > 1.2 && scale("100 mm") == 2.);
    assert_eq!(scale("no size"), 1.);
}

#[test]
fn a_value_out_of_its_range_has_a_message() {
    let units = UnitsOfMeasure::default();
    let read = |field, typed| read_value(field, typed, &units);
    assert_eq!(read(Field::Stretch, "50 %"), Ok("50".into()));
    assert_eq!(read(Field::StartAngle, "30 deg"), Ok("30 deg".into()));
    assert_eq!(read(Field::Offset, "-2 mm"), Ok("-2 mm".into()));
    for (field, typed) in [(Field::Stretch, "0"), (Field::Offset, "x y")] {
        let message = read(field, typed).unwrap_err();
        assert!(message.contains("out of the expected range"), "{message}");
    }
}
