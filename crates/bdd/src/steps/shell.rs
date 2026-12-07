// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Application & Shell Cucumber steps driving the spawned `oblikovati` binary via
//! typed `oblikovati_api::client::Client` calls, bounded `pump_until`, and provenance checks.

use crate::{input::InputChannelProvenance, world::BddWorld};
use cucumber::{given, then, when};
use oblikovati_api::wire::{
    CaptureViewportArgs, CreateDocumentArgs, SearchCommandsArgs, SubmitCommandLineArgs,
};
use std::fs;

#[given("Oblikovati is launched")]
fn launch_oblikovati(world: &mut BddWorld) {
    world
        .ensure_launched()
        .expect("launch black-box oblikovati executable");
}

#[when(expr = "I create a new {word} document named {string}")]
#[given(expr = "a new {word} document named {string}")]
fn create_document(world: &mut BddWorld, doc_type: String, name: String) {
    world.ensure_launched().expect("launch oblikovati");
    world
        .record_input(
            format!("documents.create({doc_type},{name})"),
            InputChannelProvenance::PublicWireApi,
        )
        .expect("record provenance");
    let is_part = doc_type.eq_ignore_ascii_case("part");
    let created = world
        .client()
        .expect("wire client")
        .documents()
        .create(&CreateDocumentArgs {
            type_: doc_type,
            name: name.clone(),
            sub_type: String::new(),
        })
        .expect("documents.create should succeed");
    world.shell.active_document_name = Some(created.name);
    world.shell.last_document_id = Some(created.id);
    if is_part {
        world.shell.last_part_document_id = Some(created.id);
    }
}

#[when(expr = "I search commands for {string}")]
fn search_commands(world: &mut BddWorld, query: String) {
    world
        .record_input(
            format!("ui.search({query})"),
            InputChannelProvenance::PublicWireApi,
        )
        .expect("record provenance");
    let res = world
        .client()
        .expect("wire client")
        .ui()
        .search(&SearchCommandsArgs { query })
        .expect("ui.search should succeed");
    world.shell.last_search_ids = res
        .commands
        .unwrap_or_default()
        .into_iter()
        .map(|cmd| cmd.id)
        .collect();
}

#[when(expr = "I submit the command line {string}")]
fn submit_command_line(world: &mut BddWorld, line: String) {
    world
        .record_input(
            format!("commandLine.submit({line})"),
            InputChannelProvenance::PublicWireApi,
        )
        .expect("record provenance");
    let res = world
        .client()
        .expect("wire client")
        .commands()
        .submit_line(&SubmitCommandLineArgs { line })
        .expect("commandLine.submit should succeed");
    world.shell.last_command_prompt = Some(res.prompt);
}

#[when(expr = "I pump the desktop until the window title contains {string}")]
fn pump_until_title(world: &mut BddWorld, expected: String) {
    let app = world.app().expect("running app");
    app.pump_until(format!("window title contains {expected:?}"), 10, |proc| {
        Ok(proc.status()?.window_title.contains(&expected))
    })
    .expect("pump_until window title should succeed");
}

#[when(expr = "I capture the viewport screenshot to {string}")]
fn capture_viewport(world: &mut BddWorld, filename: String) {
    let dir = world.scratch_dir().expect("scratch dir").to_path_buf();
    let path = dir.join(filename);
    world
        .record_input(
            format!("viewport.capture({})", path.display()),
            InputChannelProvenance::PublicWireApi,
        )
        .expect("record provenance");
    let res = world
        .client()
        .expect("wire client")
        .view()
        .capture(&CaptureViewportArgs {
            path: path.to_string_lossy().into_owned(),
        })
        .expect("viewport.capture should succeed");
    world.shell.last_capture_path = Some(path);
    world.shell.last_capture_dimensions = Some((res.width as u32, res.height as u32));
}

#[then(expr = "the open document list contains {string}")]
fn assert_document_listed(world: &mut BddWorld, expected: String) {
    let list = world
        .client()
        .expect("wire client")
        .documents()
        .list()
        .expect("documents.list should succeed");
    let docs = list.documents.unwrap_or_default();
    assert!(
        docs.iter().any(|d| d.name == expected),
        "expected document {expected:?} in {:?}",
        docs.iter().map(|d| &d.name).collect::<Vec<_>>()
    );
}

#[then(expr = "the command search results include {string}")]
fn assert_command_search_hit(world: &mut BddWorld, expected_id: String) {
    assert!(
        world
            .shell
            .last_search_ids
            .iter()
            .any(|id| id == &expected_id),
        "expected command {expected_id:?} in search hits {:?}",
        world.shell.last_search_ids
    );
}

#[then("the captured screenshot is a valid non-empty PNG")]
fn assert_valid_png(world: &mut BddWorld) {
    let path = world
        .shell
        .last_capture_path
        .as_ref()
        .expect("screenshot path recorded");
    let file = fs::File::open(path).expect("captured PNG file should exist");
    let decoder = png::Decoder::new(file);
    let reader = decoder.read_info().expect("valid PNG header");
    let info = reader.info();
    assert!(
        info.width > 0 && info.height > 0,
        "expected non-empty PNG dimensions, got {}x{}",
        info.width,
        info.height
    );
}

#[then("no synthetic input provenance was recorded")]
fn assert_provenance_clean(world: &mut BddWorld) {
    assert!(
        world
            .provenance()
            .entries()
            .iter()
            .all(|e| !e.provenance.is_synthetic()),
        "synthetic input recorded: {:?}",
        world.provenance().entries()
    );
    world
        .provenance()
        .verify_acceptance()
        .expect("acceptance provenance must pass");
}
