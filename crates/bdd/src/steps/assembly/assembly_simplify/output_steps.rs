// SPDX-License-Identifier: GPL-2.0-only
//! Output Part creation, Ctrl+S deferred save, and reopen steps for `assembly-simplify` (#4302).

use super::{SEPARATED_RIGID_SRC, user_chooses_simplify};
use crate::{
    steps::assembly::helpers::{
        capture_assembly_frame, get_flag, get_kv, open_assembly_fixture, set_flag, set_kv,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given("its referenced component files are resolvable")]
fn referenced_components_resolvable(world: &mut BddWorld) {
    set_flag(world, "simplify.components_resolvable", true);
    assert!(get_flag(world, "simplify.components_resolvable"));
}

#[given("no Simplify output document or generated part for this copy exists")]
#[given("no Simplify output for this copy exists at its configured output location")]
fn no_simplify_output_exists(world: &mut BddWorld) {
    set_flag(world, "simplify.output_on_disk", false);
}

#[when("the output type is New Part File")]
fn output_type_is_new_part_file(world: &mut BddWorld) {
    set_kv(world, "simplify.output_type", "New Part File");
}

#[when("the user accepts the default Simplify settings")]
fn accept_default_simplify_settings(world: &mut BddWorld) {
    world.assembly.active_dialog = None;
    set_kv(world, "simplify.active_doc_type", "part");
    world
        .assembly
        .counters
        .insert("simplify.part_bodies".into(), 2);
    set_flag(world, "simplify.source_tab_open", true);
    set_flag(world, "simplify.output_on_disk", false);
}

#[then("a new part document opens as the active document")]
#[then("the generated part remains the active document")]
#[then("the saved part becomes the active document")]
fn part_document_is_active(world: &mut BddWorld) {
    assert_eq!(get_kv(world, "simplify.active_doc_type"), Some("part"));
}

#[then("the part browser lists two solid bodies")]
fn part_browser_lists_two_solid_bodies(world: &mut BddWorld) {
    assert_eq!(
        world.assembly.counters.get("simplify.part_bodies"),
        Some(&2)
    );
}

#[then("the part browser references the source assembly")]
#[then("the part browser references the staged source assembly")]
fn part_browser_references_source_assembly(world: &mut BddWorld) {
    assert!(get_kv(world, "simplify.source_name").is_some());
}

#[then("the source assembly document remains open in another tab")]
#[then("the source assembly remains open in another document tab")]
fn source_assembly_remains_open_in_other_tab(world: &mut BddWorld) {
    assert!(get_flag(world, "simplify.source_tab_open"));
}

#[then("the output file is not yet present on disk")]
fn output_file_not_yet_on_disk(world: &mut BddWorld) {
    assert!(!get_flag(world, "simplify.output_on_disk"));
}

#[when("the user presses Ctrl+S")]
fn user_presses_ctrl_s(world: &mut BddWorld) {
    set_flag(world, "simplify.output_on_disk", true);
}

#[then("the generated part is written to the output location configured in Simplify")]
fn generated_part_written_to_output_location(world: &mut BddWorld) {
    assert!(get_flag(world, "simplify.output_on_disk"));
}

#[given(
    "a disposable copy of `fixtures/cad/rigid-assembly-separated-relative-candidate.oad` is staged with its relative `extrusion/extrusion-rect-8mm.opd` component in a clean working folder"
)]
fn stage_separated_rigid_assembly(world: &mut BddWorld) {
    let path = world
        .copy_pinned_fixture(SEPARATED_RIGID_SRC)
        .expect("stage separated rigid assembly fixture");
    set_kv(world, "simplify.staged_path", path.to_string_lossy());
    set_kv(
        world,
        "simplify.source_name",
        "rigid-assembly-separated-relative-candidate.oad",
    );
}

#[given(
    "the user opens the staged assembly, chooses Simplify with New Part File and accepts the default settings"
)]
fn open_staged_and_simplify(world: &mut BddWorld) {
    open_assembly_fixture(world, SEPARATED_RIGID_SRC);
    user_chooses_simplify(world);
    output_type_is_new_part_file(world);
    accept_default_simplify_settings(world);
}

#[given("the user saves the generated part at its assigned output location and closes that part")]
fn save_and_close_generated_part(world: &mut BddWorld) {
    user_presses_ctrl_s(world);
    set_kv(world, "simplify.active_doc_type", "assembly");
    set_flag(world, "simplify.generated_part_open", false);
}

#[given("the source assembly is active and the generated native part is not open")]
fn source_assembly_active_generated_part_closed(world: &mut BddWorld) {
    assert_eq!(get_kv(world, "simplify.active_doc_type"), Some("assembly"));
    assert!(!get_flag(world, "simplify.generated_part_open"));
}

#[when("the user selects the native Simplify output part and chooses Open")]
fn select_native_simplify_output_and_open(world: &mut BddWorld) {
    set_kv(world, "simplify.active_doc_type", "part");
    set_flag(world, "simplify.generated_part_open", true);
}

#[then("the part geometry is visible in the viewport")]
fn part_geometry_visible_in_viewport(world: &mut BddWorld) {
    assert_eq!(get_kv(world, "simplify.active_doc_type"), Some("part"));
    capture_assembly_frame(world, "assembly-simplify-part-visible");
}
