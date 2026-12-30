// SPDX-License-Identifier: GPL-2.0-only
//! The grid steps have the unit of the document, and a step of zero gives a warning (#4429).

use super::{super::snap_spacing::*, *};
use oblikovati_api::{types::SketchSettings, wire::DocumentUnitsInfo};
use oblikovati_command_core::{PanelControlSpec, PanelValue, PropertyPanelSpec};

fn settings() -> GuiDocumentSettings {
    GuiDocumentSettings {
        units: DocumentUnitsInfo {
            length_unit: "mm".into(),
            angle_unit: "deg".into(),
            length_display_precision: 3,
            ..DocumentUnitsInfo::default()
        },
        sketch: Some(SketchSettings {
            x_snap_spacing: 0.5,
            y_snap_spacing: 0.3,
            snaps_per_minor_grid: 2,
            minor_lines_per_major_grid_line: 10,
            ..SketchSettings::default()
        }),
        ..GuiDocumentSettings::default()
    }
}

fn panel_of(settings: &GuiDocumentSettings) -> GenericPropertyPanel {
    let mut spec = PropertyPanelSpec::new("Shell.DocumentSettings", "Document Settings");
    let pages = document_settings_pages(settings).into_iter();
    spec.sections = pages.filter(|page| page.id != "standard").collect();
    let mut panel = GenericPropertyPanel::default();
    panel.open(spec);
    panel
}

fn shown(panel: &GenericPropertyPanel, field: &str) -> String {
    let pages = panel.spec().expect("an open panel").sections.iter();
    let mut controls = pages.flat_map(|page| &page.controls);
    let text = controls.find_map(|control| match control {
        PanelControlSpec::QuantityInput { id, expression, .. } if id == field => Some(expression),
        _ => None,
    });
    text.expect("a grid step").clone()
}

fn typed(settings: &GuiDocumentSettings, text: &str) -> Result<f64, String> {
    let mut panel = panel_of(settings);
    let value = PanelValue::Expression(text.into());
    panel.edit_field("x_snap_spacing", value).expect("a field");
    let read = read_document_settings(panel.spec().unwrap(), settings.clone())?;
    Ok(read.sketch.expect("sketch settings").x_snap_spacing)
}

#[test]
fn a_step_has_the_unit_and_the_decimal_places_of_the_document() {
    let mut settings = settings();
    assert_eq!(shown(&panel_of(&settings), "x_snap_spacing"), "5.000 mm");
    settings.units.length_unit = "in".into();
    settings.units.length_display_precision = 2;
    assert_eq!(shown(&panel_of(&settings), "y_snap_spacing"), "0.12 in");
}

#[test]
fn a_typed_step_can_have_its_own_unit() {
    let settings = settings();
    for (text, wanted) in [("3", 0.3), ("1,5", 0.15), ("2 cm", 2.0), ("1in", 2.54)] {
        let step = typed(&settings, text).expect("a good step");
        assert!((step - wanted).abs() < 1.0e-12, "{text}: {step}"); // tol:test
    }
}

#[test]
fn a_rounded_text_does_not_change_the_exact_step() {
    let mut settings = settings();
    let exact = 1.0 / 30.0;
    settings.sketch.as_mut().unwrap().x_snap_spacing = exact;
    let read = read_document_settings(panel_of(&settings).spec().unwrap(), settings).unwrap();
    assert_eq!(read.sketch.unwrap().x_snap_spacing, exact);
}

#[test]
fn a_step_that_makes_no_grid_is_refused_with_its_text() {
    for text in ["0", "-1", "abc", "2 deg", "NaN"] {
        let refusal = typed(&settings(), text).unwrap_err();
        let reason = "Invalid expression for X snap spacing";
        assert!(
            refusal.contains(reason) && refusal.contains(text),
            "{refusal}"
        );
    }
}

#[test]
fn a_left_field_shows_the_full_length_and_the_reason_of_a_refusal() {
    let mut panel = panel_of(&settings());
    let mut leave = |text: &str| {
        let value = PanelValue::Expression(text.into());
        panel.edit_field("y_snap_spacing", value).expect("a field");
        left_snap_spacing(panel.spec().unwrap(), "y_snap_spacing").expect("a grid step")
    };
    let good = leave("1");
    assert_eq!(
        (good.text.as_deref(), good.warning),
        (Some("1.000 mm"), None)
    );
    let zero = leave("0");
    assert_eq!(zero.text.as_deref(), Some("0.000 mm"));
    let reason = "Invalid expression for Y snap spacing";
    assert_eq!(zero.warning.as_deref(), Some(reason));
    assert_eq!(leave("abc").text, None);
    assert_eq!(
        left_snap_spacing(panel.spec().unwrap(), "length_unit"),
        None
    );
}

/// Draw one frame, with a letter from the keyboard; the answer is the texts of the window.
fn frame(
    panel: &mut GenericPropertyPanel,
    ctx: &mut imgui::Context,
    letter: Option<char>,
) -> Vec<crate::GuiAccessibleWidget> {
    if let Some(letter) = letter {
        ctx.io_mut().add_input_character(letter);
    }
    let guard = crate::accessibility::begin_frame_capture();
    panel.draw(ctx.frame(), None, &mut Vec::new());
    let widgets = crate::accessibility::finish_frame_capture(guard, [1., 1.]);
    ctx.render();
    widgets
}

#[test]
fn zero_gives_a_warning_when_the_keyboard_goes_to_the_next_field() {
    let mut panel = panel_of(&settings());
    let mut ctx = crate::test_context::create();
    ctx.set_ini_filename(None);
    ctx.io_mut().display_size = [1024., 768.];
    ctx.fonts().build_rgba32_texture();
    frame(&mut panel, &mut ctx, None);
    panel.focus_field("x_snap_spacing");
    for letter in [None, None, Some('0'), None] {
        frame(&mut panel, &mut ctx, letter);
    }
    panel.focus_field("y_snap_spacing");
    let mut widgets = Vec::new();
    for _ in 0..4 {
        widgets.extend(frame(&mut panel, &mut ctx, None));
    }
    let warning = "Invalid expression for X snap spacing";
    assert!(widgets.iter().any(|it| it.label == warning));
    assert_eq!(shown(&panel, "x_snap_spacing"), "0.000 mm");
}
