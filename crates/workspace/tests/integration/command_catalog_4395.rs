// SPDX-License-Identifier: GPL-2.0-only
//! Regression guard (#4395): every canonical command ID referenced by #4395 and every
//! active command executed by `crates/bdd/src/steps/` exists in the live `CommandCatalog`.

use crate::wire_ext_views_styles::part_workspace;
use oblikovati_api::{
    client::Caller,
    wire::{METHOD_COMMANDS_EXECUTE, METHOD_COMMANDS_LIST},
};
use serde_json::{Value, json};
use std::{collections::BTreeSet, path::Path};

/// Canonical `CommandCatalog` IDs covering all implemented commands audited in #4395.
const ISSUE_4395_CANONICAL_IDS: &[&str] = &[
    // Sketch (6)
    "Sketch.PreciseInput",
    "Sketch.Format",
    "Sketch.Doctor",
    "Sketch.EditCoordinateSystem",
    "Sketch.RegionProperties",
    "Sketch.Create2D",
    // Part — Simplify, iPart, iMate, Derive, Repair, Copy, Import, Export, FitMeshFace, Stitch (10)
    "Part.Simplify",
    "Manage.CreateIPart",
    "Manage.IMate",
    "Create.Derive",
    "Part.RepairBodies",
    "Modify.CopyObject",
    "Create.Import",
    "Manage.ExportObjects",
    "Part.FitMeshFace",
    "Surface.Stitch",
    // Freeform (5)
    "Freeform.Convert",
    "Freeform.Cylinder",
    "Freeform.Torus",
    "Freeform.Face",
    "Freeform.Sphere",
    // View navigation (1)
    "View.ZoomAll",
    // Additional live BDD commands registered in CommandCatalog
    "Inspect.Measure",
    "Shell.MaterialAppearanceBrowser",
    "Shell.WindowLayoutDocking",
    "Sketch.StraightSlot",
    "Sketch.ThreePointArc",
    "Surface.DeformLattice",
    "Surface.DeformTwist",
];

/// Commands explicitly refused in this version (`command_names::UNAVAILABLE_COMMANDS`).
const EXPLICITLY_UNAVAILABLE_BDD_COMMANDS: &[&str] = &[
    "Manage.ExtractIFeature",
    "Manage.InsertIFeature",
    "Part.ShapeGenerator",
];

const COMMAND_FAMILIES: &[&str] = &[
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
    "WorkAxis",
    "WorkPlane",
    "WorkPoint",
];

fn collect_bdd_command_ids() -> BTreeSet<String> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../bdd/src/steps");
    let mut ids = BTreeSet::new();
    let mut dirs = vec![root];
    while let Some(dir) = dirs.pop() {
        for entry in std::fs::read_dir(dir).expect("read bdd steps dir") {
            let path = entry.expect("dir entry").path();
            if path.is_dir() {
                dirs.push(path);
            } else if path.extension().is_some_and(|e| e == "rs") {
                let src = std::fs::read_to_string(&path).expect("read step file");
                ids.extend(quoted_command_ids(&src));
            }
        }
    }
    ids
}

fn quoted_command_ids(source: &str) -> impl Iterator<Item = String> + '_ {
    source
        .split('"')
        .skip(1)
        .step_by(2)
        .filter(|text| is_command_id(text))
        .map(str::to_owned)
}

fn is_command_id(text: &str) -> bool {
    let Some((family, name)) = text.split_once('.') else {
        return false;
    };
    let plain = |c: char| c.is_ascii_alphanumeric() || c == '.';
    COMMAND_FAMILIES.contains(&family)
        && name.starts_with(|c: char| c.is_ascii_uppercase())
        && name.chars().all(plain)
        && !name.ends_with("Unknown")
}

#[test]
fn all_issue_4395_canonical_commands_exist_in_live_catalog() {
    let (mut ws, mut guids, _) = part_workspace("Part");
    let host = oblikovati_workspace::WorkspaceHost::new(&mut ws, &mut guids, "test");
    let raw = host
        .call(METHOD_COMMANDS_LIST, b"{}")
        .expect("commands.list");
    let listed: Value = serde_json::from_slice(&raw).expect("decode list");
    let catalog_ids: BTreeSet<&str> = listed["commands"]
        .as_array()
        .expect("commands array")
        .iter()
        .filter_map(|c| c["id"].as_str())
        .collect();

    let missing: Vec<&str> = ISSUE_4395_CANONICAL_IDS
        .iter()
        .copied()
        .filter(|id| !catalog_ids.contains(id))
        .collect();
    assert!(
        missing.is_empty(),
        "canonical #4395 commands missing from live CommandCatalog: {missing:?}"
    );
}

#[test]
fn newly_registered_part_and_shell_commands_execute_via_workspace_host() {
    let (mut ws, mut guids, _) = part_workspace("Part");
    let host = oblikovati_workspace::WorkspaceHost::new(&mut ws, &mut guids, "test");
    for id in [
        "Manage.CreateIPart",
        "Manage.ExportObjects",
        "Create.Import",
        "Inspect.Measure",
        "Shell.MaterialAppearanceBrowser",
        "Shell.WindowLayoutDocking",
        "Surface.DeformLattice",
        "Surface.DeformTwist",
    ] {
        let req = serde_json::to_vec(&json!({ "id": id })).expect("encode execute");
        let reply = host
            .call(METHOD_COMMANDS_EXECUTE, &req)
            .unwrap_or_else(|e| panic!("commands.execute({id:?}) failed: {e}"));
        let parsed: Value = serde_json::from_slice(&reply).expect("decode reply");
        assert_eq!(parsed["ok"], json!(true), "commands.execute({id:?})");
    }
}

#[test]
fn every_bdd_step_command_id_is_in_live_catalog_or_explicitly_unavailable() {
    let (ws, _, _) = part_workspace("Part");
    let catalog_ids: BTreeSet<&str> = ws
        .catalog()
        .descriptors()
        .iter()
        .map(|d| d.id.as_str())
        .collect();
    let bdd_ids = collect_bdd_command_ids();
    assert!(bdd_ids.len() > 80, "expected >80 BDD command IDs");

    let missing: Vec<&str> = bdd_ids
        .iter()
        .map(String::as_str)
        .filter(|id| !catalog_ids.contains(id) && !EXPLICITLY_UNAVAILABLE_BDD_COMMANDS.contains(id))
        .collect();
    assert!(
        missing.is_empty(),
        "BDD step command IDs missing from live CommandCatalog (#4395): {missing:?}"
    );
}
