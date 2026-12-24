// SPDX-License-Identifier: GPL-2.0-only
//! Unit tests for `GenericPropertyPanel` and `PropertyPanelRenderer`.

use super::{full_test_panel_spec, *};
use oblikovati_command_core::{CustomViewId, PanelValue};
use oblikovati_foundation::{Diagnostic, Severity};

#[test]
fn generic_property_panel_renders_all_controls_presets_validation_and_custom_views() {
    let mut panel = GenericPropertyPanel::default();
    let spec = full_test_panel_spec();
    panel.open(spec);
    assert!(panel.is_open());
    assert_eq!(panel.active_selector(), Some("profiles"));
    assert_eq!(panel.trigger_ok(), Some(PropertyPanelEvent::Ok));
    assert_eq!(panel.trigger_apply(), Some(PropertyPanelEvent::Apply));

    let preset_events = panel.apply_preset("10 mm Cut");
    assert_eq!(preset_events.len(), 4);
    assert!(
        panel
            .edit_field("label", PanelValue::Text(String::new()))
            .is_some()
    );
    assert!(
        panel.trigger_ok().is_none(),
        "empty required text field must block OK via spec.validate()"
    );
    assert!(
        panel
            .edit_field("label", PanelValue::Text("Boss1".into()))
            .is_some()
    );
    assert!(
        panel
            .edit_field("profiles", PanelValue::Selection(vec!["P1".into()]))
            .is_some()
    );
    assert!(
        panel
            .edit_field("unknown", PanelValue::Toggle(true))
            .is_none()
    );

    panel.push_diagnostic(Diagnostic::new(
        Severity::Warning,
        "W1",
        "Check draft angle",
    ));
    let updated = panel.active_spec().unwrap().clone();
    panel.update_spec(updated);

    let mut ctx = crate::test_context::create();
    ctx.set_ini_filename(None);
    ctx.io_mut().display_size = [1024., 768.];
    ctx.fonts().build_rgba32_texture();
    let mut custom_seen = Vec::new();
    let mut events = Vec::new();
    {
        let ui = ctx.frame();
        let mut drawer = |_ui: &imgui::Ui, id: &CustomViewId| custom_seen.push(id.0.clone());
        panel.draw(ui, Some(&mut drawer), &mut events);
    }
    let _ = ctx.render();
    assert_eq!(custom_seen, ["sketch.rich_text"]);

    assert_eq!(panel.trigger_cancel(), Some(PropertyPanelEvent::Cancel));
    assert!(!panel.is_open());
}

/// The Section View panel was longer than its window, and OK was below the lower border.
#[test]
fn the_buttons_of_a_long_panel_stay_in_its_window() {
    let mut spec = full_test_panel_spec();
    let section = spec.sections[0].clone();
    spec.sections = vec![section; 20];
    let mut panel = GenericPropertyPanel::default();
    panel.open(spec);
    let mut ctx = crate::test_context::create();
    ctx.set_ini_filename(None);
    ctx.io_mut().display_size = [1024., 768.];
    ctx.fonts().build_rgba32_texture();
    let mut widgets = Vec::new();
    for _ in 0..2 {
        let guard = crate::accessibility::begin_frame_capture();
        panel.draw(ctx.frame(), None, &mut Vec::new());
        widgets = crate::accessibility::finish_frame_capture(guard, [1., 1.]);
        let _ = ctx.render();
    }
    let bounds = |label: &str| {
        let widget = widgets.iter().find(|widget| widget.label == label);
        widget
            .unwrap_or_else(|| panic!("{label}: {widgets:?}"))
            .bounds
    };
    let [_, top, _, end] = bounds("Extrude");
    for button in ["OK", "Apply", "Cancel"] {
        let [_, y, _, below] = bounds(button);
        assert!(
            y > top && below < end,
            "{button} to {below}, window to {end}"
        );
    }
}

/// A caption alone does not tell a screen reader what a field holds.
#[test]
fn the_fields_of_a_panel_tell_their_values() {
    let mut panel = GenericPropertyPanel::default();
    panel.open(full_test_panel_spec());
    let mut ctx = crate::test_context::create();
    ctx.set_ini_filename(None);
    ctx.io_mut().display_size = [1024., 768.];
    ctx.fonts().build_rgba32_texture();
    let mut widgets = Vec::new();
    for _ in 0..2 {
        let guard = crate::accessibility::begin_frame_capture();
        panel.draw(ctx.frame(), None, &mut Vec::new());
        widgets = crate::accessibility::finish_frame_capture(guard, [1., 1.]);
        let _ = ctx.render();
    }
    for (label, value) in [
        ("Profiles", "1/4"),
        ("Distance", "25 mm"),
        ("Direction", "Positive"),
    ] {
        let widget = widgets.iter().find(|widget| widget.label == label);
        let shown = widget.and_then(|widget| widget.value.as_deref());
        assert_eq!(shown, Some(value), "{label}: {widgets:?}");
    }
}

/// One frame of a window with a long list of fields. The result is the scroll position.
fn scrolled_frame(ctx: &mut imgui::Context, is_open: bool, scroll_to: Option<f32>) -> f32 {
    let mut position = 0.0;
    let ui = ctx.frame();
    if is_open {
        let window = ui
            .window("Panel")
            .size([200., 200.], imgui::Condition::Always);
        window.build(|| {
            crate::widget_abi::scrolling_fields(ui, c"##fields", 20., || {
                scroll_to.into_iter().for_each(|to| ui.set_scroll_y(to));
                position = ui.scroll_y();
                ui.dummy([10., 2000.]);
            });
        });
    }
    let _ = ctx.render();
    position
}

#[test]
fn a_panel_that_opens_again_shows_its_first_fields() {
    let mut ctx = crate::test_context::create();
    ctx.set_ini_filename(None);
    ctx.io_mut().display_size = [1024., 768.];
    ctx.fonts().build_rgba32_texture();
    for scroll_to in [None, None, Some(300.)] {
        scrolled_frame(&mut ctx, true, scroll_to);
    }
    assert_eq!(scrolled_frame(&mut ctx, true, None), 300.0);
    scrolled_frame(&mut ctx, false, None);
    scrolled_frame(&mut ctx, true, None);
    assert_eq!(scrolled_frame(&mut ctx, true, None), 0.0);
}
