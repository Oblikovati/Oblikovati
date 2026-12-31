// SPDX-License-Identifier: GPL-2.0-only
//! Each command name in the GUI and in the BDD steps starts work, or is in a list of missing
//! commands (#4308, #4395).

use super::*;
use crate::runtime::shell_actions::command_names::UNAVAILABLE_COMMANDS;
use oblikovati_command_core::PanelValue;
use std::{collections::BTreeSet, path::Path};

const FAMILIES: [&str; 22] = [
    "Application",
    "Assembly",
    "Create",
    "Drawing",
    "File",
    "Freeform",
    "GetStarted",
    "Help",
    "Inspect",
    "Manage",
    "Modify",
    "Part",
    "Pattern",
    "Presentation",
    "Repair",
    "Shell",
    "Sketch",
    "Sketch3D",
    "Surface",
    "Tools",
    "View",
    "Work",
];

/// Commands of the scenario steps that this version does not have, in sorted order (#4395).
const STEP_COMMANDS_WITHOUT_WORK: &[&str] = &[
    "Manage.ExtractIFeature",
    "Manage.InsertIFeature",
    "Surface.CenterPivot",
    "Surface.LocalAxes",
    "Surface.SetPivot",
];

/// Command names in the sources of a crate, such as `"../gui/src"`.
fn command_names(sources: &str, families: &[&str]) -> BTreeSet<String> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join(sources);
    let mut names = BTreeSet::new();
    let mut folders = vec![root.clone()];
    while let Some(folder) = folders.pop() {
        for entry in std::fs::read_dir(folder).unwrap() {
            let path = entry.unwrap().path();
            let rel = path
                .strip_prefix(&root)
                .unwrap_or(&path)
                .to_string_lossy()
                .into_owned();
            if path.is_dir() {
                folders.push(path);
            } else if rel.ends_with(".rs") && !rel.contains("test") {
                let source = std::fs::read_to_string(path).unwrap();
                names.extend(quoted_names(&source, families));
            }
        }
    }
    names
}

fn quoted_names<'a>(source: &'a str, families: &'a [&str]) -> impl Iterator<Item = String> + 'a {
    source
        .split('"')
        .skip(1)
        .step_by(2)
        .filter(move |text| {
            let Some((family, name)) = text.split_once('.') else {
                return false;
            };
            let plain = |c: char| c.is_ascii_alphanumeric() || c == '.';
            families.contains(&family)
                && name.starts_with(|c: char| c.is_ascii_uppercase())
                && name.chars().all(plain)
                && !name.ends_with("Unknown")
        })
        .map(str::to_owned)
}

/// The names that start no work. All names use one window, because a new window for each name
/// is slow; Escape ends the work of the name before.
fn names_without_work(names: &BTreeSet<String>) -> Vec<&str> {
    let mut rt = DesktopRuntime::new(MemoryDocumentFiles::default(), "0.170.0").unwrap();
    call_wire(&mut rt, METHOD_DOCUMENTS_CREATE, json!({"type": "part"}));
    let mut has_work = |command: &str| {
        let started = rt.start_command(command);
        rt.escape_active_interaction();
        started.err().is_none_or(|cause| {
            !cause.contains("unknown command") && !cause.contains("not available")
        })
    };
    let names = names.iter().map(String::as_str);
    names.filter(|name| !has_work(name)).collect()
}

#[test]
fn each_command_name_starts_work_or_is_listed_as_missing() {
    let _guard = lock_gui_runtime();
    let names = command_names("../gui/src", &FAMILIES);
    assert!(names.len() > 150, "found only {} names", names.len());
    let missing = names_without_work(&names);
    assert_eq!(missing, UNAVAILABLE_COMMANDS, "commands without work");
}

#[test]
fn a_wrong_command_name_is_not_input_for_the_open_tool() {
    let _guard = lock_gui_runtime();
    let mut rt = DesktopRuntime::new(MemoryDocumentFiles::default(), "0.171.0").unwrap();
    call_wire(&mut rt, METHOD_DOCUMENTS_CREATE, json!({"type": "part"}));
    rt.start_command("Part.Derive").unwrap();
    let error = rt.start_command("Part.NoSuchCommand").unwrap_err();
    assert_eq!(error, "unknown command \"Part.NoSuchCommand\"");
    let tool = rt.workspace().repl().active_tool().expect("open tool");
    assert!(!format!("{:?}", tool.commit_values()).contains("NoSuch"));
}

#[test]
fn a_command_with_a_choice_opens_its_panel_with_the_choice() {
    let _guard = lock_gui_runtime();
    for (command, field, choice) in [
        ("Surface.DeformTwist", "mode", "Twist"),
        ("Repair.ReverseNormal", "operation", "Reverse Normals"),
    ] {
        let mut rt = DesktopRuntime::new(MemoryDocumentFiles::default(), "0.171.0").unwrap();
        call_wire(&mut rt, METHOD_DOCUMENTS_CREATE, json!({"type": "part"}));
        rt.start_command(command).unwrap();
        let tool = rt.workspace().repl().active_tool().expect("open tool");
        let shown = tool.commit_values().get(field).cloned();
        assert_eq!(shown, Some(PanelValue::Choice(choice.into())), "{command}");
    }
}

/// The command names in the steps of all areas; each area has its own crate (#4429).
fn step_command_names() -> BTreeSet<String> {
    let crates = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let folders = std::fs::read_dir(crates).unwrap();
    let folders = folders.map(|entry| entry.unwrap().file_name().into_string().unwrap());
    let areas = folders.filter(|name| name.starts_with("bdd-"));
    areas
        .flat_map(|area| command_names(&format!("../{area}/src/steps"), &FAMILIES))
        .collect()
}

/// A scenario with a wrong command name must fail here, and not in the live run (#4395).
#[test]
fn each_command_name_of_a_scenario_step_starts_work_or_is_listed_as_missing() {
    let _guard = lock_gui_runtime();
    let names = step_command_names();
    assert!(names.len() > 80, "found only {} names", names.len());
    let missing = names_without_work(&names);
    assert_eq!(missing, STEP_COMMANDS_WITHOUT_WORK, "commands without work");
}

#[test]
fn every_live_catalog_command_starts_work() {
    let _guard = lock_gui_runtime();
    let names: BTreeSet<String> = {
        let rt = DesktopRuntime::new(MemoryDocumentFiles::default(), "0.171.0").unwrap();
        rt.workspace()
            .catalog()
            .descriptors()
            .iter()
            .map(|d| d.id.clone())
            .collect()
    };
    let missing = names_without_work(&names);
    assert_eq!(
        missing,
        ["Tools.MaterialBrowser"],
        "unexpected live catalog commands without work in DesktopRuntime"
    );
}
