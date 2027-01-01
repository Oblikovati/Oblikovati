// SPDX-License-Identifier: GPL-2.0-only
//! The fields of the Cross Section Editor (#4405).
use super::{group::SectionGroup, panel::*};
use oblikovati_command_core::{PanelControlSpec as Control, PanelValue, PropertyPanelSpec};

fn group() -> SectionGroup {
    SectionGroup::named("G".into(), Vec::new())
}

fn panel(group: &SectionGroup) -> PropertyPanelSpec {
    editor_panel(&Edited {
        groups: std::slice::from_ref(group),
        current: 0,
        is_live: false,
    })
}

/// Each field of the window must have its value in the group.
#[test]
fn each_field_of_the_window_changes_the_group() {
    let window = ["Group", LIVE, ALL_OBJECTS];
    let spec = panel(&group());
    let controls = spec.sections.iter().flat_map(|it| &it.controls);
    for control in controls.filter(|it| !window.contains(&it.id())) {
        let value = match control {
            Control::Toggle { checked, .. } => PanelValue::Toggle(!checked),
            Control::QuantityInput { .. } => PanelValue::Expression("7".into()),
            Control::TextInput { .. } => PanelValue::Text("H".into()),
            Control::EnumChoice { .. } => PanelValue::Choice("Y".into()),
            _ => continue,
        };
        let mut edited = group();
        assert!(edited.edit(control.id(), &value), "{}", control.id());
        assert_ne!(edited, group(), "{}", control.id());
    }
    assert!(!group().edit("X Colour", &PanelValue::Toggle(true)));
}

#[test]
fn a_range_is_open_only_without_the_automatic_one() {
    let mut own = group();
    assert!(panel(&own).disabled_fields.contains("X Start"));
    own.axes[0].automatic = false;
    let spec = panel(&own);
    assert!(!spec.disabled_fields.contains("X Start"));
    assert!(spec.disabled_fields.contains("Y Start") && spec.is_valid());
}

#[test]
fn without_a_group_the_window_offers_a_new_one() {
    let spec = editor_panel(&Edited {
        groups: &[],
        current: 0,
        is_live: false,
    });
    assert_eq!(spec.sections[0].controls.len(), 1);
}
