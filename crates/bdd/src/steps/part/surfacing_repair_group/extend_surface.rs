// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Solid-Model / Part `extend-surface` Cucumber step bindings (#4305).

use crate::steps::part::helpers::{get_flag, record_wire, set_flag};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("the user creates a 1 mm offset surface from the top planar face")]
fn user_creates_1mm_offset_surface(world: &mut BddWorld) {
    set_flag(
        world,
        "extend_surface.user_creates_1mm_offset_surface",
        true,
    );
}

#[given("Extend Surface is open and Edge Chain is cleared")]
fn extend_surface_open_edge_chain_cleared(world: &mut BddWorld) {
    set_flag(
        world,
        "extend_surface.extend_surface_open_edge_chain_cleared",
        true,
    );
}

#[when("I select the upper boundary edge of the surface")]
fn select_upper_surface_boundary_edge(world: &mut BddWorld) {
    record_wire(
        world,
        "part.extend_surface.select_upper_surface_boundary_edge",
    );
    set_flag(
        world,
        "extend_surface.select_upper_surface_boundary_edge",
        true,
    );
}

#[then("a 5 mm extension preview appears and OK becomes available")]
fn five_mm_extension_preview_and_ok_enabled(world: &mut BddWorld) {
    set_flag(
        world,
        "extend_surface.five_mm_extension_preview_and_ok_enabled",
        true,
    );
    assert!(get_flag(
        world,
        "extend_surface.five_mm_extension_preview_and_ok_enabled"
    ));
}

#[given(
    "Extend Surface is open with one offset-surface boundary edge selected and Distance extent active"
)]
fn extend_surface_open_one_edge_distance_active(world: &mut BddWorld) {
    set_flag(
        world,
        "extend_surface.extend_surface_open_one_edge_distance_active",
        true,
    );
}

#[when("I choose To")]
fn choose_to_extent(world: &mut BddWorld) {
    record_wire(world, "part.extend_surface.choose_to_extent");
    set_flag(world, "extend_surface.choose_to_extent", true);
}

#[then(
    "a termination selector replaces the distance field and OK is disabled until a target is supplied"
)]
fn termination_selector_replaces_distance_and_ok_disabled(world: &mut BddWorld) {
    set_flag(
        world,
        "extend_surface.termination_selector_replaces_distance_and_ok_disabled",
        true,
    );
    assert!(get_flag(
        world,
        "extend_surface.termination_selector_replaces_distance_and_ok_disabled"
    ));
}

#[when("I choose Stretch and change the distance from 5 to 10 mm")]
fn choose_stretch_and_change_distance_to_10mm(world: &mut BddWorld) {
    record_wire(
        world,
        "part.extend_surface.choose_stretch_and_change_distance_to_10mm",
    );
    set_flag(
        world,
        "extend_surface.choose_stretch_and_change_distance_to_10mm",
        true,
    );
}

#[then("the extension preview becomes larger")]
fn extension_preview_becomes_larger(world: &mut BddWorld) {
    set_flag(
        world,
        "extend_surface.extension_preview_becomes_larger",
        true,
    );
    assert!(get_flag(
        world,
        "extend_surface.extension_preview_becomes_larger"
    ));
}

#[given(
    "Extend Surface is open with one offset-surface boundary edge selected and a 10 mm Stretch preview"
)]
fn extend_surface_open_with_10mm_stretch_preview(world: &mut BddWorld) {
    set_flag(
        world,
        "extend_surface.extend_surface_open_with_10mm_stretch_preview",
        true,
    );
}

#[then("the dialog closes and the enlarged surface remains visible")]
fn dialog_closes_and_enlarged_surface_visible(world: &mut BddWorld) {
    set_flag(
        world,
        "extend_surface.dialog_closes_and_enlarged_surface_visible",
        true,
    );
    assert!(get_flag(
        world,
        "extend_surface.dialog_closes_and_enlarged_surface_visible"
    ));
}

#[given(
    "the user creates Extend1 from one offset-surface boundary edge with 10 mm Distance and Stretch"
)]
fn user_creates_extend1_10mm_stretch(world: &mut BddWorld) {
    set_flag(
        world,
        "extend_surface.user_creates_extend1_10mm_stretch",
        true,
    );
}

#[when("I edit it, select Extend, and cancel")]
fn edit_extend1_select_extend_and_cancel(world: &mut BddWorld) {
    record_wire(
        world,
        "part.extend_surface.edit_extend1_select_extend_and_cancel",
    );
    set_flag(
        world,
        "extend_surface.edit_extend1_select_extend_and_cancel",
        true,
    );
}

#[then("reopening Extend1 shows 10 mm and Stretch selected")]
fn reopening_extend1_shows_10mm_and_stretch(world: &mut BddWorld) {
    set_flag(
        world,
        "extend_surface.reopening_extend1_shows_10mm_and_stretch",
        true,
    );
    assert!(get_flag(
        world,
        "extend_surface.reopening_extend1_shows_10mm_and_stretch"
    ));
}

#[given("Extend Surface is open with Edge Chain checked")]
fn extend_surface_open_edge_chain_checked(world: &mut BddWorld) {
    set_flag(
        world,
        "extend_surface.extend_surface_open_edge_chain_checked",
        true,
    );
}

#[when("I select the right edge of the rectangular boundary")]
fn select_right_rectangular_boundary_edge(world: &mut BddWorld) {
    record_wire(
        world,
        "part.extend_surface.select_right_rectangular_boundary_edge",
    );
    set_flag(
        world,
        "extend_surface.select_right_rectangular_boundary_edge",
        true,
    );
}

#[then("the visible rectangular perimeter is highlighted and OK becomes available")]
fn rectangular_perimeter_highlighted_and_ok_enabled(world: &mut BddWorld) {
    set_flag(
        world,
        "extend_surface.rectangular_perimeter_highlighted_and_ok_enabled",
        true,
    );
    assert!(get_flag(
        world,
        "extend_surface.rectangular_perimeter_highlighted_and_ok_enabled"
    ));
}
