// SPDX-License-Identifier: GPL-2.0-only
//! The named settings of a feature panel (#4401).

use crate::declarative::panel_presets::{
    FirstSettings, PanelPresets, PresetAction, PresetOrder, PresetValue, panel_settings,
};
use oblikovati_command_core::{PanelControlSpec, PanelSection, PropertyPanelSpec, SelectorKind};
use oblikovati_foundation::Dimension;

fn size(id: &str, expression: &str) -> PanelControlSpec {
    PanelControlSpec::QuantityInput {
        id: id.into(),
        label: id.into(),
        dimension: Dimension::Length,
        expression: expression.into(),
        parameter_menu: false,
    }
}

fn choice(id: &str, selected: &str) -> PanelControlSpec {
    PanelControlSpec::EnumChoice {
        id: id.into(),
        label: id.into(),
        options: vec![selected.into()],
        selected: selected.into(),
        radio: false,
    }
}

fn extrude(distance: &str) -> PropertyPanelSpec {
    let mut panel = PropertyPanelSpec::new("Create.Extrude", "Extrude");
    let profiles = PanelControlSpec::Selector {
        id: "profiles".into(),
        label: "Profiles".into(),
        kind: SelectorKind::Profile,
        min_count: 1,
        max_count: None,
        selected_count: 1,
    };
    let behavior = vec![
        choice("direction", "Default"),
        size("distance", distance),
        choice("boolean", "Join"),
    ];
    for (id, controls) in [("input", vec![profiles]), ("behavior", behavior)] {
        panel.sections.push(PanelSection {
            id: id.into(),
            title: id.into(),
            collapsed: false,
            controls,
        });
    }
    panel
}

fn saved(distances: &[&str]) -> PanelPresets {
    let mut presets = PanelPresets::default();
    for distance in distances {
        let panel = extrude(distance);
        presets.apply(&PresetAction::SaveNew, &panel).unwrap();
    }
    presets
}

fn select(name: &str) -> PresetAction {
    PresetAction::Select(Some(name.into()))
}

#[test]
fn a_new_preset_has_the_behavior_as_name_and_no_geometry() {
    let mut presets = saved(&["8 mm", "8 mm"]);
    let row = presets.row("Create.Extrude");
    assert_eq!(row.current.as_deref(), Some("Default_8 mm (2)"));
    assert_eq!(row.names, ["Default_8 mm (2)", "Default_8 mm"]);
    assert!(presets.row("Create.Revolve").names.is_empty());
    let taken = presets.apply(&select("Default_8 mm"), &extrude("3 mm"));
    let taken = taken.unwrap();
    assert_eq!(taken["distance"], PresetValue::Expression("8 mm".into()));
    assert!(!taken.contains_key("profiles"));
    let none = presets.apply(&PresetAction::Select(None), &extrude("3 mm"));
    assert!(none.unwrap().is_empty(), "the panel keeps its values");
    assert_eq!(presets.row("Create.Extrude").current, None);
}

#[test]
fn the_current_preset_can_change_its_values_and_its_name_and_go_away() {
    let mut presets = saved(&["8 mm", "9 mm"]);
    let panel = extrude("12 mm");
    presets.apply(&PresetAction::SaveCurrent, &panel).unwrap();
    presets
        .apply(&PresetAction::Rename("Boss".into()), &panel)
        .unwrap();
    let taken = presets.apply(&select("Boss"), &panel).unwrap();
    assert_eq!(taken["distance"], PresetValue::Expression("12 mm".into()));
    for name in ["Default_8 mm", " ", "No Preset"] {
        let refused = presets.apply(&PresetAction::Rename(name.into()), &panel);
        assert!(
            refused
                .unwrap_err()
                .contains(&format!("got {:?}", name.trim()))
        );
    }
    presets.apply(&PresetAction::DeleteCurrent, &panel).unwrap();
    assert_eq!(presets.row("Create.Extrude").names, ["Default_8 mm"]);
    for action in [
        PresetAction::DeleteCurrent,
        PresetAction::SaveCurrent,
        select("Boss"),
    ] {
        let refused = presets.apply(&action, &panel).unwrap_err();
        assert!(refused.contains("expected a selected preset"), "{refused}");
    }
}

#[test]
fn the_list_has_the_order_that_the_user_wants() {
    let mut presets = saved(&["9 mm", "8 mm", "7 mm"]);
    let panel = extrude("5 mm");
    presets.apply(&select("Default_9 mm"), &panel).unwrap();
    presets.apply(&select("Default_8 mm"), &panel).unwrap();
    presets.apply(&PresetAction::SaveCurrent, &panel).unwrap();
    for (order, expected) in [
        (PresetOrder::RecentlyUsed, ["8", "9", "7"]),
        (PresetOrder::DateCreated, ["7", "8", "9"]),
        (PresetOrder::Alphanumeric, ["7", "8", "9"]),
        (PresetOrder::LastModified, ["8", "7", "9"]),
    ] {
        presets.apply(&PresetAction::Sort(order), &panel).unwrap();
        let names = expected.map(|size| format!("Default_{size} mm"));
        assert_eq!(presets.row("Create.Extrude").names, names, "{order:?}");
    }
}

#[test]
fn a_new_feature_starts_with_the_settings_that_the_user_wants() {
    let mut presets = saved(&["8 mm"]);
    let used = extrude("12 mm");
    let settings = panel_settings(&used);
    presets.note_used("Create.Extrude", settings);
    assert!(presets.first_settings("Create.Extrude").is_empty());
    assert!(presets.first_settings("Create.Revolve").is_empty());
    let first = PresetAction::StartWith;
    assert!(
        presets
            .apply(&first(FirstSettings::CurrentPreset), &used)
            .is_err()
    );
    presets.apply(&select("Default_8 mm"), &used).unwrap();
    for (start, distance) in [
        (FirstSettings::CurrentPreset, "8 mm"),
        (FirstSettings::LastUsed, "12 mm"),
    ] {
        presets.apply(&first(start), &used).unwrap();
        let text = serde_json::to_string(&presets).unwrap();
        let mut presets: PanelPresets = serde_json::from_str(&text).unwrap();
        let settings = presets.first_settings("Create.Extrude");
        let expected = PresetValue::Expression(distance.into());
        assert_eq!(settings["distance"], expected, "{start:?}");
    }
    presets.apply(&PresetAction::DeleteCurrent, &used).unwrap();
    let row = presets.row("Create.Extrude");
    assert_eq!(row.first_settings, FirstSettings::NoPreset);
}

#[test]
fn an_edit_shows_no_preset_and_a_hidden_row_is_hidden_for_all_commands() {
    let mut presets = saved(&["8 mm"]);
    presets.show_no_preset("Create.Extrude");
    assert_eq!(presets.row("Create.Extrude").current, None);
    presets
        .apply(&PresetAction::Hide(true), &extrude("8 mm"))
        .unwrap();
    assert!(presets.row("Create.Revolve").is_hidden);
}
