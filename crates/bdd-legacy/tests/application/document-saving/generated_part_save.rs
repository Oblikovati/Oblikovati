// SPDX-License-Identifier: GPL-2.0-only
//! Save a Simplify-generated part at its assigned output location via Control+S.
use super::super::super::{ApplicationWorld, diagnostics, scenario_root};
use cucumber::{given, then};
use oblikovati_api::{
    client::Client,
    types::{DOCUMENT_PART, Matrix},
};
use std::fs;
use std::path::PathBuf;

fn staged_root(world: &mut ApplicationWorld) -> PathBuf {
    world.scratch_folder().join("generated-part-save")
}

#[given(
    "a writable copy of `fixtures/cad/single-occurrence.oad` is staged in an isolated working folder"
)]
fn stage_single_occurrence(world: &mut ApplicationWorld) {
    let dir = staged_root(world);
    fs::create_dir_all(&dir).unwrap();
    let dst = dir.join("single-occurrence.oad");
    fs::copy(
        scenario_root().join("fixtures/cad/single-occurrence.oad"),
        &dst,
    )
    .unwrap();
    world.saved_path = Some(dst);
}

#[given(
    "a copy of `fixtures/cad/extrusion/extrusion-rect-8mm.opd` is staged in its `extrusion` subfolder so the component reference resolves"
)]
fn stage_component_reference(world: &mut ApplicationWorld) {
    let sub = staged_root(world).join("extrusion");
    fs::create_dir_all(&sub).unwrap();
    fs::copy(
        scenario_root().join("fixtures/cad/extrusion/extrusion-rect-8mm.opd"),
        sub.join("extrusion-rect-8mm.opd"),
    )
    .unwrap();
}

#[given("the user opens the staged assembly")]
fn open_staged_assembly(world: &mut ApplicationWorld) {
    let path = world.saved_path.clone().expect("expected staged assembly");
    world.open_fixture(&path);
    world.pump(Vec::new());
}

#[given("the working folder has no previously generated Simplify part")]
fn no_prior_simplify_part(world: &mut ApplicationWorld) {
    let dir = staged_root(world);
    for entry in fs::read_dir(&dir).unwrap() {
        let path = entry.unwrap().path();
        if path.extension().and_then(|s| s.to_str()) == Some("opd") {
            let _ = fs::remove_file(path);
        }
    }
}

#[given("the user places a second occurrence of the native part 60 mm along X from the first")]
fn place_second_occurrence(world: &mut ApplicationWorld) {
    let part = staged_root(world).join("extrusion/extrusion-rect-8mm.opd");
    let transform = Matrix {
        cells: [
            1., 0., 0., 6., 0., 1., 0., 0., 0., 0., 1., 0., 0., 0., 0., 1.,
        ],
    };
    world
        .app()
        .owner
        .document_host()
        .place_component_file_with_grounded(&part, "extrusion-rect-8mm:2", transform, Some(false))
        .unwrap();
    world.pump(Vec::new());
}

#[given("the user simplifies the assembly with New Part File and accepts its defaults")]
fn simplify_with_defaults(world: &mut ApplicationWorld) {
    world.click_text("Assemble");
    world.pump(Vec::new());
    world.click_text("Simplify");
    world.pump(Vec::new());
    let ok = world.run_in_window("Simplify", "OK").center();
    world.click(diagnostics::pointer_pixels(ok));
    world.pump(Vec::new());
    world.pump(Vec::new());
}

#[given("the resulting part is active with two solid bodies and a source-assembly reference")]
fn resulting_part_active(world: &mut ApplicationWorld) {
    assert_eq!(world.state().document_type, Some(DOCUMENT_PART));
    let id = world.active_id();
    world.previous_document = Some(id);
    let bodies = Client::new(world.app().owner.document_host())
        .body()
        .list(&Default::default())
        .unwrap()
        .bodies
        .unwrap_or_default();
    assert_eq!(bodies.len(), 2, "expected two solid bodies");
}

#[given("the assigned output path is clean and its part file is absent")]
fn assigned_output_path_absent(world: &mut ApplicationWorld) {
    let path = staged_root(world).join("single-occurrence_Simplified.opd");
    assert!(!path.exists(), "expected {path:?} to be absent before save");
    world.saved_path = Some(path);
}

#[then("the part file is written to its assigned output location")]
fn part_written_to_assigned_location(world: &mut ApplicationWorld) {
    let path = world
        .saved_path
        .as_ref()
        .expect("expected assigned output path");
    assert!(path.is_file(), "expected saved part at {path:?}");
}
