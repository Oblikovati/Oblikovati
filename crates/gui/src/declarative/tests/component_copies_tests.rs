// SPDX-License-Identifier: GPL-2.0-only
//! The Copy Components and Mirror Components windows (#4433).

use super::browser_rows_tests::Probe;
use crate::{
    GuiAccessibleRole, GuiAuthoringContext, GuiCommandState, GuiCopyAction, GuiCopyComponent,
    GuiCopyDraft, GuiCopyFile, GuiCopyKind, GuiCopyStatus, GuiCopyWindow, GuiPointerButton,
    GuiShellAction,
};

pub(super) fn window(kind: GuiCopyKind) -> GuiCopyWindow {
    let component = |id: u64, status| GuiCopyComponent {
        id,
        name: format!("Bolt:{id}"),
        status,
    };
    GuiCopyWindow {
        kind,
        draft: GuiCopyDraft::new(kind, false),
        assembly: "Top".into(),
        components: vec![
            component(1, GuiCopyStatus::NewFile),
            component(2, GuiCopyStatus::Exclude),
        ],
        plane: String::new(),
        files: vec![GuiCopyFile {
            source: "Bolt".into(),
            output: "Bolt_CPY".into(),
            display: "Bolt Copy".into(),
            location: "Source Path".into(),
            status: "New File".into(),
        }],
        can_increment: false,
        can_continue: true,
        refusal: String::new(),
    }
}

fn open(window: GuiCopyWindow) -> Probe {
    Probe::new(GuiCommandState {
        document: Some(12),
        authoring: GuiAuthoringContext::OtherDocument,
        copy_window: Some(window),
        ..Default::default()
    })
}

fn asked(probe: &mut Probe, label: &str) -> Vec<GuiCopyAction> {
    let actions = probe.press(label, GuiPointerButton::Left).into_iter();
    let actions = actions.filter_map(|action| match action {
        GuiShellAction::CopyComponents(action) => Some(action),
        _ => None,
    });
    actions.collect()
}

fn changed(probe: &mut Probe, label: &str) -> GuiCopyDraft {
    match &asked(probe, label)[..] {
        [GuiCopyAction::Change(draft)] => (**draft).clone(),
        other => panic!("{label}: expected one change, got {other:?}"),
    }
}

#[test]
fn a_status_control_changes_the_selected_component() {
    let _lease = crate::test_context::acquire();
    let mut probe = open(window(GuiCopyKind::Copy));
    assert!(!probe.find("Reuse").enabled, "no row is selected");
    assert_eq!(changed(&mut probe, "Bolt:1").row, Some(1));
    drop(probe);
    let mut chosen = window(GuiCopyKind::Copy);
    chosen.draft.row = Some(1);
    let mut probe = open(chosen);
    assert_eq!(probe.find("Copy to New File").checked, Some(true));
    let reuse = GuiCopyAction::SetStatus(1, GuiCopyStatus::Reuse);
    assert_eq!(asked(&mut probe, "Reuse"), [reuse]);
}

#[test]
fn each_row_tells_its_status() {
    let _lease = crate::test_context::acquire();
    let mut probe = open(window(GuiCopyKind::Mirror));
    for (name, status) in [("Bolt:1", "Mirrored"), ("Bolt:2", "Excluded")] {
        let row = probe.find(name);
        assert_eq!(row.role, GuiAccessibleRole::ListItem);
        assert_eq!(row.value.as_deref(), Some(status), "{name}");
    }
}

#[test]
fn an_origin_plane_button_gives_the_mirror_plane() {
    let _lease = crate::test_context::acquire();
    let mut probe = open(window(GuiCopyKind::Mirror));
    let plane = GuiCopyAction::Plane("YZ Plane");
    assert_eq!(asked(&mut probe, "YZ Plane"), [plane]);
    drop(probe);
    let mut probe = open(window(GuiCopyKind::Copy));
    assert!(!probe.labels().contains(&"YZ Plane".to_owned()));
}

#[test]
fn next_needs_a_component_and_shows_the_names() {
    let _lease = crate::test_context::acquire();
    let mut empty = window(GuiCopyKind::Copy);
    empty.can_continue = false;
    assert!(!open(empty).find("Next").enabled);
    assert!(changed(&mut open(window(GuiCopyKind::Copy)), "Next").names_files);
}

#[test]
fn an_empty_rule_has_a_warning_and_reset_gives_the_first_rule_back() {
    let _lease = crate::test_context::acquire();
    let mut names = window(GuiCopyKind::Mirror);
    names.draft.names_files = true;
    let mut probe = open(names.clone());
    let labels = probe.labels();
    assert!(!labels.contains(&"!".to_owned()));
    assert!(!probe.find("Increment").enabled);
    drop(probe);
    names.draft.file_rule.clear();
    names.can_continue = false;
    let mut probe = open(names);
    assert!(probe.labels().contains(&"!".to_owned()));
    assert!(!probe.find("OK").enabled);
    let _ = probe.press("Tokens", GuiPointerButton::Left);
    assert!(probe.labels().contains(&"Unique Number".to_owned()));
    let rule = changed(&mut probe, "Reset").file_rule;
    assert_eq!(rule, "<Source File Name>_MIR");
}
