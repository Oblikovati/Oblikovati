// SPDX-License-Identifier: GPL-2.0-only
//! A project goes into its `.opj` file and comes back, and it brings its asset library (#4439).

use crate::host_caller::kept_path;
use oblikovati_storage::NativeDocumentFiles;
use oblikovati_workspace::{DesignProject, MemoryDocumentFiles, Workspace};
use std::path::{Path, PathBuf};

const FILE: &str = "/work/acme/gear.opj";
const BRASS: &str =
    "materials:\n  - id: shop-brass\n    displayName: Shop Brass\n    density: 8.5\n";

fn workspace() -> Workspace<MemoryDocumentFiles> {
    Workspace::new(MemoryDocumentFiles::default())
}

fn put(ws: &mut Workspace<MemoryDocumentFiles>, path: &str, text: &str) {
    ws.files_mut().insert(path, text.into()).unwrap();
}

fn text_of(ws: &mut Workspace<MemoryDocumentFiles>) -> String {
    String::from_utf8(ws.files_mut().get(FILE).unwrap()).unwrap()
}

fn gears() -> DesignProject {
    let mut project = DesignProject::new("Gears", kept_path("/work/acme"));
    project.add_library_path(kept_path("/work/acme/bearings"));
    project.add_library_path(kept_path("/opt/fasteners"));
    project.add_template_path(kept_path("/work/acme/templates"));
    project.set_design_data(kept_path("/work/acme/design"));
    project
}

fn has_brass(ws: &Workspace<MemoryDocumentFiles>) -> bool {
    let assets = &ws.preferences().project_assets;
    assets.materials().get("shop-brass").is_some()
}

#[test]
fn a_new_project_file_gives_the_same_project_again() {
    let mut ws = workspace();
    let file = ws.create_project_file(Path::new(FILE), &gears()).unwrap();
    assert_eq!(file, PathBuf::from(kept_path(FILE)));
    assert!(ws.project().file().is_none(), "a new file is not active");
    ws.load_project_file(&file).unwrap();
    let (read, made) = (ws.project(), gears());
    assert_eq!((read.name(), read.root()), (made.name(), made.root()));
    assert_eq!(read.library_paths(), made.library_paths());
    assert_eq!(read.template_paths(), made.template_paths());
    assert_eq!(read.design_data(), made.design_data());
    let text = text_of(&mut ws);
    for part in [
        "schemaVersion: 1",
        "workspace: .",
        "- bearings",
        "templates: templates",
    ] {
        assert!(text.contains(part), "{part:?} is not in {text}");
    }
}

#[test]
fn a_new_project_does_not_replace_a_file() {
    let mut ws = workspace();
    put(&mut ws, FILE, "schemaVersion: 1\nname: First\n");
    let refused = ws.create_project_file(Path::new(FILE), &gears());
    let cause = refused.unwrap_err().to_string();
    assert!(cause.contains("gear.opj"), "{cause}");
    assert!(text_of(&mut ws).contains("First"));
}

#[test]
fn a_save_keeps_the_text_of_a_folder_that_did_not_change() {
    let mut ws = workspace();
    let text = "schemaVersion: 1\nname: Acme\nworkspace: ./models\nlibraries: [../fasteners]\n";
    put(&mut ws, FILE, text);
    ws.load_project_file(Path::new(FILE)).unwrap();
    let mut changed = ws.project().clone();
    changed.add_library_path(kept_path("/work/acme/bearings"));
    ws.save_project_file(Path::new(FILE), &changed).unwrap();
    let text = text_of(&mut ws);
    for part in ["workspace: ./models", "- ../fasteners", "- bearings"] {
        assert!(text.contains(part), "{part:?} is not in {text}");
    }
    assert_eq!(ws.project(), &changed, "the active project has the change");
}

#[test]
fn a_save_of_another_project_does_not_change_the_active_one() {
    let mut ws = workspace();
    let file = ws.create_project_file(Path::new(FILE), &gears()).unwrap();
    let other = DesignProject::new("Other", kept_path("/other"));
    let active = ws.create_project_file(Path::new("/other/other.opj"), &other);
    ws.load_project_file(&active.unwrap()).unwrap();
    let mut renamed = gears();
    renamed.add_library_path("more");
    ws.save_project_file(&file, &renamed).unwrap();
    assert_eq!(ws.project().name(), "Other");
    assert!(text_of(&mut ws).contains("- more"));
}

#[test]
fn a_project_that_the_file_cannot_have_is_refused() {
    let mut ws = workspace();
    let mut two = gears();
    two.add_template_path("/more");
    let mut search = gears();
    search.add_search_path("/search");
    for (file, project, part) in [
        ("/work/gear.txt", gears(), ".opj"),
        ("/work/two.opj", two, "template folder"),
        ("/work/search.opj", search, "search folder"),
        ("/work/nul.opj", DesignProject::new("Nul", "a\0b"), "NUL"),
    ] {
        let refused = ws.create_project_file(Path::new(file), &project);
        let cause = refused.unwrap_err().to_string();
        assert!(cause.contains(part), "{file} gave {cause:?}");
        assert!(ws.files_mut().get(file).is_none());
    }
    let missing = ws.save_project_file(Path::new("/work/gone.opj"), &gears());
    assert!(missing.is_err(), "a save needs a file");
}

#[test]
fn a_project_brings_the_materials_of_its_design_data_and_takes_them_away() {
    let mut ws = workspace();
    put(&mut ws, "/work/acme/design/materials.yaml", BRASS);
    put(&mut ws, "/work/plain.opj", "schemaVersion: 1\n");
    let file = ws.create_project_file(Path::new(FILE), &gears()).unwrap();
    ws.load_project_file(&file).unwrap();
    assert!(has_brass(&ws));
    ws.load_project_file(Path::new("/work/plain.opj")).unwrap();
    assert!(!has_brass(&ws), "the material is of the other project");
}

#[test]
fn a_bad_library_leaves_the_active_project_and_its_file() {
    let mut ws = workspace();
    put(&mut ws, "/work/acme/bad/materials.yaml", "materials: 7\n");
    put(
        &mut ws,
        "/work/bad.opj",
        "schemaVersion: 1\ndesignData: acme/bad\n",
    );
    let file = ws.create_project_file(Path::new(FILE), &gears()).unwrap();
    ws.load_project_file(&file).unwrap();
    let before = text_of(&mut ws);
    let cause = ws
        .load_project_file(Path::new("/work/bad.opj"))
        .unwrap_err();
    assert!(cause.to_string().contains("materials.yaml"), "{cause}");
    let mut changed = gears();
    changed.set_design_data(kept_path("/work/acme/bad"));
    assert!(ws.save_project_file(&file, &changed).is_err());
    assert_eq!(ws.project().design_data(), gears().design_data());
    assert_eq!(text_of(&mut ws), before);
}

#[test]
fn a_project_on_the_disk_is_written_and_read() {
    let folder = tempfile::tempdir().unwrap();
    let mut ws = Workspace::new(NativeDocumentFiles);
    let file = folder.path().join("Shop.opj");
    let made = ws.create_project_file(&file, &DesignProject::new("Shop", "models"));
    ws.load_project_file(&made.unwrap()).unwrap();
    let root = std::fs::canonicalize(folder.path()).unwrap().join("models");
    assert_eq!(ws.project().root(), Some(root.as_path()));
    let again = ws.create_project_file(&file, &DesignProject::new("Again", "models"));
    assert!(again.is_err());
}
