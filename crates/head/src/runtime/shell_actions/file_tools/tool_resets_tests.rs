// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use crate::runtime::tests::part_panel_picks_tests::{change, frame, runtime_over_box};
use oblikovati_command_core::PanelValue;
use oblikovati_foundation::{ApplicationPrompt, PromptFrequency, PromptPreferences};
use oblikovati_workspace::MemoryDocumentFiles;

const LIMIT: &str = "Max File before Overwrite";

/// A runtime with its options in `folder`, and with an option that the user changed.
fn changed_runtime(folder: &std::path::Path) -> DesktopRuntime<MemoryDocumentFiles> {
    let mut rt = runtime_over_box();
    let options = folder.join("options.yaml");
    rt.frame.prompt_prefs_path = Some(options.clone());
    let prompt = ApplicationPrompt::OutdatedComponent;
    let asked = PromptPreferences::default().with(prompt, PromptFrequency::SuppressPermanently);
    prompt_preferences::save_to_path(&options, asked).unwrap();
    rt.frame.prompt_preferences = asked;
    rt.start_command("File.Checkpoint").unwrap();
    change(&mut rt, LIMIT, PanelValue::Text("7".into()));
    assert!(rt.commit_file_panel());
    assert_eq!(shown_limit(&mut rt), "7");
    rt
}

fn shown_limit(rt: &mut DesktopRuntime<MemoryDocumentFiles>) -> String {
    rt.start_command("File.Checkpoint").unwrap();
    let panel = rt.shell.property_panel().active_spec().cloned();
    let text = object_looks::text_of(&panel.expect("the panel"), LIMIT).map(str::to_owned);
    text.unwrap()
}

#[test]
fn a_reset_of_the_tools_keeps_the_answers_to_the_questions() {
    let _lease = crate::test_context::acquire();
    let folder = tempfile::tempdir().unwrap();
    let mut rt = changed_runtime(folder.path());
    rt.start_command(RESET_ALL).unwrap();
    assert_eq!(shown_limit(&mut rt), "100");
    let stored = prompt_preferences::load_from_path(&folder.path().join("options.yaml"));
    assert_ne!(stored.unwrap(), PromptPreferences::default());
}

#[test]
fn a_factory_reset_asks_before_it_changes_the_options() {
    let _lease = crate::test_context::acquire();
    let folder = tempfile::tempdir().unwrap();
    let mut rt = changed_runtime(folder.path());
    rt.start_command(COMMAND).unwrap();
    let press = PanelValue::Toggle(true);
    change(&mut rt, FACTORY_RESET_TITLE, press);
    assert_eq!(
        rt.frame.sheet_notice.as_ref().map(|it| it.title),
        Some(FACTORY_RESET_TITLE)
    );
    assert_eq!(shown_limit(&mut rt), "7", "the question is open");
    rt.start_command(notice_command(FACTORY_RESET_TITLE).unwrap())
        .unwrap();
    frame(&mut rt);
    assert_eq!(shown_limit(&mut rt), "100");
    let stored = prompt_preferences::load_from_path(&folder.path().join("options.yaml"));
    assert_eq!(stored.unwrap(), PromptPreferences::default());
}

#[test]
fn the_report_names_the_card_and_the_driver_or_tells_that_they_are_unknown() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_over_box();
    let text = format!("{:?}", rt.system_report_panel());
    assert!(text.contains("Driver: unavailable"), "{text}");
    rt.keep_graphics_adapter("Card X".into(), Some("maker 1.2".into()));
    rt.start_command("Tools.SystemDiagnostics").unwrap();
    let text = format!("{:?}", rt.shell.property_panel().active_spec());
    assert!(text.contains("Graphics Card: Card X (active)"), "{text}");
    assert!(text.contains("Driver: maker 1.2"), "{text}");
}
