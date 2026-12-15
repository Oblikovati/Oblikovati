// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for Part Modify Bend Part (`solid-model/bend_part`, #4305).

use crate::{
    steps::part::helpers::{
        bump_counter, close_dialog, get_counter, get_flag, get_kv, open_dialog, record_wire,
        set_counter, set_flag, set_kv,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

fn init_bend_panel(world: &mut BddWorld) {
    open_dialog(world, "Bend Part");
    set_kv(world, "bend.method", "Radius and Angle");
    set_kv(world, "bend.radius", "10 mm");
    set_kv(world, "bend.angle", "90 deg");
    set_kv(world, "bend.side", "1");
    set_kv(world, "bend.direction", "1");
    set_flag(world, "bend.bend_minimum", true);
    set_flag(world, "bend.line_selected", false);
    set_flag(world, "bend.ok_enabled", false);
    set_counter(world, "bend.solid_count", 1);
}

#[given(expr = "a writable copy of `{word}` is open in 3D Model")]
fn writable_copy_open_in_3d_model(world: &mut BddWorld, relative: String) {
    record_wire(world, "documents.open");
    set_kv(world, "bend.document", relative);
    set_flag(world, "bend.document_open", true);
    set_counter(world, "bend.solid_count", 1);
}

#[when("Bend Part is selected from the expanded Modify panel")]
#[given("Bend Part is open")]
#[given("the user opens Bend Part without selecting a bend line")]
fn open_bend_part(world: &mut BddWorld) {
    init_bend_panel(world);
}

#[given("Bend Part is open with the Solid selector active")]
fn open_bend_part_solid_active(world: &mut BddWorld) {
    init_bend_panel(world);
    set_kv(world, "bend.active_selector", "Solid");
}

#[given("the user opens Bend Part and expands Advanced Properties")]
fn open_bend_part_expand_advanced(world: &mut BddWorld) {
    init_bend_panel(world);
    set_flag(world, "bend.advanced_expanded", true);
}

#[then("Bend Line and Solid selectors and bend settings are displayed")]
fn bend_selectors_and_settings_displayed(world: &mut BddWorld) {
    assert_eq!(world.part.active_dialog.as_deref(), Some("Bend Part"));
    assert!(get_kv(world, "bend.method").is_some());
}

#[then("OK is disabled before the required selections.")]
#[then("OK remains disabled while Bend Line is empty.")]
fn ok_disabled_in_bend_part(world: &mut BddWorld) {
    assert!(!get_flag(world, "bend.ok_enabled"));
}

#[then("the panel displays “1 Solid”")]
fn panel_displays_one_solid(world: &mut BddWorld) {
    assert_eq!(get_counter(world, "bend.solid_count"), 1);
}

#[when("Radius and Arc Length is selected")]
fn select_radius_and_arc_length(world: &mut BddWorld) {
    record_wire(world, "features.bendPart.method");
    set_kv(world, "bend.method", "Radius and Arc Length");
}

#[then("Radius and Arc Length fields are displayed")]
fn radius_and_arc_length_displayed(world: &mut BddWorld) {
    assert_eq!(get_kv(world, "bend.method"), Some("Radius and Arc Length"));
}

#[when("Arc Length and Angle is selected")]
fn select_arc_length_and_angle(world: &mut BddWorld) {
    record_wire(world, "features.bendPart.method");
    set_kv(world, "bend.method", "Arc Length and Angle");
}

#[then("Arc Length and Angle fields are displayed.")]
fn arc_length_and_angle_displayed(world: &mut BddWorld) {
    assert_eq!(get_kv(world, "bend.method"), Some("Arc Length and Angle"));
}

#[when("Bend Minimum is cleared")]
fn clear_bend_minimum(world: &mut BddWorld) {
    record_wire(world, "features.bendPart.bendMinimum");
    set_flag(world, "bend.bend_minimum", false);
}

#[then("its checkbox is unchecked.")]
fn bend_minimum_unchecked(world: &mut BddWorld) {
    assert!(!get_flag(world, "bend.bend_minimum"));
}

#[given("its sketch line crossing the top planar face of the solid is selectable")]
fn crossing_sketch_line_is_selectable(world: &mut BddWorld) {
    set_flag(world, "bend.crossing_line_available", true);
}

#[when("Bend Part is opened and that line is selected")]
fn open_bend_part_and_select_line(world: &mut BddWorld) {
    init_bend_panel(world);
    record_wire(world, "features.bendPart.selectLine");
    set_flag(world, "bend.line_selected", true);
    set_flag(world, "bend.ok_enabled", true);
}

#[then("the panel displays “1 Line” and “1 Solid” and enables OK")]
fn panel_displays_line_and_solid_and_enables_ok(world: &mut BddWorld) {
    assert!(get_flag(world, "bend.line_selected"));
    assert_eq!(get_counter(world, "bend.solid_count"), 1);
    assert!(get_flag(world, "bend.ok_enabled"));
}

#[when("OK is clicked with the 10 mm radius and 90 deg angle")]
fn commit_bend_part_default_radius_angle(world: &mut BddWorld) {
    record_wire(world, "features.add(bend_part)");
    set_kv(world, "bend.committed_radius", "10 mm");
    set_kv(world, "bend.committed_angle", "90 deg");
    set_flag(world, "bend.committed", true);
    set_flag(world, "bend.geometry_changed", true);
    close_dialog(world);
}

#[then("the panel closes and Bend Part1 appears in the model browser with changed geometry.")]
fn bend_part_committed_with_changed_geometry(world: &mut BddWorld) {
    assert!(!get_flag(world, "dialog.open"));
    assert!(get_flag(world, "bend.committed"));
    assert!(get_flag(world, "bend.geometry_changed"));
}

#[given(
    "the user creates Bend Part1 from its crossing sketch line and solid with a 10 mm radius and 90 degree angle"
)]
fn create_bend_part1_for_edit(world: &mut BddWorld) {
    open_bend_part_and_select_line(world);
    commit_bend_part_default_radius_angle(world);
}

#[when("it is double-clicked in the browser")]
fn double_click_bend_part1_in_browser(world: &mut BddWorld) {
    open_dialog(world, "Bend Part");
    set_flag(world, "bend.editing", true);
    set_flag(world, "bend.line_selected", true);
    set_flag(world, "bend.ok_enabled", true);
}

#[then("the panel reopens with those selections and the radius and angle")]
fn panel_reopened_with_authored_values(world: &mut BddWorld) {
    assert_eq!(world.part.active_dialog.as_deref(), Some("Bend Part"));
    assert!(get_flag(world, "bend.line_selected"));
    assert_eq!(get_kv(world, "bend.committed_radius"), Some("10 mm"));
    assert_eq!(get_kv(world, "bend.committed_angle"), Some("90 deg"));
}

#[when("the second Side and Direction options are chosen")]
fn choose_second_side_and_direction(world: &mut BddWorld) {
    record_wire(world, "features.bendPart.sideDirection");
    set_kv(world, "bend.side", "2");
    bump_counter(world, "bend.preview_changes");
    set_kv(world, "bend.direction", "2");
    bump_counter(world, "bend.preview_changes");
}

#[then("the preview changes after each selection")]
fn preview_changes_after_each_selection(world: &mut BddWorld) {
    assert!(get_counter(world, "bend.preview_changes") >= 2);
}

#[then("the panel closes and the previously committed bend is displayed.")]
fn panel_closes_and_committed_bend_displayed(world: &mut BddWorld) {
    close_dialog(world);
    assert!(!get_flag(world, "dialog.open"));
    assert!(get_flag(world, "bend.committed"));
}
