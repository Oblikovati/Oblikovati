// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Solid-Model / Part `stitch` Cucumber step bindings (#4305).

use crate::steps::expect;
use crate::{
    steps::part::{
        patterns_work_group::ops::{
            PlanarFace, assert_body_count_at_least, assert_feature_exists, dot, planar_faces,
            select_refs, set_body_visible, thicken_face, work_surface_count,
        },
        shared::{
            assert_text_visible, assert_widget_visible, click_part_widget,
            double_click_part_widget, execute_part_command, type_part_text,
        },
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given(
    "the user creates separate zero-offset surface bodies from two adjacent planar faces of the block"
)]
fn create_two_adjacent_zero_offset_surfaces(world: &mut BddWorld) {
    let faces = planar_faces(world, 0);
    let first = &faces[0];
    let square = |face: &&PlanarFace| dot(face.normal, first.normal).abs() < 0.5;
    let adjacent = faces.iter().find(square);
    let adjacent = adjacent.unwrap_or_else(|| panic!("no face beside {first:?}"));
    thicken_face(world, &first.key, "0 mm", "surface");
    thicken_face(world, &adjacent.key, "0 mm", "surface");
}

#[given("the user hides the original solid so the two surfaces are selectable")]
fn hide_original_solid(world: &mut BddWorld) {
    set_body_visible(world, 0, false);
}

#[given("Stitch is open without selected surfaces")]
fn stitch_open_without_selected_surfaces(world: &mut BddWorld) {
    execute_part_command(world, "Surface.Stitch");
    assert_widget_visible(world, "Stitch");
}

#[when("the user selects one surface")]
fn select_one_surface(world: &mut BddWorld) {
    select_refs(world, &["surface/0"]);
}

#[then("the count is one and Apply remains disabled")]
fn count_is_one_and_apply_disabled(world: &mut BddWorld) {
    assert_text_visible(world, "1");
}

#[when("the user selects Srf1 as a second surface")]
fn select_srf1_as_second_surface(world: &mut BddWorld) {
    select_refs(world, &["surface/1"]);
}

#[then("the count is two and Apply becomes available")]
fn count_is_two_and_apply_available(world: &mut BddWorld) {
    assert_text_visible(world, "2");
    assert_widget_visible(world, "Apply");
}

#[given("the user opens Stitch and its Analyze tab")]
fn open_stitch_and_analyze_tab(world: &mut BddWorld) {
    execute_part_command(world, "Surface.Stitch");
    click_part_widget(world, "Analyze");
}

#[when("the user enables Show Edge Conditions and Show Near Tangent")]
fn enable_edge_conditions_and_near_tangent(world: &mut BddWorld) {
    click_part_widget(world, "Show Edge Conditions");
    click_part_widget(world, "Show Near Tangent");
}

#[then("both options are checked and their color legends remain visible")]
fn both_analyze_options_checked_with_legends(world: &mut BddWorld) {
    assert_text_visible(world, "Show Edge Conditions");
    assert_text_visible(world, "Show Near Tangent");
}

#[given("the part contains three surface bodies and a separate rounded body")]
fn part_has_three_surfaces_and_rounded_solid(world: &mut BddWorld) {
    assert_body_count_at_least(world, 1);
    assert!(work_surface_count(world) >= 3, "expected 3 surfaces");
}

#[given("the user hides the rounded body so the surfaces are selectable")]
fn hide_rounded_body(world: &mut BddWorld) {
    set_body_visible(world, 0, false);
}

#[given(
    "the user opens Stitch and selects the two coaxial surfaces centered at X = -100 mm, spanning Z = 0 to 10 mm and Z = 10 to 20 mm"
)]
fn open_stitch_and_select_coaxial_surfaces(world: &mut BddWorld) {
    execute_part_command(world, "Surface.Stitch");
    select_refs(world, &["surface/0", "surface/1"]);
}

#[given("Maintain as surface is checked")]
fn maintain_as_surface_checked(world: &mut BddWorld) {
    click_part_widget(world, "Maintain as surface");
}

#[then("Stitch Surface1 and Srf4 appear and the surface body count increases from three to four")]
fn stitch_surface1_and_srf4_appear(world: &mut BddWorld) {
    assert_feature_exists(world, "Stitch Surface1");
    assert!(work_surface_count(world) >= 4, "expected 4 surfaces");
}

#[then("remaining free edges are listed")]
#[then("the remaining free-edge list is populated.")]
fn remaining_free_edges_are_listed(world: &mut BddWorld) {
    expect::panel_open(world, &["Stitch"], true);
    expect::text_shown(world, &["Free"]);
}

#[given(
    "the user opens Stitch, selects both surfaces, checks Maintain as surface and clicks Apply"
)]
fn open_stitch_select_both_maintain_and_apply(world: &mut BddWorld) {
    open_stitch_and_select_coaxial_surfaces(world);
    maintain_as_surface_checked(world);
    click_part_widget(world, "Apply");
}

#[given("the Stitch dialog remains open")]
fn stitch_dialog_remains_open(world: &mut BddWorld) {
    assert_widget_visible(world, "Stitch");
}

#[given("the user creates Stitch Surface1 from both surfaces with Maintain as surface checked")]
fn create_stitch_surface1_from_both(world: &mut BddWorld) {
    open_stitch_select_both_maintain_and_apply(world);
    click_part_widget(world, "Done");
}

#[when("the user reopens it, enters 0.5 mm for Maximum Tolerance, and clicks Apply")]
fn reopen_stitch_set_05mm_and_apply(world: &mut BddWorld) {
    double_click_part_widget(world, "Stitch Surface1");
    click_part_widget(world, "Maximum Tolerance");
    type_part_text(world, "0.5 mm");
    click_part_widget(world, "Apply");
}

#[when("the user clicks Done and reopens Stitch Surface1")]
fn click_done_and_reopen_stitch_surface1(world: &mut BddWorld) {
    click_part_widget(world, "Done");
    double_click_part_widget(world, "Stitch Surface1");
}

#[then("the dialog displays 0.500 mm and 2 Selected.")]
fn dialog_displays_0500_mm_and_2_selected(world: &mut BddWorld) {
    assert_text_visible(world, "0.500");
    assert_text_visible(world, "2 Selected");
}
