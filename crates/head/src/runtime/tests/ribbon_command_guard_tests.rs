// SPDX-License-Identifier: GPL-2.0-only
//! Each command name in the GUI and in the BDD steps starts work, or is in a list of missing
//! commands (#4308, #4395).

use super::*;
use crate::runtime::shell_actions::command_names::UNAVAILABLE_COMMANDS;
use std::{collections::BTreeSet, path::Path};

/// Commands that BDD steps start and that have no work. A new name here is a fault of the step;
/// remove a name when its command arrives.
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
    "Sketch.Doctor",
    "Sketch.EditCoordinateSystem",
    "Sketch.Format",
    "Sketch.PreciseInput",
    "Sketch.RegionProperties",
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

/// Command names in the sources of a crate, without its test files.
fn command_names_in(sources: &str) -> BTreeSet<String> {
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

/// True when the command starts, or refuses for a cause that the user can remove.
fn is_known(rt: &mut DesktopRuntime<MemoryDocumentFiles>, command: &str) -> bool {
    // A command before this one can close its document or leave a tool open.
    rt.start_command("Tool.Cancel").unwrap();
    call_wire(rt, METHOD_DOCUMENTS_CREATE, json!({"type": "part"}));
    match rt.start_command(command) {
        Ok(()) => true,
        Err(cause) => !cause.contains("unknown command") && !cause.contains("not available"),
    }
}

/// The names that do not start work, in sorted order.
fn without_work(names: &BTreeSet<String>) -> Vec<&str> {
    let mut rt = DesktopRuntime::new(MemoryDocumentFiles::default(), "0.170.0").unwrap();
    let names = names.iter().map(String::as_str);
    names.filter(|name| !is_known(&mut rt, name)).collect()
}

#[test]
fn each_command_name_starts_work_or_is_listed_as_missing() {
    let _guard = lock_gui_runtime();
    let names = command_names_in("../gui/src");
    assert!(names.len() > 150, "found only {} names", names.len());
    assert_eq!(
        without_work(&names),
        UNAVAILABLE_COMMANDS,
        "commands without work"
    );
}

#[test]
fn each_command_of_a_bdd_step_starts_work_or_is_listed_as_missing() {
    let _guard = lock_gui_runtime();
    let names = command_names_in("../bdd/src/steps");
    assert!(names.len() > 100, "found only {} names", names.len());
    assert_eq!(
        without_work(&names),
        STEP_COMMANDS_WITHOUT_WORK,
        "commands of BDD steps without work"
    );
}
