// SPDX-License-Identifier: GPL-2.0-only
//! The Style and Standard Editor tells the host each thing that the user does (#4434).

use super::browser_rows_tests::{Probe, assembly};
use crate::*;
use oblikovati_command_core::{PanelControlSpec, PanelSection, PanelValue};

fn editor() -> Probe {
    let mut probe = assembly();
    let toggle = PanelControlSpec::Toggle {
        id: "unit_string".into(),
        label: "Unit String".into(),
        checked: false,
    };
    probe.request.commands.style_editor = Some(GuiStyleEditor {
        styles: vec![("Default (ISO)".into(), true), ("Old".into(), false)],
        selected: "Default (ISO)".into(),
        pages: vec![PanelSection {
            id: "Units".into(),
            title: "Units".into(),
            collapsed: false,
            controls: vec![toggle],
        }],
        ..GuiStyleEditor::default()
    });
    probe.press("Units", GuiPointerButton::Left);
    probe
}

fn does(probe: &mut Probe, label: &str, expected: GuiStyleEditorAction) {
    let actions = probe.press(label, GuiPointerButton::Left);
    let expected = GuiShellAction::StyleEditor(expected);
    assert!(actions.contains(&expected), "{label}: {actions:?}");
}

#[test]
fn save_and_reset_wait_for_a_change() {
    let _lease = crate::test_context::acquire();
    let mut probe = editor();
    assert!(!probe.find("Save").enabled && !probe.find("Reset").enabled);
    let on = GuiStyleEditorAction::Set("unit_string".into(), PanelValue::Toggle(true));
    does(&mut probe, "Unit String", on);
    let shown = probe.request.commands.style_editor.as_mut().unwrap();
    shown.changed = true;
    does(&mut probe, "Save", GuiStyleEditorAction::Save);
    does(&mut probe, "Reset", GuiStyleEditorAction::Reset);
    does(
        &mut probe,
        "Old",
        GuiStyleEditorAction::Select("Old".into()),
    );
    does(
        &mut probe,
        "Save and Close",
        GuiStyleEditorAction::SaveAndClose,
    );
}

#[test]
fn a_new_style_starts_with_the_suggested_name() {
    let _lease = crate::test_context::acquire();
    let mut probe = editor();
    does(&mut probe, "New", GuiStyleEditorAction::AskName);
    let shown = probe.request.commands.style_editor.as_mut().unwrap();
    shown.new_style = Some("Copy of Default (ISO)".into());
    let _ = probe.press("Name", GuiPointerButton::Left);
    assert_eq!(probe.find("Add to standard").checked, Some(true));
    let create = GuiStyleEditorAction::Create("Copy of Default (ISO)".into(), true);
    does(&mut probe, "OK", create);
}
