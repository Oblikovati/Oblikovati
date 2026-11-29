// SPDX-License-Identifier: GPL-2.0-only
//! Multi-assembly tab switching and rigid relationship steps for `assembly/assembly-document-basics`.
use super::*;
use cucumber::{given, then, when};
use std::path::Path;

fn stage_adjacent_assemblies(world: &mut ApplicationWorld) -> (u64, u64) {
    let dir = world.scratch_folder().join("assembly-doc-basics");
    let extrusion_dir = dir.join("extrusion");
    std::fs::create_dir_all(&extrusion_dir).unwrap();
    let comp_src = fixture_path("fixtures/cad/extrusion/extrusion-rect-8mm.opd");
    std::fs::copy(&comp_src, extrusion_dir.join("extrusion-rect-8mm.opd")).unwrap();
    let first_src = fixture_path("fixtures/cad/single-occurrence.oad");
    let second_src = fixture_path("fixtures/cad/rigid-assembly-separated-relative-candidate.oad");
    let first_dest = dir.join("single-occurrence.oad");
    let second_dest = dir.join("rigid-assembly-separated-relative-candidate.oad");
    std::fs::copy(&first_src, &first_dest).unwrap();
    std::fs::copy(&second_src, &second_dest).unwrap();
    let first_id = open_and_track(world, &first_dest);
    let second_id = open_and_track(world, &second_dest);
    world.parts = vec![first_id, second_id];
    (first_id, second_id)
}

fn open_and_track(world: &mut ApplicationWorld, path: &Path) -> u64 {
    let id = world
        .app()
        .owner
        .document_host()
        .open_path(path, true)
        .unwrap();
    settle(world);
    world.activate_through_tab(id);
    settle(world);
    id
}

#[given(
    "the saved fixtures \"fixtures/cad/blank-metric-assembly.oad\" and \"fixtures/cad/single-occurrence.oad\" are open in the MCAD Software"
)]
fn saved_blank_and_single_open(world: &mut ApplicationWorld) {
    let blank = fixture_path("fixtures/cad/blank-metric-assembly.oad");
    let single = fixture_path("fixtures/cad/single-occurrence.oad");
    let first = open_and_track(world, &blank);
    let second = open_and_track(world, &single);
    world.parts = vec![first, second];
}

#[given("\"blank-metric-assembly.oad\" is active")]
fn blank_metric_assembly_is_active(world: &mut ApplicationWorld) {
    let id = find_open_document(world, "blank-metric-assembly.oad");
    world.activate_through_tab(id);
    settle(world);
    assert_tab_active(world, "blank-metric-assembly.oad");
}

#[when("the user selects the \"single-occurrence.oad\" document tab")]
fn select_single_occurrence_tab(world: &mut ApplicationWorld) {
    let id = find_open_document(world, "single-occurrence.oad");
    world.click_tab(id);
    settle(world);
}

#[when("the user selects the \"blank-metric-assembly.oad\" document tab")]
fn select_blank_metric_assembly_tab(world: &mut ApplicationWorld) {
    let id = find_open_document(world, "blank-metric-assembly.oad");
    world.click_tab(id);
    settle(world);
}

#[given(
    "disposable copies of `fixtures/cad/single-occurrence.oad` and `fixtures/cad/rigid-assembly-separated-relative-candidate.oad` are open in adjacent tabs in that order"
)]
#[given(
    "disposable copies of \"fixtures/cad/single-occurrence.oad\" and \"fixtures/cad/rigid-assembly-separated-relative-candidate.oad\" are open in adjacent tabs in that order"
)]
fn disposable_adjacent_assemblies_open(world: &mut ApplicationWorld) {
    stage_adjacent_assemblies(world);
}

#[given("their relative `extrusion/extrusion-rect-8mm.opd` component is staged")]
fn verify_relative_component_staged(world: &mut ApplicationWorld) {
    let staged = world
        .scratch_folder()
        .join("assembly-doc-basics/extrusion/extrusion-rect-8mm.opd");
    assert!(staged.is_file(), "expected staged component at {staged:?}");
}

#[given("the user creates a rigid relationship between the second assembly's two occurrences")]
fn create_rigid_relationship_on_second_assembly(world: &mut ApplicationWorld) {
    let second = world.parts[1];
    world.activate_through_tab(second);
    settle(world);
    let rigid_btn = world
        .run_in_window("##application-ribbon", "Rigid")
        .center();
    world.click(diagnostics::pointer_pixels(rigid_btn));
    settle(world);
    assert_window_contains(world, "Model", "Rigid:1");
}

#[given("the second assembly is named \"RigidAssembly\"")]
fn verify_second_assembly_named_rigid(world: &mut ApplicationWorld) {
    let second = world.parts[1];
    let name = world.document_name(second);
    assert!(
        norm(&name).contains("RigidAssembly"),
        "expected second assembly named RigidAssembly, got {name:?}"
    );
}

#[given("\"single-occurrence.oad\" is active")]
#[given("the first assembly is active")]
fn first_assembly_is_active(world: &mut ApplicationWorld) {
    let first = world.parts[0];
    world.activate_through_tab(first);
    settle(world);
    world.expect_active(first);
}

#[then("\"RigidAssembly\" becomes active")]
fn rigid_assembly_becomes_active(world: &mut ApplicationWorld) {
    world.expect_active(world.parts[1]);
    assert_tab_active(world, "RigidAssembly");
}

#[then("the second assembly becomes active")]
fn second_assembly_becomes_active(world: &mut ApplicationWorld) {
    world.expect_active(world.parts[1]);
}

#[then("the first assembly becomes active again")]
fn first_assembly_becomes_active_again(world: &mut ApplicationWorld) {
    world.expect_active(world.parts[0]);
}

#[then("the assembly browser shows \"Rigid:1\" and two component occurrences")]
fn browser_shows_rigid_and_two_occurrences(world: &mut ApplicationWorld) {
    assert_active_occurrence_count(world, 2);
    assert_window_contains(world, "Model", "Rigid:1");
}

#[then("the assembly browser lists two component occurrences")]
fn browser_lists_two_occurrences(world: &mut ApplicationWorld) {
    assert_active_occurrence_count(world, 2);
    let browser = world.state().browser.expect("expected assembly browser");
    for occ in &browser.occurrences {
        assert_window_contains(world, "Model", &occ.name);
    }
}

#[then("its assembly browser lists one component occurrence")]
fn browser_lists_one_occurrence(world: &mut ApplicationWorld) {
    assert_active_occurrence_count(world, 1);
    let browser = world.state().browser.expect("expected assembly browser");
    assert_window_contains(world, "Model", &browser.occurrences[0].name);
}

#[then("the viewport displays both component occurrences")]
#[then("both separated component occurrences are visible in the viewport")]
fn viewport_displays_both_occurrences(world: &mut ApplicationWorld) {
    assert_active_occurrence_count(world, 2);
    world.expect_drawn_region();
}

#[then("\"RigidAssembly\" remains open")]
#[then("the second assembly remains open")]
fn second_assembly_remains_open(world: &mut ApplicationWorld) {
    let name = world.document_name(world.parts[1]);
    world.expect_tab(&name);
}

#[then("the first assembly remains open")]
fn first_assembly_remains_open(world: &mut ApplicationWorld) {
    let name = world.document_name(world.parts[0]);
    world.expect_tab(&name);
}
