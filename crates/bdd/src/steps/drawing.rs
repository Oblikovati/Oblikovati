// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Drawing Cucumber steps exercising sheets, base views, and annotations over the wire.

use crate::{input::InputChannelProvenance, world::BddWorld};
use cucumber::{then, when};
use oblikovati_api::{
    json::EmptyObject,
    wire::{
        AddBaseViewArgs, AddDrawingNoteArgs, AddSheetArgs, SaveDocumentAsArgs,
        SetModelReferenceArgs,
    },
};

#[when(expr = "I save the active document as {string}")]
fn save_active_document_as(world: &mut BddWorld, filename: String) {
    let doc_id = world
        .shell
        .last_document_id
        .expect("active document id recorded");
    let path = world.scratch_dir().expect("scratch dir").join(filename);
    world
        .record_input(
            format!("documents.saveAs({})", path.display()),
            InputChannelProvenance::PublicWireApi,
        )
        .expect("record provenance");
    world
        .client()
        .expect("wire client")
        .documents()
        .save_as(&SaveDocumentAsArgs {
            document: doc_id,
            new_full_document_name: path.to_string_lossy().into_owned(),
        })
        .expect("documents.saveAs should succeed");
    world.assembly.saved_part_path = Some(path);
}

#[when("I link the drawing model reference to the saved document")]
fn link_drawing_model_reference(world: &mut BddWorld) {
    let path = world
        .assembly
        .saved_part_path
        .as_ref()
        .expect("saved part path recorded")
        .to_string_lossy()
        .into_owned();
    world
        .record_input(
            format!("drawing.setModelReference({path})"),
            InputChannelProvenance::PublicWireApi,
        )
        .expect("record provenance");
    world
        .client()
        .expect("wire client")
        .drawing()
        .set_model_reference(&SetModelReferenceArgs {
            full_document_name: path,
        })
        .expect("drawing.setModelReference should succeed");
}

#[when(expr = "I add a drawing sheet named {string} of size {word}")]
fn add_drawing_sheet(world: &mut BddWorld, name: String, size: String) {
    world
        .record_input(
            format!("drawing.addSheet({name},{size})"),
            InputChannelProvenance::PublicWireApi,
        )
        .expect("record provenance");
    let sheet = world
        .client()
        .expect("wire client")
        .drawing()
        .add_sheet(&AddSheetArgs {
            name,
            size,
            ..Default::default()
        })
        .expect("drawing.addSheet should succeed");
    world.drawing.active_sheet_name = Some(sheet.sheet.name);
}

#[when(expr = "I add a {word} base drawing view named {string}")]
fn add_base_view(world: &mut BddWorld, orientation: String, name: String) {
    world
        .record_input(
            format!("drawing.views.addBase({name},{orientation})"),
            InputChannelProvenance::PublicWireApi,
        )
        .expect("record provenance");
    world
        .client()
        .expect("wire client")
        .drawing_views()
        .add_base(&AddBaseViewArgs {
            name,
            orientation,
            scale: 1.0,
            center_xmm: 120.0,
            center_ymm: 100.0,
            ..Default::default()
        })
        .expect("drawing.views.addBase should succeed");
}

#[when(expr = "I add a drawing note saying {string}")]
fn add_drawing_note(world: &mut BddWorld, text: String) {
    world
        .record_input(
            format!("drawing.annotations.addNote({text})"),
            InputChannelProvenance::PublicWireApi,
        )
        .expect("record provenance");
    world
        .client()
        .expect("wire client")
        .drawing_annotations()
        .add_note(&AddDrawingNoteArgs {
            text,
            xmm: 40.0,
            ymm: 40.0,
            ..Default::default()
        })
        .expect("drawing.annotations.addNote should succeed");
}

#[then(expr = "the drawing has at least {int} sheets")]
fn assert_drawing_sheets(world: &mut BddWorld, minimum: usize) {
    let list = world
        .client()
        .expect("wire client")
        .drawing()
        .list_sheets(&EmptyObject::default())
        .expect("drawing.listSheets should succeed");
    let count = list.sheets.unwrap_or_default().len();
    world.drawing.sheet_count = count;
    assert!(
        count >= minimum,
        "expected at least {minimum} sheets, got {count}"
    );
}

#[then(expr = "the drawing has at least {int} views")]
fn assert_drawing_views(world: &mut BddWorld, minimum: usize) {
    let list = world
        .client()
        .expect("wire client")
        .drawing_views()
        .list(&EmptyObject::default())
        .expect("drawing.views.list should succeed");
    let count = list.views.unwrap_or_default().len();
    world.drawing.view_count = count;
    assert!(
        count >= minimum,
        "expected at least {minimum} views, got {count}"
    );
}

#[then(expr = "the drawing has at least {int} annotations")]
fn assert_drawing_annotations(world: &mut BddWorld, minimum: usize) {
    let list = world
        .client()
        .expect("wire client")
        .drawing_annotations()
        .list(&EmptyObject::default())
        .expect("drawing.annotations.list should succeed");
    let count = list.annotations.unwrap_or_default().len();
    world.drawing.annotation_count = count;
    assert!(
        count >= minimum,
        "expected at least {minimum} annotations, got {count}"
    );
}
