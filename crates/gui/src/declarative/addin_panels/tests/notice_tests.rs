// SPDX-License-Identifier: GPL-2.0-only
//! The questions, tips, progress bars, messages, and file dialogs of the add-ins (#4423).

use super::panel_window::PanelWindow;
use crate::DeclarativeGuiEvent;
use oblikovati_api::{types::*, wire::*};
use oblikovati_command_core::{AddInPanelEvent, AddInPanelSpecs};

fn did(event: AddInPanelEvent) -> Vec<DeclarativeGuiEvent> {
    vec![DeclarativeGuiEvent::AddInPanel(event)]
}

fn question(restriction: PromptRestriction) -> AddInPanelSpecs {
    AddInPanelSpecs {
        prompts: vec![ShowPromptArgs {
            id: "q".into(),
            message: "Replace the mesh?".into(),
            buttons: ["Yes", "No"].map(String::from).to_vec().into(),
            restriction,
            ..Default::default()
        }],
        ..Default::default()
    }
}

#[test]
fn a_question_gives_the_answer_and_can_remember_it() {
    let mut window = PanelWindow::new(question(PROMPT_ALLOW_REMEMBER));
    assert!(window.has("Replace the mesh?"));
    window.click("Remember my answer");
    let answered = did(AddInPanelEvent::PromptAnswered {
        prompt: "q".into(),
        answer: "No".into(),
        remembered: true,
    });
    assert_eq!(window.click("No"), answered);
    window.show(AddInPanelSpecs::default());
    assert!(!window.has("No"));
    window.show(question(PROMPT_ALWAYS_ASK));
    assert!(window.has("Yes") && !window.has("Remember my answer"));
}

#[test]
fn a_question_is_in_front_of_a_modal_dialog() {
    let dialog = ModalDialogSpec {
        id: "m".into(),
        title: "Setup".into(),
        ..Default::default()
    };
    let mut specs = question(PROMPT_ALWAYS_ASK);
    specs.modals = vec![dialog];
    let mut window = PanelWindow::new(specs.clone());
    assert!(window.has("Question") && !window.has("Setup"));
    specs.prompts.clear();
    window.show(specs);
    assert!(window.has("Setup") && !window.has("Question"));
}

#[test]
fn a_tip_opens_closes_and_hides() {
    let tip = RegisterBalloonTipArgs {
        id: "t".into(),
        title: "Solved".into(),
        text: "The study is ready.".into(),
        ..Default::default()
    };
    let mut window = PanelWindow::new(AddInPanelSpecs {
        balloon_tips: vec![tip],
        ..Default::default()
    });
    let place = window.widget("Solved").bounds;
    assert!(place[0] > 640. && place[1] > 450., "{place:?}");
    let tip = || "t".to_owned();
    let clicked = did(AddInPanelEvent::BalloonTipClicked { tip: tip() });
    assert_eq!(window.click("Solved"), clicked);
    for (label, suppressed) in [("Close", false), ("Do not show again", true)] {
        let closed = did(AddInPanelEvent::BalloonTipClosed {
            tip: tip(),
            suppressed,
        });
        assert_eq!(window.click(label), closed);
    }
}

fn bar(id: i64, steps: i64, step: i64, message: &str) -> (BeginProgressArgs, UpdateProgressArgs) {
    let begin = BeginProgressArgs {
        steps,
        message: message.into(),
    };
    let now = UpdateProgressArgs {
        id,
        step,
        message: message.into(),
    };
    (begin, now)
}

#[test]
fn a_progress_bar_shows_its_part_and_cancels_the_innermost_one() {
    let mut window = PanelWindow::new(AddInPanelSpecs {
        progress: vec![bar(1, 4, 1, "Study"), bar(2, 0, 0, "Mesh")],
        ..Default::default()
    });
    assert!(window.has("Study") && window.has("25 %"));
    assert!(window.has("Mesh") && window.has("In progress"));
    let cancelled = did(AddInPanelEvent::ProgressCancelled { bar: 2 });
    assert_eq!(window.click("Cancel"), cancelled);
}

#[test]
fn the_message_center_shows_each_section() {
    let entry = |text: &str, severity| MessageEntry {
        text: text.into(),
        severity,
    };
    let inner = MessageSectionView {
        title: "Mesh".into(),
        messages: Some(vec![entry("No volume", SEVERITY_ERROR)]),
        ..Default::default()
    };
    let root = MessageSectionView {
        messages: Some(vec![entry("Started", SEVERITY_INFO)]),
        sections: Some(vec![inner]),
        ..Default::default()
    };
    let messages = ListErrorsResult {
        root,
        ..Default::default()
    };
    let mut window = PanelWindow::new(AddInPanelSpecs {
        messages: Some(messages),
        ..Default::default()
    });
    for text in ["Messages", "Started", "Mesh", "No volume"] {
        assert!(window.has(text), "{text}");
    }
}

/// The folder of this crate: the dialog only reads it.
fn file_dialog(save: bool, filter: &str) -> AddInPanelSpecs {
    AddInPanelSpecs {
        file_dialogs: vec![ShowFileDialogArgs {
            id: "f".into(),
            title: "Pick a file".into(),
            save,
            filter: filter.into(),
            initial_dir: env!("CARGO_MANIFEST_DIR").into(),
            ..Default::default()
        }],
        ..Default::default()
    }
}

fn chosen(paths: &[&str]) -> Vec<DeclarativeGuiEvent> {
    let folder = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let paths = paths
        .iter()
        .map(|name| folder.join(name).display().to_string());
    did(AddInPanelEvent::FilesChosen {
        dialog: "f".into(),
        paths: paths.collect(),
    })
}

#[test]
fn a_file_dialog_opens_only_a_file_that_exists() {
    let mut window = PanelWindow::new(file_dialog(false, "Manifest|*.toml|All|*.*"));
    assert!(window.has("Pick a file"));
    let filter = window.widget("Files of type").value;
    assert_eq!(filter.as_deref(), Some("Manifest"));
    window.click("File name");
    window.type_text("absent.toml");
    assert!(window.click("Open").is_empty());
    assert!(
        window
            .widgets()
            .iter()
            .any(|one| one.label.ends_with("absent.toml does not exist."))
    );
    assert_eq!(window.click("Cancel"), chosen(&[]));

    window.show(AddInPanelSpecs::default());
    window.show(file_dialog(false, ""));
    window.click("File name");
    window.type_text("Cargo.toml");
    assert_eq!(window.click("Open"), chosen(&["Cargo.toml"]));
}

#[test]
fn a_file_dialog_adds_the_ending_and_asks_before_it_replaces() {
    let mut window = PanelWindow::new(file_dialog(true, "Manifest|*.toml"));
    window.click("File name");
    window.type_text("new");
    assert_eq!(window.click("Save"), chosen(&["new.toml"]));

    window.show(AddInPanelSpecs::default());
    window.show(file_dialog(true, "Manifest|*.toml"));
    window.click("File name");
    window.type_text("Cargo");
    assert!(window.click("Save").is_empty());
    assert_eq!(window.click("Replace"), chosen(&["Cargo.toml"]));
}
