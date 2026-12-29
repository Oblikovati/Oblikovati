// SPDX-License-Identifier: GPL-2.0-only
//! The row of presets of a feature panel (#4401).
use super::panel_tests::{click, click_events, draw_once, small_context};
use super::{full_test_panel_spec, *};
use crate::GuiAccessibleWidget;
use crate::declarative::panel_presets::{FirstSettings, PresetAction, PresetOrder, PresetRow};

fn panel_with(row: PresetRow) -> GenericPropertyPanel {
    let mut panel = GenericPropertyPanel::default();
    panel.open(full_test_panel_spec());
    // Only the panel of a feature has a preview, and only this panel shows the row.
    panel.offer_preview();
    panel.offer_presets(row);
    panel
}

fn two_presets() -> PresetRow {
    PresetRow {
        names: vec!["Boss".into(), "Rib".into()],
        current: Some("Rib".into()),
        ..PresetRow::default()
    }
}

fn widget<'a>(widgets: &'a [GuiAccessibleWidget], label: &str) -> &'a GuiAccessibleWidget {
    let found = widgets.iter().find(|it| it.label == label);
    found.unwrap_or_else(|| panic!("{label}: expected in the panel, got {widgets:?}"))
}

#[test]
fn the_row_selects_a_preset_or_none_and_makes_a_new_one() {
    let (mut panel, mut ctx) = (panel_with(two_presets()), small_context());
    draw_once(&mut panel, &mut ctx);
    let widgets = draw_once(&mut panel, &mut ctx);
    assert_eq!(widget(&widgets, "Preset").value.as_deref(), Some("Rib"));
    for (name, wanted) in [("Boss", Some("Boss".to_owned())), ("No Preset", None)] {
        click(&mut panel, &mut ctx, "Preset");
        let events = click_events(&mut panel, &mut ctx, name);
        let action = PresetAction::Select(wanted);
        assert_eq!(events, [PropertyPanelEvent::Preset(action)]);
    }
    let events = click_events(&mut panel, &mut ctx, "Add Preset");
    assert_eq!(events, [PropertyPanelEvent::Preset(PresetAction::SaveNew)]);
}

#[test]
fn the_menu_has_the_order_and_the_start_of_a_new_feature() {
    let (mut panel, mut ctx) = (panel_with(two_presets()), small_context());
    for (row, action) in [
        ("Save Current Preset", PresetAction::SaveCurrent),
        ("Delete Current Preset", PresetAction::DeleteCurrent),
        (
            "Alphanumeric",
            PresetAction::Sort(PresetOrder::Alphanumeric),
        ),
        (
            "Last Used",
            PresetAction::StartWith(FirstSettings::LastUsed),
        ),
    ] {
        click(&mut panel, &mut ctx, "Preset Settings");
        let events = click_events(&mut panel, &mut ctx, row);
        assert_eq!(events, [PropertyPanelEvent::Preset(action)], "{row}");
    }
}

#[test]
fn without_a_selected_preset_the_menu_cannot_change_one() {
    let (mut panel, mut ctx) = (panel_with(PresetRow::default()), small_context());
    let menu = click(&mut panel, &mut ctx, "Preset Settings");
    for name in [
        "Save Current Preset",
        "Rename Current Preset",
        "Delete Current Preset",
        "Use Current Preset",
    ] {
        assert!(!widget(&menu, name).enabled, "{name}");
    }
    assert_eq!(widget(&menu, "Recently Used").checked, Some(true));
    widget(&menu, "New Extrude Default");
}

#[test]
fn rename_opens_a_field_with_the_name() {
    let (mut panel, mut ctx) = (panel_with(two_presets()), small_context());
    click(&mut panel, &mut ctx, "Preset Settings");
    click(&mut panel, &mut ctx, "Rename Current Preset");
    let widgets = draw_once(&mut panel, &mut ctx);
    let field = widget(&widgets, "Preset Name");
    assert_eq!(field.value.as_deref(), Some("Rib"));
    ctx.io_mut().add_key_event(imgui::Key::Enter, true);
    let events = super::panel_tests::events_of_frames(&mut panel, &mut ctx);
    let renamed = PresetAction::Rename("Rib".into());
    assert_eq!(events, [PropertyPanelEvent::Preset(renamed)]);
}

#[test]
fn a_hidden_row_comes_back_with_the_menu_of_the_panel() {
    let row = PresetRow {
        is_hidden: true,
        ..two_presets()
    };
    let (mut panel, mut ctx) = (panel_with(row), small_context());
    draw_once(&mut panel, &mut ctx);
    let widgets = draw_once(&mut panel, &mut ctx);
    assert!(!widgets.iter().any(|it| it.label == "Preset"));
    click(&mut panel, &mut ctx, "Advanced Settings");
    let events = click_events(&mut panel, &mut ctx, "Hide Presets");
    let shown = PresetAction::Hide(false);
    assert_eq!(events, [PropertyPanelEvent::Preset(shown)]);
}

#[test]
fn advanced_settings_toggles_single_enter_to_finish_command() {
    let (mut panel, mut ctx) = (panel_with(two_presets()), small_context());
    draw_once(&mut panel, &mut ctx);
    click(&mut panel, &mut ctx, "Advanced Settings");
    let widgets = draw_once(&mut panel, &mut ctx);
    assert_eq!(
        widget(&widgets, "Single ENTER to finish command").checked,
        Some(true)
    );
    click(&mut panel, &mut ctx, "Single ENTER to finish command");
    click(&mut panel, &mut ctx, "Advanced Settings");
    let widgets = draw_once(&mut panel, &mut ctx);
    assert_eq!(
        widget(&widgets, "Single ENTER to finish command").checked,
        Some(false)
    );
}
