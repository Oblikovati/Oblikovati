// SPDX-License-Identifier: GPL-2.0-only
//! Regression guard (#4395): every canonical command ID referenced by #4395 and every
//! active command executed by `crates/bdd-*/src/steps/` exists in the live `CommandCatalog`.

use crate::wire_ext_views_styles::part_workspace;
use oblikovati_api::{
    client::Caller,
    wire::{METHOD_COMMANDS_EXECUTE, METHOD_COMMANDS_LIST},
};
use serde_json::{Value, json};
use std::{
    collections::BTreeSet,
    path::{Path, PathBuf},
};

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
    "Create.Decal",
    "Part.RepairBodies",
    "Modify.CopyObject",
    "Create.Import",
    "Manage.ExportObjects",
    "Manage.ShapeGenerator",
    "Part.FitMeshFace",
    "Surface.Stitch",
    // Freeform (6)
    "Freeform.AlignForm",
    "Freeform.Convert",
    "Freeform.Cylinder",
    "Freeform.Torus",
    "Freeform.Face",
    "Freeform.Sphere",
    // View navigation (1)
    "View.ZoomAll",
    // Additional live BDD commands registered in CommandCatalog
    "Inspect.CurvatureComb",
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
    "Surface.LocalAxes",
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
    let crates = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let folders = std::fs::read_dir(crates).expect("read the crates");
    let folders = folders.map(|entry| entry.expect("a crate").path().join("src/steps"));
    let mut ids = BTreeSet::new();
    let is_area = |path: &PathBuf| path.to_string_lossy().contains("bdd-");
    let mut dirs: Vec<PathBuf> = folders.filter(is_area).collect();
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
        "Manage.IMate",
        "Manage.ExportObjects",
        "Manage.ShapeGenerator",
        "Part.Simplify",
        "Part.RepairBodies",
        "Create.Decal",
        "Create.Import",
        "Freeform.AlignForm",
        "Inspect.CurvatureComb",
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

/// The ribbon had these commands, but the search and the Command Window did not find them (#4453).
#[test]
fn shading_and_display_mode_commands_are_in_the_catalog() {
    let (ws, _, _) = part_workspace("Part");
    for (name, id) in [
        ("ZEBRA", "Inspect.Zebra"),
        ("ISOPHOTES", "Inspect.Isophotes"),
        ("GAUSSIANCURVATURE", "Inspect.GaussianCurvature"),
        ("MEANCURVATURE", "Inspect.MeanCurvature"),
        ("DRAFTANGLE", "Inspect.DraftAngle"),
        ("SHADED", "View.Shaded"),
        ("SHADEDEDGES", "View.ShadedWithEdges"),
        ("WIREFRAME", "View.Wireframe"),
        ("MONOCHROME", "View.Monochrome"),
    ] {
        let found = ws.catalog().resolve_id_or_alias(name);
        assert_eq!(found.map(|it| it.id.as_str()), Some(id), "{name}");
    }
}

/// The Freeform tab had these tools, but the search and the Command Window did not find them.
#[test]
fn freeform_edit_tools_are_in_the_catalog() {
    let (ws, _, _) = part_workspace("Part");
    for (name, id) in [
        ("FREEFORMEDIT", "Freeform.EditForm"),
        ("FREEFORMBRIDGE", "Freeform.Bridge"),
        ("FREEFORMCREASE", "Freeform.Crease"),
        ("FREEFORMTONURBS", "Freeform.ConvertToNurbs"),
    ] {
        let found = ws.catalog().resolve_id_or_alias(name);
        assert_eq!(found.map(|it| it.id.as_str()), Some(id), "{name}");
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
        .filter(|id| {
            !catalog_ids.contains(id)
                && ws.catalog().resolve_id_or_alias(id).is_none()
                && !EXPLICITLY_UNAVAILABLE_BDD_COMMANDS.contains(id)
        })
        .collect();
    assert!(
        missing.is_empty(),
        "BDD step command IDs missing from live CommandCatalog (#4395): {missing:?}"
    );
}

#[test]
fn shape_generator_is_registered_enabled_in_part_and_resolvable_by_alias() {
    let (mut ws, mut guids, _) = part_workspace("Part");
    let desc = ws
        .catalog()
        .resolve_id_or_alias("Part.ShapeGenerator")
        .expect("Part.ShapeGenerator alias must resolve");
    assert_eq!(desc.id, "Manage.ShapeGenerator");
    assert!(
        desc.is_enabled_for(&ws.catalog().catalog_state()),
        "Manage.ShapeGenerator must be enabled in a Part document"
    );

    let host = oblikovati_workspace::WorkspaceHost::new(&mut ws, &mut guids, "test");
    let raw = host
        .call(METHOD_COMMANDS_LIST, b"{}")
        .expect("commands.list");
    let listed: Value = serde_json::from_slice(&raw).expect("decode list");
    let entry = listed["commands"]
        .as_array()
        .expect("commands array")
        .iter()
        .find(|c| c["id"] == "Manage.ShapeGenerator")
        .expect("Manage.ShapeGenerator in commands.list");
    assert_eq!(entry["enabled"], json!(true));
}

#[test]
fn part_4424_commands_are_in_vocabulary_catalog_and_resolve_aliases() {
    let vocab = oblikovati_command_core::CommandVocabulary::default_vocabulary();
    let (ws, _, _) = part_workspace("Part");
    for (id, vocab_word, catalog_alias) in [
        ("Part.Simplify", "SIMPLIFY", "SMPL"),
        ("Part.RepairBodies", "REPAIRBODIES", "RPR"),
        ("Manage.IMate", "Part.CreateIMate", "IMT"),
        ("Create.Decal", "DECAL", "DEC"),
        ("Freeform.AlignForm", "ALIGNFORM", "Part.AlignForm"),
        (
            "Inspect.CurvatureComb",
            "CURVATURECOMB",
            "Surface.CurvatureComb",
        ),
    ] {
        let entry = vocab
            .resolve(vocab_word)
            .unwrap_or_else(|| panic!("{vocab_word:?} must resolve in CommandVocabulary"));
        assert_eq!(entry.action_id, id);
        let desc = ws
            .catalog()
            .resolve_id_or_alias(catalog_alias)
            .unwrap_or_else(|| {
                panic!("alias {catalog_alias:?} must resolve in live CommandCatalog")
            });
        assert_eq!(desc.id, id);
        assert!(
            desc.is_enabled_for(&ws.catalog().catalog_state()),
            "{id:?} must be enabled in a Part document"
        );
    }
}

/// The search finds a tool of the window, and a host without a window does not tell that it ran.
#[test]
fn a_tool_of_the_window_is_in_the_catalog_and_tells_that_it_needs_the_window() {
    let (mut ws, mut guids, _) = part_workspace("Part");
    for (name, id) in [
        ("Center Pivot", "Surface.CenterPivot"),
        ("Set Pivot", "Surface.SetPivot"),
        ("Construction Vector", "Surface.ConstructionVector"),
        ("Construction Plane", "Surface.ConstructionPlane"),
        ("Construction Point", "Surface.ConstructionPoint"),
    ] {
        let found = ws.catalog().resolve_id_or_alias(name);
        assert_eq!(found.map(|it| it.id.as_str()), Some(id), "{name}");
        let host = oblikovati_workspace::WorkspaceHost::new(&mut ws, &mut guids, "test");
        let request = serde_json::to_vec(&json!({ "id": id })).expect("encode execute");
        let refused = host.call(METHOD_COMMANDS_EXECUTE, &request);
        let text = refused.expect_err("no window").to_string();
        let expected = format!("{id} needs the window of the application");
        assert!(text.contains(&expected), "{text}");
    }
}

#[test]
fn unimplemented_vocabulary_commands_are_not_enabled_or_silently_executed() {
    let (mut ws, mut guids, _) = part_workspace("Part");
    let host = oblikovati_workspace::WorkspaceHost::new(&mut ws, &mut guids, "test");
    let listed: Value = serde_json::from_slice(
        &host
            .call(METHOD_COMMANDS_LIST, b"{}")
            .expect("commands.list"),
    )
    .expect("decode list");
    let commands = listed["commands"].as_array().expect("commands array");

    for id in [
        "Surface.LocalAxes",
        "View.Realistic",
        "SheetMetal.Flange",
        "Mold.CoreCavity",
    ] {
        assert!(
            !commands
                .iter()
                .any(|c| c["id"] == id && c["enabled"] == json!(true)),
            "unimplemented command {id:?} must not appear enabled in commands.list"
        );
        let req = serde_json::to_vec(&json!({ "id": id })).expect("encode execute");
        let err = host
            .call(METHOD_COMMANDS_EXECUTE, &req)
            .expect_err(&format!("unimplemented command {id:?} must not return ok"));
        assert!(
            err.to_string().contains(id),
            "expected error naming {id:?}, got {err}"
        );
    }
}
