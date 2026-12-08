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
