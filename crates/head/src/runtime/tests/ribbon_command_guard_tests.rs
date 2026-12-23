// SPDX-License-Identifier: GPL-2.0-only
//! Each command name in the GUI starts work, or is in the list of missing commands (#4308).

use super::*;
use crate::runtime::shell_actions::command_names::UNAVAILABLE_COMMANDS;
use oblikovati_command_core::PanelValue;
use std::{collections::BTreeSet, path::Path};

const FAMILIES: [&str; 20] = [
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
    "View",
    "Work",
];

/// Command names in the source files of a folder beside this crate, without its tests.
fn command_names_in(folder: &str) -> BTreeSet<String> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join(folder);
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
    let mut names = command_names_in("../gui/src");
    // The shell itself has the work of the View menu.
    names.retain(|name| !name.starts_with("View."));
    assert!(names.len() > 150, "found only {} names", names.len());
    assert_eq!(
        unknown(&names),
        UNAVAILABLE_COMMANDS,
        "commands without work"
    );
}

fn unknown(names: &BTreeSet<String>) -> Vec<&str> {
    let mut rt = DesktopRuntime::new(MemoryDocumentFiles::default(), "0.170.0").unwrap();
    let names = names.iter().map(String::as_str);
    names.filter(|name| !is_known(&mut rt, name)).collect()
}

/// The scenarios of these part commands wait for the command (#4395).
const SCENARIOS_WITHOUT_COMMAND: [&str; 34] = [
    "Inspect.Measure",
    "Part.CreateIPart",
    "Part.Decal",
    "Part.ExportObjects",
    "Part.ExtractIFeature",
    "Part.FitMeshFace",
    "Part.FreeformConvert",
    "Part.FreeformCylinder",
    "Part.FreeformFace",
    "Part.FreeformSphere",
    "Part.FreeformTorus",
    "Part.Import",
    "Part.InsertIFeature",
    "Part.ShapeGenerator",
    "Surface.CenterPivot",
    "Surface.CurveFillet",
    "Surface.KeypointCurve",
    "Surface.LocalAxes",
    "Surface.MeshHoleFill",
    "Surface.NurbsToMesh",
    "Surface.OffsetCurve",
    "Surface.PlanarizeCurve",
    "Surface.Primitive.Sphere",
    "Surface.Primitive.Torus",
    "Surface.ProjectCos",
    "Surface.Rail",
    "Surface.RebuildCurve",
    "Surface.ReverseCurve",
    "Surface.Revolve",
    "Surface.Skin",
    "Surface.Square",
    "Surface.Symmetry",
    "Surface.Untrim",
    "View.Navigate",
];

/// A step with a wrong command name fails only in a live run, thus this test finds it early.
#[test]
fn each_part_command_of_the_scenarios_exists_or_is_listed_as_missing() {
    let _guard = lock_gui_runtime();
    let mut names = command_names_in("../bdd/src/steps");
    names.retain(|name| {
        let family = name.split('.').next().unwrap_or_default();
        [
            "Part", "Create", "Modify", "Pattern", "Surface", "Freeform", "Inspect", "View",
        ]
        .contains(&family)
    });
    assert!(names.len() > 60, "found only {} names", names.len());
    assert_eq!(unknown(&names), SCENARIOS_WITHOUT_COMMAND);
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
