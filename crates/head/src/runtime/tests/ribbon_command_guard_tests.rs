// SPDX-License-Identifier: GPL-2.0-only
//! Each command name in the GUI starts work, or is in the list of missing commands (#4308).

use super::*;
use crate::runtime::shell_actions::command_names::UNAVAILABLE_COMMANDS;
use std::{collections::BTreeSet, path::Path};

const FAMILIES: [&str; 19] = [
    "Application",
    "Assembly",
    "Create",
    "Drawing",
    "File",
    "Freeform",
    "GetStarted",
    "Inspect",
    "Manage",
    "Modify",
    "Part",
    "Pattern",
    "Presentation",
    "Repair",
    "Sketch",
    "Sketch3D",
    "Surface",
    "Tools",
    "Work",
];

/// Command names in the sources of the ribbon, the search, and the menus.
fn gui_command_names() -> BTreeSet<String> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../gui/src");
    let mut names = BTreeSet::new();
    let mut folders = vec![root];
    while let Some(folder) = folders.pop() {
        for entry in std::fs::read_dir(folder).unwrap() {
            let path = entry.unwrap().path();
            let text = path.to_string_lossy().into_owned();
            if path.is_dir() {
                folders.push(path);
            } else if text.ends_with(".rs") && !text.contains("test") {
                names.extend(quoted_names(&std::fs::read_to_string(path).unwrap()));
            }
        }
    }
    names
}

fn quoted_names(source: &str) -> impl Iterator<Item = String> + '_ {
    source
        .split('"')
        .skip(1)
        .step_by(2)
        .filter(|text| {
            let Some((family, name)) = text.split_once('.') else {
                return false;
            };
            let plain = |c: char| c.is_ascii_alphanumeric() || c == '.';
            FAMILIES.contains(&family)
                && name.starts_with(|c: char| c.is_ascii_uppercase())
                && name.chars().all(plain)
                && !name.ends_with("Unknown")
        })
        .map(str::to_owned)
}

/// All commands use one runtime, because a new one for each of 300 commands took a minute.
/// A new part is active for each command, thus no command changes the place of the next one.
fn is_known(rt: &mut DesktopRuntime<MemoryDocumentFiles>, command: &str) -> bool {
    call_wire(rt, METHOD_DOCUMENTS_CREATE, json!({"type": "part"}));
    match rt.start_command(command) {
        Ok(()) => true,
        Err(cause) => !cause.contains("unknown command") && !cause.contains("not available"),
    }
}

#[test]
fn each_command_name_starts_work_or_is_listed_as_missing() {
    let _guard = lock_gui_runtime();
    let names = gui_command_names();
    assert!(names.len() > 150, "found only {} names", names.len());
    let mut rt = DesktopRuntime::new(MemoryDocumentFiles::default(), "0.170.0").unwrap();
    let missing: Vec<&str> = names
        .iter()
        .map(String::as_str)
        .filter(|n| !is_known(&mut rt, n))
        .collect();
    assert_eq!(missing, UNAVAILABLE_COMMANDS, "commands without work");
}
