// SPDX-License-Identifier: GPL-2.0-only
//! Each command name in the GUI and in the BDD steps starts work, or is in a list of missing
//! commands (#4308, #4395).

use super::*;
use crate::runtime::shell_actions::command_names::UNAVAILABLE_COMMANDS;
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
/// `View.Navigate` is not a product command: those steps use it in place of a click on the sketch.
const STEP_COMMANDS_WITHOUT_WORK: &[&str] = &[
    "Inspect.Measure",
    "Part.CopyObject",
    "Part.CreateIMate",
    "Part.CreateIPart",
    "Part.Derive",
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
    "Part.RepairBodies",
    "Part.ShapeGenerator",
    "Part.Simplify",
    "Part.Stitch",
    "Surface.CenterPivot",
    "Surface.ConstructionPlane",
    "Surface.CurveFillet",
    "Surface.EditCvs",
    "Surface.FitNurbsFromMesh",
    "Surface.KeypointCurve",
    "Surface.LatticeFfd",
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
    "Surface.TwistDeform",
    "Surface.Untrim",
    "View.Navigate",
];

/// Command names in the sources of a crate, such as `"../gui/src"`.
fn command_names(sources: &str, families: &[&str]) -> BTreeSet<String> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join(sources);
    let mut names = BTreeSet::new();
    let mut folders = vec![root];
    while let Some(folder) = folders.pop() {
        for entry in std::fs::read_dir(folder).unwrap() {
            let path = entry.unwrap().path();
            let text = path.to_string_lossy().into_owned();
            if path.is_dir() {
                folders.push(path);
            } else if text.ends_with(".rs") && !text.contains("test") {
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

/// A scenario with a wrong command name must fail here, and not in the live run (#4395).
#[test]
fn each_command_name_of_a_scenario_step_starts_work_or_is_listed_as_missing() {
    let _guard = lock_gui_runtime();
    let names = command_names("../bdd/src/steps", &FAMILIES);
    assert!(names.len() > 80, "found only {} names", names.len());
    let missing = names_without_work(&names);
    assert_eq!(missing, STEP_COMMANDS_WITHOUT_WORK, "commands without work");
}
