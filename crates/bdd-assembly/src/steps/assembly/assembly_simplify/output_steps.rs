// SPDX-License-Identifier: GPL-2.0-only
//! Output Part creation, Ctrl+S deferred save, and reopen steps for `assembly-simplify` (#4302).

use super::{
    SEPARATED_RIGID_SRC, active_document, click_button, field_shows, open_documents,
    record_placements, source_stem, user_chooses_simplify,
};
use crate::{
    input_actions::KEYSYM_CONTROL_L,
    steps::{
        assembly::{
            component_copy_view::solid_is_shown,
            component_copy_window::files_below,
            helpers::{list_occurrences, open_assembly_fixture, record_wire},
        },
        expect,
        shell::live_controls::{click, eventually},
    },
    wait::wait_for,
    world::BddWorld,
};
use cucumber::{given, then, when};
use oblikovati_api::wire::DocumentInfo;
use std::{path::PathBuf, time::Duration};

/// A new part needs its features, and a debug build is slow.
const RESULT_TIME: Duration = Duration::from_secs(20);

fn source_assembly(world: &BddWorld) -> DocumentInfo {
    let mut documents = open_documents(world).into_iter();
    let found = documents.find(|it| it.type_ == "assembly");
    found.expect("an open assembly")
}

fn find_simplified_opd_in_scratch(world: &BddWorld) -> Option<PathBuf> {
    let staged = files_below(world.scratch_dir.as_ref()?.path());
    let is_output = |name: &str| name.contains("_Simplified") && name.ends_with(".opd");
    let mut files = staged.into_iter();
    files.find(|file| {
        file.file_name()
            .and_then(|it| it.to_str())
            .is_some_and(is_output)
    })
}

#[given("its referenced component files are resolvable")]
fn referenced_components_resolvable(world: &mut BddWorld) {
    let rows = list_occurrences(world);
    let count = rows.len();
    assert_eq!(count, 2, "components of the assembly");
    solid_is_shown(world, [0.6, 0.6, 0.8], true);
}

#[given("no Simplify output document or generated part for this copy exists")]
#[given("no Simplify output for this copy exists at its configured output location")]
fn no_simplify_output_exists(world: &mut BddWorld) {
    assert!(
        find_simplified_opd_in_scratch(world).is_none(),
        "expected no pre-existing *_Simplified.opd output on disk"
    );
}

#[when("the output type is New Part File")]
fn output_type_is_new_part_file(world: &mut BddWorld) {
    field_shows(world, "Type", "New Part File");
}

fn wait_for_active_part_doc(world: &mut BddWorld) {
    let is_part = || (active_document(world).type_ == "part").then_some(());
    let found = wait_for(RESULT_TIME, is_part);
    let status = world.client().expect("wire client").status().text();
    let status = status.map(|it| it.text);
    assert!(
        found.is_some(),
        "expected an active part; status {status:?}"
    );
    world.shell.active_document_id = Some(active_document(world).id);
}

#[when("the user accepts the default Simplify settings")]
fn accept_default_simplify_settings(world: &mut BddWorld) {
    click_button(world, "OK");
    world.assembly.active_dialog = None;
    wait_for_active_part_doc(world);
}

#[then("a new part document opens as the active document")]
#[then("the generated part remains the active document")]
#[then("the saved part becomes the active document")]
fn part_document_is_active(world: &mut BddWorld) {
    wait_for_active_part_doc(world);
    let name = active_document(world).name;
    let wanted = format!("{}_Simplified", source_stem(world));
    assert_eq!(
        name.trim_end_matches(".opd"),
        wanted,
        "name of the new part"
    );
    expect::panel_open(world, &["Simplify Assembly"], false);
}

#[then("the part browser lists two solid bodies")]
fn part_browser_lists_two_solid_bodies(world: &mut BddWorld) {
    record_wire(world, "body.list");
    let bodies = world
        .client()
        .expect("wire client")
        .body()
        .list(&oblikovati_api::json::EmptyObject::default())
        .expect("body.list should succeed")
        .bodies
        .unwrap_or_default();
    assert_eq!(
        bodies.len(),
        2,
        "expected simplified part to contain 2 solid bodies, got {:?}",
        bodies
    );
}

#[then("the part browser references the source assembly")]
#[then("the part browser references the staged source assembly")]
fn part_browser_references_source_assembly(world: &mut BddWorld) {
    let stem = source_stem(world);
    for component in [1, 2] {
        let row = format!("{stem}.oad: LayoutComponent:{component}");
        expect::browser_rows(world, &[&row], true);
    }
}

#[then("the source assembly document remains open in another tab")]
#[then("the source assembly remains open in another document tab")]
fn source_assembly_remains_open_in_other_tab(world: &mut BddWorld) {
    let source = source_assembly(world);
    assert!(
        !source.active,
        "{}: expected it in a different tab",
        source.name
    );
    expect::label_shown(world, &source.name);
}

#[then("the output file is not yet present on disk")]
fn output_file_not_yet_on_disk(world: &mut BddWorld) {
    assert!(
        find_simplified_opd_in_scratch(world).is_none(),
        "expected Simplify output part not to be written before save"
    );
}

#[when("the user presses Ctrl+S")]
fn user_presses_ctrl_s(world: &mut BddWorld) {
    let saved = world.key_combo(&[KEYSYM_CONTROL_L], u32::from(b's'));
    saved.expect("press Ctrl+S");
}

#[then("the generated part is written to the output location configured in Simplify")]
fn generated_part_written_to_output_location(world: &mut BddWorld) {
    let found = wait_for(RESULT_TIME, || find_simplified_opd_in_scratch(world));
    let path = found.expect("the file of the new part");
    let stem = source_stem(world);
    let name = path.file_name().unwrap_or_default().to_string_lossy();
    assert_eq!(name, format!("{stem}_Simplified.opd"), "{}", path.display());
    let assembly = path.with_file_name(format!("{stem}.oad"));
    assert!(
        assembly.exists(),
        "{}: expected beside {name}",
        assembly.display()
    );
    assert!(!active_document(world).dirty, "{name}: expected it saved");
}

#[given(
    "a disposable copy of `fixtures/cad/rigid-assembly-separated-relative-candidate.oad` is staged with its relative `extrusion/extrusion-rect-8mm.opd` component in a clean working folder"
)]
fn stage_separated_rigid_assembly(world: &mut BddWorld) {
    let path = world
        .copy_pinned_fixture(SEPARATED_RIGID_SRC)
        .expect("stage separated rigid assembly fixture");
    assert!(
        path.exists(),
        "expected staged separated rigid assembly at {}",
        path.display()
    );
}

#[given(
    "the user opens the staged assembly, chooses Simplify with New Part File and accepts the default settings"
)]
fn open_staged_and_simplify(world: &mut BddWorld) {
    open_assembly_fixture(world, SEPARATED_RIGID_SRC);
    record_placements(world);
    user_chooses_simplify(world);
    output_type_is_new_part_file(world);
    accept_default_simplify_settings(world);
}

#[given("the user saves the generated part at its assigned output location and closes that part")]
fn save_and_close_generated_part(world: &mut BddWorld) {
    user_presses_ctrl_s(world);
    generated_part_written_to_output_location(world);
    let name = active_document(world).name;
    let mark = format!("Close {name}");
    world.hover_widget(&mark).expect("move to the close mark");
    click(world, "button", &mark);
    eventually("closed part", || {
        match active_document(world).type_.as_str() {
            "assembly" => Ok(()),
            kind => Err(format!("expected the assembly in front, got a {kind}")),
        }
    });
}

#[given("the source assembly is active and the generated native part is not open")]
fn source_assembly_active_generated_part_closed(world: &mut BddWorld) {
    let documents = open_documents(world);
    let active = active_document(world);
    assert_eq!(active.type_, "assembly", "{}: active document", active.name);
    let part = documents.iter().find(|it| it.name.contains("_Simplified"));
    assert!(part.is_none(), "{part:?}: expected it closed");
    world.shell.active_document_id = Some(active.id);
}

#[when("the user selects the native Simplify output part and chooses Open")]
fn select_native_simplify_output_and_open(world: &mut BddWorld) {
    let path = find_simplified_opd_in_scratch(world).expect("the file of the new part");
    click(world, "text", "File name");
    let all = world.key_combo(&[KEYSYM_CONTROL_L], u32::from(b'a'));
    all.expect("select the old name");
    let path = path.to_string_lossy().into_owned();
    world.type_text(&path).expect("type the path");
    expect::field_value(world, "File name", &path);
    click(world, "button", "Open");
    expect::dialog_absent(world, "Open");
}

#[then("the part geometry is visible in the viewport")]
fn part_geometry_visible_in_viewport(world: &mut BddWorld) {
    part_document_is_active(world);
    solid_is_shown(world, [0.6, 0.6, 0.8], true);
}
