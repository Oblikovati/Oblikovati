// SPDX-License-Identifier: GPL-2.0-only
//! An assembly opens with its components after its folder moved to a different place (#750).

use crate::{
    host_caller::call,
    mass_rollup_host::{at_x, create_block_part, create_document, place},
    seq_guids::SeqGuids,
};
use oblikovati_api::wire::*;
use oblikovati_command_core::{BillChange, BillView};
use oblikovati_foundation::DocumentId;
use oblikovati_storage::NativeDocumentFiles;
use oblikovati_workspace::{Workspace, WorkspaceHost};
use serde_json::{Value, json};
use std::{
    fs,
    path::{Path, PathBuf},
};
use tempfile::TempDir;

const VERSION: &str = "0.172.0";

struct Bench {
    ws: Workspace<NativeDocumentFiles>,
    guids: SeqGuids,
}

impl Bench {
    fn new() -> Self {
        let ws = Workspace::new(NativeDocumentFiles);
        let guids = SeqGuids::default();
        Self { ws, guids }
    }

    fn call(&mut self, method: &str, arguments: Value) -> Value {
        call(&self.host(), method, arguments)
    }

    fn host(&mut self) -> WorkspaceHost<'_, NativeDocumentFiles> {
        WorkspaceHost::new(&mut self.ws, &mut self.guids, VERSION)
    }

    fn save_as(&mut self, document: u64, path: &Path) {
        let args = json!({"document": document, "newFullDocumentName": path});
        self.call(METHOD_DOCUMENTS_SAVE_AS, args);
    }

    fn open(&mut self, path: &Path) -> u64 {
        let opened = self.call(METHOD_DOCUMENTS_OPEN, json!({"fullDocumentName": path}));
        opened["id"].as_u64().unwrap()
    }

    fn block(&mut self, path: &Path) -> u64 {
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        let block = create_block_part(&self.host(), "Block", None);
        self.save_as(block, path);
        block
    }

    fn assembly(&mut self, path: &Path, components: &[u64]) -> u64 {
        let made = create_document(&self.host(), "assembly", "Assembly");
        for (at, component) in components.iter().enumerate() {
            place(
                &self.host(),
                *component,
                &format!("C{at}:1"),
                at_x(5.0 * at as f64),
            );
        }
        self.save_as(made, path);
        made
    }

    /// The number of blocks of 8 cm³ in the active assembly.
    fn blocks(&mut self) -> f64 {
        let mass = json!({"includeAssembly": true});
        let mass = self.call(METHOD_ANALYSIS_MASS_PROPERTIES, mass);
        (mass["volumeMm3"].as_f64().unwrap() / 8000.0).round()
    }

    /// The full names of the components of an open assembly, and if each one is found.
    fn components(&mut self, document: u64) -> Vec<(PathBuf, bool)> {
        let request = json!({"document": document});
        let listed = self.call(METHOD_DOCUMENTS_LIST_FILE_REFERENCES, request);
        let rows = listed["references"].as_array().unwrap().iter();
        let row = |row: &Value| {
            let name = row["fullFileName"].as_str().unwrap();
            (name.into(), row["documentFound"] == json!(true))
        };
        rows.map(row).collect()
    }
}

/// `rig/top.oad` has `rig/sub/middle.oad`, which has `rig/sub/parts/block.opd`, and
/// `library/bolt.opd`, which is outside the folder of the assembly.
fn project() -> (TempDir, PathBuf) {
    let place = tempfile::tempdir().unwrap();
    // The paths of open documents are canonical; macOS and Windows have other spellings also.
    let root = fs::canonicalize(place.path()).unwrap();
    let mut bench = Bench::new();
    let block = bench.block(&root.join("rig/sub/parts/block.opd"));
    let bolt = bench.block(&root.join("library/bolt.opd"));
    let middle = bench.assembly(&root.join("rig/sub/middle.oad"), &[block]);
    bench.assembly(&root.join("rig/top.oad"), &[middle, bolt]);
    (place, root)
}

fn copy_folder(from: &Path, to: &Path) {
    fs::create_dir_all(to).unwrap();
    for entry in fs::read_dir(from).unwrap().map(Result::unwrap) {
        let target = to.join(entry.file_name());
        match entry.path().is_dir() {
            true => copy_folder(&entry.path(), &target),
            false => drop(fs::copy(entry.path(), target).unwrap()),
        }
    }
}

#[test]
fn a_moved_folder_opens_with_its_components() {
    let (_place, root) = project();
    fs::rename(root.join("rig"), root.join("moved")).unwrap();
    let mut bench = Bench::new();
    let top = bench.open(&root.join("moved/top.oad"));
    assert_eq!(bench.blocks(), 2.0);
    let mut found = bench.components(top);
    found.sort();
    let expected = ["library/bolt.opd", "moved/sub/middle.oad"].map(|it| (root.join(it), true));
    assert_eq!(found, expected);
}

/// The first folder still exists, but a change of the copy must not change it.
#[test]
fn a_copied_folder_uses_its_own_components() {
    let (_place, root) = project();
    copy_folder(&root.join("rig"), &root.join("copy"));
    // A copy that changed is not equal to its source, but it has the same identity.
    let copied = root.join("copy/sub/middle.oad");
    let mut bench = Bench::new();
    let middle = bench.open(&copied);
    bench.save_as(middle, &copied);
    let source = fs::read(root.join("rig/sub/middle.oad")).unwrap();
    assert_ne!(fs::read(&copied).unwrap(), source);
    let mut bench = Bench::new();
    let top = bench.open(&root.join("copy/top.oad"));
    let found = bench.components(top);
    assert!(
        found.contains(&(root.join("copy/sub/middle.oad"), true)),
        "{found:?}"
    );
}

/// A file in a different folder, such as `OldVersions`, does not have the components beside it.
#[test]
fn a_file_alone_in_a_different_folder_keeps_its_components() {
    let (_place, root) = project();
    let old = root.join("rig/OldVersions/top.0001.oad");
    fs::create_dir_all(old.parent().unwrap()).unwrap();
    fs::copy(root.join("rig/top.oad"), &old).unwrap();
    let mut bench = Bench::new();
    let top = bench.open(&old);
    assert_eq!(bench.blocks(), 2.0);
    let found = bench.components(top);
    assert!(
        found.contains(&(root.join("rig/sub/middle.oad"), true)),
        "{found:?}"
    );
}

#[test]
fn a_document_from_an_assembly_template_has_the_components() {
    let (_place, root) = project();
    let mut bench = Bench::new();
    let template = root.join("rig/sub/middle.oad");
    let made = bench
        .ws
        .create_from_template(&template, "New", VERSION, &mut bench.guids);
    let made = made.unwrap().raw();
    bench.save_as(made, &root.join("new.oad"));
    let mut again = Bench::new();
    let new = again.open(&root.join("new.oad"));
    let block = root.join("rig/sub/parts/block.opd");
    assert_eq!(again.components(new), [(block, true)]);
}

/// An open part with the same name in a different folder is not the missing component.
#[test]
fn a_missing_component_stays_missing() {
    let (_place, root) = project();
    fs::rename(root.join("rig"), root.join("moved")).unwrap();
    fs::remove_file(root.join("moved/sub/parts/block.opd")).unwrap();
    let mut bench = Bench::new();
    bench.block(&root.join("other/sub/parts/block.opd"));
    let middle = bench.open(&root.join("moved/sub/middle.oad"));
    let block = root.join("rig/sub/parts/block.opd");
    assert_eq!(bench.components(middle), [(block, false)]);
}

#[test]
fn a_save_in_a_different_folder_records_the_new_places() {
    let (_place, root) = project();
    let mut bench = Bench::new();
    let top = bench.open(&root.join("rig/top.oad"));
    bench.save_as(top, &root.join("top.oad"));
    let place = tempfile::tempdir().unwrap();
    let all = fs::canonicalize(place.path()).unwrap();
    copy_folder(&root, &all);
    let mut again = Bench::new();
    let top = again.open(&all.join("top.oad"));
    assert_eq!(again.blocks(), 2.0);
    let found = again.components(top);
    assert!(
        found
            .iter()
            .all(|(name, is_found)| name.starts_with(&all) && *is_found),
        "{found:?}"
    );
}

#[test]
fn the_item_numbers_stay_after_a_move() {
    let (_place, root) = project();
    let top = root.join("rig/top.oad");
    let mut bench = Bench::new();
    let id = DocumentId::new(bench.open(&top)).unwrap();
    let table = bench.ws.bill_table(id, BillView::Structured).unwrap();
    let mut settings = table.settings_of(BillView::Structured).clone();
    (settings.enabled, settings.all_levels) = (true, true);
    let renumber = BillChange::Renumber {
        view: BillView::Structured,
        rows: None,
        start: "7".into(),
        increment: "2".into(),
    };
    let changes = [
        BillChange::Settings(BillView::Structured, Box::new(settings)),
        renumber,
    ];
    bench.ws.change_bill(id, "Renumber", &changes).unwrap();
    let before = items(&bench, id);
    assert_eq!(before, ["7", "7.7", "9"]);
    bench.save_as(id.raw(), &top);
    fs::rename(root.join("rig"), root.join("moved")).unwrap();
    let mut again = Bench::new();
    let id = DocumentId::new(again.open(&root.join("moved/top.oad"))).unwrap();
    assert_eq!(items(&again, id), before);
}

fn items(bench: &Bench, id: DocumentId) -> Vec<String> {
    let table = bench.ws.bill_table(id, BillView::Structured).unwrap();
    let item = table.columns.iter().position(|it| it == "Item").unwrap();
    table
        .rows
        .iter()
        .map(|row| row.cells[item].clone())
        .collect()
}

/// The folder has a file with the name of the component, but it is not a copy of the component.
#[test]
fn a_different_part_with_the_same_name_does_not_replace_the_component() {
    let (_place, root) = project();
    let mut bench = Bench::new();
    // Each bench gives the same identities in the same sequence, thus the second block has its own.
    bench.block(&root.join("spare.opd"));
    bench.block(&root.join("other/parts/block.opd"));
    fs::copy(
        root.join("rig/sub/middle.oad"),
        root.join("other/middle.oad"),
    )
    .unwrap();
    let mut again = Bench::new();
    let middle = again.open(&root.join("other/middle.oad"));
    let block = root.join("rig/sub/parts/block.opd");
    assert_eq!(again.components(middle), [(block, true)]);
}

#[test]
fn a_part_that_comes_to_the_folder_after_a_save_is_found() {
    let (_place, root) = project();
    let (part, late) = (
        root.join("moved/sub/parts/block.opd"),
        root.join("late.opd"),
    );
    fs::rename(root.join("rig"), root.join("moved")).unwrap();
    fs::rename(&part, &late).unwrap();
    let middle = root.join("moved/sub/middle.oad");
    let mut bench = Bench::new();
    let id = bench.open(&middle);
    bench.save_as(id, &middle);
    fs::rename(&late, &part).unwrap();
    let mut again = Bench::new();
    let id = again.open(&middle);
    assert_eq!(again.components(id), [(part, true)]);
}

/// A copy in a different folder has other paths, but the model is the same.
#[test]
fn the_place_of_the_components_is_no_change_of_the_model() {
    let (_place, root) = project();
    let mut bench = Bench::new();
    let revision = |bench: &mut Bench, path: &Path| {
        let file = bench.call(METHOD_FILES_GET, json!({"fullFileName": path}));
        file["databaseRevisionId"].clone()
    };
    let (middle, other) = (root.join("rig/sub/middle.oad"), root.join("other.oad"));
    let id = bench.open(&middle);
    let before = revision(&mut bench, &middle);
    assert!(before.is_string(), "{before}");
    bench.save_as(id, &other);
    assert_eq!(revision(&mut bench, &other), before);
}
