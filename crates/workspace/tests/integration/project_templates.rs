// SPDX-License-Identifier: GPL-2.0-only
//! The project file, its template folder, and new documents from a template (#4439).

use crate::{
    host_caller::{call, kept_path},
    saved_document_links::rounded_cube,
    seq_guids::SeqGuids,
};
use oblikovati_api::wire::METHOD_BODY_LIST;
use oblikovati_foundation::DocumentKind;
use oblikovati_storage::NativeDocumentFiles;
use oblikovati_workspace::{
    MemoryDocumentFiles, TemplateFolder, TemplateMaterial, Workspace, WorkspaceHost,
};
use serde_json::{Value, json};
use std::path::{Path, PathBuf};

const VERSION: &str = "0.171.0";

fn load(text: &str) -> Result<Workspace<MemoryDocumentFiles>, String> {
    let file = Path::new("/work/acme/gear.opj");
    let mut ws = Workspace::new(MemoryDocumentFiles::default());
    ws.files_mut().insert(file, text.into()).unwrap();
    ws.load_project_file(file)
        .map_err(|cause| cause.to_string())?;
    Ok(ws)
}

#[test]
fn a_project_file_gives_each_folder_relative_to_the_file() {
    let text = "schemaVersion: 1\nname: Acme\nworkspace: ./models\nlibraries: [../fasteners, /opt/bearings]\ntemplates: templates\ndesignData: design\n";
    let ws = load(text).unwrap();
    let project = ws.project();
    assert_eq!(project.name(), "Acme");
    assert_eq!(
        project.file(),
        Some(Path::new(&kept_path("/work/acme/gear.opj")))
    );
    assert_eq!(
        project.root(),
        Some(Path::new(&kept_path("/work/acme/models")))
    );
    let libraries = ["/work/fasteners", "/opt/bearings"].map(|path| PathBuf::from(kept_path(path)));
    assert_eq!(project.library_paths(), libraries);
    let templates = [PathBuf::from(kept_path("/work/acme/templates"))];
    assert_eq!(project.template_paths(), templates);
    assert_eq!(
        project.design_data(),
        Some(Path::new(&kept_path("/work/acme/design")))
    );
}

#[test]
fn a_project_file_that_is_not_understood_completely_is_refused() {
    for (text, part) in [
        ("name: Acme", "schemaVersion 0: expected 1"),
        ("schemaVersion: 2", "schemaVersion 2: expected 1"),
        ("schemaVersion: 1\nfuture: true", "future"),
        ("schemaVersion: 1\nlibraries: ['']", "library folder"),
        ("schemaVersion: 1\ntemplates: \"a\\0b\"", "NUL"),
    ] {
        let cause = load(text).err().unwrap_or_default();
        assert!(cause.contains(part), "{text:?} gave {cause:?}");
        assert!(cause.contains("gear.opj"), "{cause:?}");
    }
}

/// A project on the disk, because the catalog reads the folder.
struct Bench {
    ws: Workspace<NativeDocumentFiles>,
    guids: SeqGuids,
    folder: tempfile::TempDir,
}

impl Bench {
    fn new() -> Self {
        let folder = tempfile::tempdir().unwrap();
        let project = folder.path().join("shop.opj");
        std::fs::write(&project, "schemaVersion: 1\ntemplates: templates\n").unwrap();
        std::fs::create_dir_all(folder.path().join("templates/Metric")).unwrap();
        let mut ws = Workspace::new(NativeDocumentFiles);
        ws.load_project_file(&project).unwrap();
        Self {
            ws,
            guids: SeqGuids::default(),
            folder,
        }
    }

    fn call(&mut self, method: &str, request: &Value) -> Value {
        let host = WorkspaceHost::new(&mut self.ws, &mut self.guids, VERSION);
        let bytes = serde_json::to_vec(request).unwrap();
        let reply = oblikovati_api::client::Caller::call(&host, method, &bytes);
        let reply = reply.unwrap_or_else(|cause| panic!("{method}: {cause}"));
        serde_json::from_slice(&reply).unwrap_or_default()
    }

    /// Save the active document as a template and close it.
    fn keep_as(&mut self, file: &str) {
        let id = self.ws.active_document_id().unwrap();
        let path = self.folder.path().join("templates").join(file);
        let saved = self
            .ws
            .save_document_as(id, &path, VERSION, &mut self.guids);
        saved.unwrap();
        self.ws.close_document(id, true).unwrap();
    }
}

#[test]
fn the_catalog_shows_the_facts_of_each_template_and_names_a_bad_file() {
    let mut bench = Bench::new();
    let sheet_metal = oblikovati_api::types::SUB_TYPE_SHEET_METAL_PART.0;
    bench.call(
        "documents.create",
        &json!({"type": "part", "name": "Bracket", "subType": sheet_metal}),
    );
    bench.call("documents.setUnits", &json!({"lengthUnit": "in"}));
    bench.keep_as("Metric/Bracket.opd");
    bench.call(
        "documents.create",
        &json!({"type": "drawing", "name": "Sheet"}),
    );
    bench.keep_as("Sheet.odd");
    let bad = bench.folder.path().join("templates/Broken.opd");
    std::fs::write(&bad, "not a document").unwrap();
    let (templates, issues) = bench.ws.project_templates();
    let [drawing, part] = &templates[..] else {
        panic!("expected two templates, got {templates:?}");
    };
    assert_eq!(
        (drawing.title.as_str(), drawing.folder),
        ("Sheet", TemplateFolder::Root)
    );
    assert!(drawing.drawing.is_some() && drawing.material.is_none());
    assert_eq!(
        (part.title.as_str(), part.folder),
        ("Bracket", TemplateFolder::Metric)
    );
    assert_eq!((part.sheet_metal, part.length_unit), (true, "in"));
    assert_eq!(part.material, Some(TemplateMaterial::Unassigned));
    assert_eq!(part.size, std::fs::metadata(&part.path).unwrap().len());
    assert!(
        issues.len() == 1 && issues[0].contains("Broken.opd"),
        "{issues:?}"
    );
}

#[test]
fn a_new_document_has_the_contents_but_not_the_identity_of_its_template() {
    let mut bench = Bench::new();
    let sheet_metal = oblikovati_api::types::SUB_TYPE_SHEET_METAL_PART.0;
    let request = json!({"type": "part", "name": "Bracket", "subType": sheet_metal});
    bench.call("documents.create", &request);
    let width = json!({"name": "width", "expression": "12 mm"});
    bench.call("parameters.add", &width);
    bench.keep_as("Bracket.opd");
    let template = bench.folder.path().join("templates/Bracket.opd");
    let mut make = |name| {
        let made = bench
            .ws
            .create_from_template(&template, name, VERSION, &mut bench.guids);
        made.unwrap()
    };
    let made = [make("Part1"), make("Part2")];
    let documents = bench.ws.documents();
    let [first, second] = made.map(|id| &documents[&id]);
    assert_eq!(
        (first.display_name(), first.kind()),
        ("Part1", DocumentKind::Part)
    );
    assert!(first.path().is_none() && !first.can_undo());
    assert_ne!(first.guid(), second.guid());
    let listed = bench.call("documents.list", &json!({}));
    assert_eq!(listed["documents"][0]["subType"], sheet_metal.as_ref());
    let parameters = bench.call("parameters.list", &json!({}));
    assert!(parameters.to_string().contains("width"), "{parameters}");
}

#[test]
fn a_feature_of_a_template_finds_its_edge_in_the_new_document() {
    let mut ws = Workspace::new(MemoryDocumentFiles::default());
    let mut guids = SeqGuids::default();
    let host = WorkspaceHost::new(&mut ws, &mut guids, VERSION);
    rounded_cube(&host);
    let shape = call(&host, METHOD_BODY_LIST, json!({}));
    let source = ws.active_document_id().unwrap();
    let template = Path::new("/work/Rounded.opd");
    ws.save_document_as(source, template, VERSION, &mut guids)
        .unwrap();
    ws.close_document(source, true).unwrap();

    let made = ws.create_from_template(template, "Part1", VERSION, &mut guids);
    let kept = Path::new("/work/Part1.opd");
    ws.save_document_as(made.unwrap(), kept, VERSION, &mut guids)
        .unwrap();
    // A second generation: the new document is a template too.
    let next = ws.create_from_template(kept, "Part2", VERSION, &mut guids);
    next.unwrap();
    let ids: Vec<_> = ws.documents().keys().copied().collect();
    assert_eq!(ids.len(), 2);
    for id in ids {
        ws.set_active_document(id).unwrap();
        let host = WorkspaceHost::new(&mut ws, &mut guids, VERSION);
        assert_eq!(call(&host, METHOD_BODY_LIST, json!({})), shape);
    }
}
