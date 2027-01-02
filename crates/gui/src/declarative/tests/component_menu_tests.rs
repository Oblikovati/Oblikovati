// SPDX-License-Identifier: GPL-2.0-only
//! The menu, the Properties window, and the edited row of a component of an assembly (#4433).

use super::browser_rows_tests::{Probe, asks, assembly, bolt, open_branch};
use crate::*;
use oblikovati_api::types::{BOM_DEFAULT, BOM_REFERENCE};

fn grease() -> Probe {
    let mut probe = assembly();
    let browser = probe.request.commands.browser.as_mut().unwrap();
    browser.occurrences = vec![GuiBrowserOccurrence {
        name: "Grease:1".into(),
        virtual_: true,
        bom_default: "purchased".into(),
        ..bolt()
    }];
    probe
}

/// Open the BOM Structure list of the menu of Grease.
fn open_structures(probe: &mut Probe) {
    probe.press("Grease:1", GuiPointerButton::Right);
    let _ = probe.press("BOM Structure", GuiPointerButton::Left);
}

#[test]
fn a_virtual_component_has_no_document_to_open() {
    let _lease = crate::test_context::acquire();
    let mut probe = grease();
    probe.press("Grease:1", GuiPointerButton::Right);
    for (label, enabled) in [
        ("Open", false),
        ("Copy", false),
        ("Substitute", false),
        ("Add to New Folder", false),
        ("BOM Structure", true),
        ("Suppress", true),
        ("Properties", true),
    ] {
        assert_eq!(probe.find(label).enabled, enabled, "{label}");
    }
}

#[test]
fn the_row_of_a_virtual_component_has_its_picture() {
    let _lease = crate::test_context::acquire();
    let has_picture = |mut probe: Probe| {
        let labels = probe.labels();
        labels.iter().any(|label| label == "Virtual Component")
    };
    assert!(has_picture(grease()));
    assert!(!has_picture(assembly()), "Bolt has a file");
}

#[test]
fn the_menu_sets_and_clears_the_structure() {
    let _lease = crate::test_context::acquire();
    let mut probe = grease();
    let path = bolt().path;
    open_structures(&mut probe);
    assert_eq!(probe.find("Default (Purchased)").checked, Some(true));
    let structure = BOM_REFERENCE;
    let own = GuiBrowserChoice::SetOccurrenceStructure { path, structure };
    let chosen = probe.press("Reference", GuiPointerButton::Left);
    assert!(asks(&chosen, &own), "{chosen:?}");
    let browser = probe.request.commands.browser.as_mut().unwrap();
    browser.occurrences[0].bom_override = "reference".into();
    open_structures(&mut probe);
    assert_eq!(probe.find("Reference").checked, Some(true));
    let clear = GuiBrowserChoice::SetOccurrenceStructure {
        path: bolt().path,
        structure: BOM_DEFAULT,
    };
    let chosen = probe.press("Default (Purchased)", GuiPointerButton::Left);
    assert!(asks(&chosen, &clear), "{chosen:?}");
}

#[test]
fn a_component_with_a_file_opens_and_copies() {
    let _lease = crate::test_context::acquire();
    let mut probe = assembly();
    let path = bolt().path;
    for (label, choice) in [
        ("Open", GuiBrowserChoice::OpenOccurrence(path.clone())),
        ("Copy", GuiBrowserChoice::CopyOccurrence(path.clone())),
        (
            "Properties",
            GuiBrowserChoice::OccurrenceProperties(path.clone()),
        ),
        (
            "Open File Location",
            GuiBrowserChoice::OccurrenceFolder(path.clone()),
        ),
        (
            "Free Move",
            GuiBrowserChoice::FreeMoveOccurrence(path.clone()),
        ),
        ("Delete", GuiBrowserChoice::DeleteOccurrence(path)),
    ] {
        assert!(asks(&probe.choose("Bolt:1", label), &choice), "{label}");
    }
}

pub(super) fn properties(is_virtual: bool) -> GuiComponentProperties {
    GuiComponentProperties {
        path: bolt().path,
        name: "Grease:1".into(),
        structure: "Default (Purchased)".into(),
        is_virtual,
        suppressed: false,
        visible: true,
        enabled: true,
        grounded: false,
        appearance: "As Material".into(),
        offsets: std::array::from_fn(|_| "0.000 mm".into()),
        rows: vec![(GuiPropertyTab::Project, "Part Number".into(), "GR-1".into())],
        mass: Err("no mass".into()),
    }
}

#[test]
fn the_window_shows_each_value_on_its_tab() {
    let _lease = crate::test_context::acquire();
    let mut probe = grease();
    probe.request.commands.component_properties = Some(properties(true));
    probe.press("Project", GuiPointerButton::Left);
    assert_eq!(probe.find("GR-1").label, "GR-1");
    probe.press("Physical", GuiPointerButton::Left);
    assert_eq!(probe.find("no mass").label, "no mass");
    probe.press("Occurrence", GuiPointerButton::Left);
    for label in ["Appearance", "X", "Rz", "Visible", "Grounded"] {
        assert!(!probe.find(label).enabled, "{label}");
    }
    let suppress = GuiBrowserChoice::SetOccurrenceSuppressed {
        path: bolt().path,
        suppressed: true,
    };
    let chosen = probe.press("Suppress", GuiPointerButton::Left);
    assert!(asks(&chosen, &suppress), "{chosen:?}");
    let closed = probe.press("Done", GuiPointerButton::Left);
    assert!(closed.contains(&GuiShellAction::CloseComponentProperties));
}

#[test]
fn an_edited_component_is_a_row_between_the_other_ones() {
    let _lease = crate::test_context::acquire();
    let mut probe = assembly();
    let browser = probe.request.commands.browser.as_mut().unwrap();
    browser.edited_in = vec![GuiEditedLevel {
        assembly: "Machine".into(),
        components: vec!["Base:1".into(), "Frame:1".into(), "Cover:1".into()],
        edited: 1,
    }];
    let top = |probe: &mut Probe, label: &str| probe.find(label).bounds[1];
    let rows = ["Machine", "Base:1", "Frame:1", "Bolt:1", "Cover:1"];
    let tops = rows.map(|label| top(&mut probe, label));
    assert!(tops.is_sorted(), "{tops:?}");
    assert!(!probe.find("Cover:1").enabled);
}

#[test]
fn an_open_component_shows_the_branches_of_its_document() {
    let _lease = crate::test_context::acquire();
    let mut probe = assembly();
    open_branch(&mut probe, "Bolt:1");
    assert_eq!(
        probe.find("Model State: [Primary]").role,
        GuiAccessibleRole::TreeItem
    );
}

#[test]
fn the_suppression_notice_keeps_the_frequency_and_the_answer() {
    let _lease = crate::test_context::acquire();
    let mut probe = assembly();
    probe.request.commands.suppression_notice = true;
    probe.find("Suppressed components do not participate in the Bill of Materials.");
    probe.press("Always show this message", GuiPointerButton::Left);
    probe.press("Suppress for this session", GuiPointerButton::Left);
    let answer = probe.press("OK", GuiPointerButton::Left);
    let frequency = GuiShellAction::SetPromptFrequency {
        prompt: oblikovati_command_core::ApplicationPrompt::SuppressComponent,
        frequency: oblikovati_command_core::PromptFrequency::SuppressForSession,
    };
    let accepted = GuiShellAction::AnswerSuppression(true);
    assert!(
        answer.contains(&frequency) && answer.contains(&accepted),
        "{answer:?}"
    );
}

#[test]
fn the_center_of_gravity_message_keeps_the_frequency_only_with_ok() {
    let _lease = crate::test_context::acquire();
    let frequency = GuiShellAction::SetPromptFrequency {
        prompt: oblikovati_command_core::ApplicationPrompt::UpdateCenterOfGravity,
        frequency: oblikovati_command_core::PromptFrequency::SuppressPermanently,
    };
    for (answer, is_kept) in [("OK", true), ("Cancel", false)] {
        let mut probe = assembly();
        probe.request.commands.sheet_notice = Some(GuiSheetNotice {
            title: "Center of Gravity",
            text: "The center of gravity is out of date. Update now?".into(),
            answer: "OK",
        });
        probe.press("Always show this message", GuiPointerButton::Left);
        probe.press("Suppress permanently", GuiPointerButton::Left);
        let actions = probe.press(answer, GuiPointerButton::Left);
        assert_eq!(actions.contains(&frequency), is_kept, "{actions:?}");
        assert!(actions.contains(&GuiShellAction::CloseSheetNotice));
    }
}

#[test]
fn a_question_runs_its_command_only_with_ok() {
    let _lease = crate::test_context::acquire();
    let command = GuiShellAction::Command("Edit.DeleteModel.Confirm");
    for (answer, is_run) in [("OK", true), ("Cancel", false)] {
        let mut probe = assembly();
        probe.request.commands.sheet_notice = Some(GuiSheetNotice {
            title: crate::DELETE_MODEL_TITLE,
            text: "Delete model?".into(),
            answer: "OK",
        });
        let actions = probe.press(answer, GuiPointerButton::Left);
        assert_eq!(actions.contains(&command), is_run, "{actions:?}");
        assert!(actions.contains(&GuiShellAction::CloseSheetNotice));
    }
}

#[test]
fn the_button_help_of_a_tip_shows_the_steps_and_ok_closes_the_tip() {
    let _lease = crate::test_context::acquire();
    let mut probe = assembly();
    probe.request.commands.sheet_notice = Some(GuiSheetNotice {
        title: crate::SWEEP_TIP_TITLE,
        text: "Sweep requires a profile and a path.".into(),
        answer: "OK",
    });
    let actions = probe.press("Help", GuiPointerButton::Left);
    assert!(!actions.contains(&GuiShellAction::CloseSheetNotice));
    let steps = crate::notice_help(crate::SWEEP_TIP_TITLE).unwrap();
    probe.find(steps);
    let actions = probe.press("OK", GuiPointerButton::Left);
    assert!(actions.contains(&GuiShellAction::CloseSheetNotice));
}

#[test]
fn the_message_about_an_outdated_component_offers_its_frequency() {
    let _lease = crate::test_context::acquire();
    let mut probe = assembly();
    probe.request.commands.sheet_notice = Some(GuiSheetNotice {
        title: crate::OUTDATED_COMPONENT_TITLE,
        text: "Plate needs an update.".into(),
        answer: "OK",
    });
    probe.press("Always show this message", GuiPointerButton::Left);
    probe.press("Suppress for this session", GuiPointerButton::Left);
    let actions = probe.press("OK", GuiPointerButton::Left);
    let frequency = GuiShellAction::SetPromptFrequency {
        prompt: oblikovati_command_core::ApplicationPrompt::OutdatedComponent,
        frequency: oblikovati_command_core::PromptFrequency::SuppressForSession,
    };
    assert!(actions.contains(&frequency), "{actions:?}");
    assert!(actions.contains(&GuiShellAction::CloseSheetNotice));
}

#[test]
fn the_layout_dialog_shows_its_component_and_gives_each_answer() {
    let _lease = crate::test_context::acquire();
    let answers = [
        ("Browse", GuiLayoutAnswer::Browse),
        ("OK", GuiLayoutAnswer::Accept),
        ("Cancel", GuiLayoutAnswer::Cancel),
    ];
    for (label, answer) in answers {
        let mut probe = assembly();
        probe.request.commands.layout_component = Some("/work/Bolt.opd".into());
        let name = probe.find("Document Name");
        assert_eq!(name.value.as_deref(), Some("/work/Bolt.opd"));
        let actions = probe.press(label, GuiPointerButton::Left);
        let wanted = GuiShellAction::LayoutComponent(answer);
        assert!(actions.contains(&wanted), "{actions:?}");
    }
}

#[test]
fn the_layout_dialog_without_a_component_cannot_be_accepted() {
    let _lease = crate::test_context::acquire();
    let mut probe = assembly();
    probe.request.commands.layout_component = Some(String::new());
    assert!(!probe.find("OK").enabled);
    assert!(probe.find("Browse").enabled);
}
