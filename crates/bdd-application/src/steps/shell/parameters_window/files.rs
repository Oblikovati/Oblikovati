// SPDX-License-Identifier: GPL-2.0-only
//! Parameters in files: the document, an XML file, and a different document.

use super::{choose, model::open_parameters, write_field};
use crate::steps::shell::{live_controls, shared};
use crate::world::BddWorld;
use cucumber::{given, when};
use oblikovati_api::wire::{
    ActivateDocumentArgs, CloseAllDocumentsArgs, CloseDocumentArgs, OpenDocumentArgs,
    ParameterSetArgs, SaveDocumentAsArgs,
};

/// The name of the document that gives its parameters.
const SOURCE: &str = "Source";
const EXPORT: &str = "Export Parameters to XML";
const IMPORT: &str = "Import Parameters from XML";

/// The main window also has the buttons Open and Save, thus the place of the dialog decides.
fn answer(world: &mut BddWorld, dialog: &str, button: &str) {
    let place = live_controls::eventually("button of the dialog", || {
        let area = live_controls::control(world, "dialog", dialog)?;
        let [x, y, width, height] = area.bounds.ok_or("a dialog with an area")?;
        let is_inside = |[left, top]: [i16; 2]| {
            (x..x + width).contains(&left) && (y..y + height).contains(&top)
        };
        let nodes = live_controls::nodes(world).into_iter();
        let mut places = nodes
            .filter(|node| node.role == "button" && node.name == button)
            .filter_map(|node| node.center());
        let message = || format!("expected {button:?} in {area:?}");
        places.find(|place| is_inside(*place)).ok_or_else(message)
    });
    world
        .click_at(place)
        .expect("click the button of the dialog");
    live_controls::await_absent(world, "dialog", dialog);
}

/// Save with the button, and open the file again in the same application.
#[when("the user saves the part and opens it again")]
fn save_and_open(world: &mut BddWorld) {
    live_controls::click(world, "button", "Save");
    let path = world.shell.staged_document_path.clone();
    let path = path.expect("the file of the open part");
    live_controls::eventually("saved part", || {
        let mut documents = shared::list_documents(world).into_iter();
        let changed = documents.find(|document| document.active && document.dirty);
        changed.map_or(Ok(()), |it| Err(format!("expected no change, got {it:?}")))
    });
    let client = world.client().expect("wire client");
    let closed = client
        .documents()
        .close_all(&CloseAllDocumentsArgs { force: true });
    closed.expect("documents.closeAll");
    open(world, path.to_string_lossy().into_owned());
    open_parameters(world);
}

pub(super) fn open(world: &BddWorld, path: String) {
    let client = world.client().expect("wire client");
    let args = OpenDocumentArgs {
        full_document_name: path,
        visible: true,
        ..Default::default()
    };
    client.documents().open(&args).expect("documents.open");
}

#[when(expr = "the user exports the parameters to {string}")]
fn export(world: &mut BddWorld, name: String) {
    live_controls::click(world, "button", "Export to XML...");
    write_field(world, "File name", &name);
    answer(world, EXPORT, "Save");
}

#[when(expr = "the user imports the parameters from {string}")]
fn import(world: &mut BddWorld, name: String) {
    live_controls::click(world, "button", "Import from XML...");
    write_field(world, "File name", &name);
    answer(world, IMPORT, "Open");
}

#[when(expr = "the user links {string} from the document {string}")]
fn link(world: &mut BddWorld, parameter: String, document: String) {
    live_controls::click(world, "button", "Link...");
    choose(world, "Derive parameters from", &document);
    live_controls::click(world, "check box", &parameter);
    live_controls::click(world, "button", "Link");
}

/// The file is beside the part of the scenario, and no document has it open.
#[given(expr = "the closed part file {string} has the user parameter {string} of {string}")]
fn make_closed_source(world: &mut BddWorld, file: String, parameter: String, equation: String) {
    let target = active_document(world);
    shared::create_document(world, "part", SOURCE);
    let client = world.client().expect("wire client");
    let added = client.parameters().add(&sizes(&parameter, &equation));
    added.expect("parameters.add");
    let saved = client.documents().save_as(&SaveDocumentAsArgs {
        new_full_document_name: beside_part(world, &file),
        ..Default::default()
    });
    saved.expect("documents.saveAs");
    let id = active_document(world);
    let closed = client
        .documents()
        .close(&CloseDocumentArgs { id, force: true });
    closed.expect("documents.close");
    activate(world, target);
}

fn beside_part(world: &BddWorld, file: &str) -> String {
    let part = world.shell.staged_document_path.as_ref();
    let folder = part.and_then(|part| part.parent());
    let folder = folder.expect("the folder of the part");
    folder.join(file).to_string_lossy().into_owned()
}

#[when(expr = "the user links {string} from the file {string}")]
fn link_file(world: &mut BddWorld, parameter: String, file: String) {
    live_controls::click(world, "button", "Link...");
    live_controls::click(world, "button", "Browse...");
    let path = beside_part(world, &file);
    write_field(world, "File name", &path);
    answer(world, "Open", "Open");
    live_controls::click(world, "check box", &parameter);
    live_controls::click(world, "button", "Link");
}

/// The active part stays the one of the scenario.
#[given(expr = "a second part with the user parameter {string} of {string} is open")]
fn open_source(world: &mut BddWorld, parameter: String, equation: String) {
    let target = active_document(world);
    shared::create_document(world, "part", SOURCE);
    let client = world.client().expect("wire client");
    let added = client.parameters().add(&sizes(&parameter, &equation));
    added.expect("parameters.add");
    activate(world, target);
}

#[when(expr = "the second part changes {string} to {string}")]
fn change_source(world: &mut BddWorld, parameter: String, equation: String) {
    let target = active_document(world);
    let mut documents = shared::list_documents(world).into_iter();
    let source = documents.find(|document| document.name.contains(SOURCE));
    activate(world, source.expect("the second part").id);
    let client = world.client().expect("wire client");
    let set = client.parameters().set(&sizes(&parameter, &equation));
    set.expect("parameters.set");
    activate(world, target);
}

fn active_document(world: &BddWorld) -> u64 {
    let mut documents = shared::list_documents(world).into_iter();
    let active = documents.find(|document| document.active);
    active.expect("an active document").id
}

fn activate(world: &BddWorld, id: u64) {
    let client = world.client().expect("wire client");
    let reply = client.documents().activate(&ActivateDocumentArgs { id });
    reply.expect("documents.activate");
}

fn sizes(name: &str, equation: &str) -> ParameterSetArgs {
    ParameterSetArgs {
        name: name.to_owned(),
        expression: equation.to_owned(),
        ..Default::default()
    }
}
