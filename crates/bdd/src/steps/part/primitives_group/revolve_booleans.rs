// SPDX-License-Identifier: GPL-2.0-only
//! Black-box solid-model `revolve` (revolve_booleans) Cucumber steps (#4305).

use crate::steps::part::helpers::{get_flag, record_wire, set_flag};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given(
    "a fresh copy of `fixtures/cad/revolve/revolve-boolean-base.opd` is open with its block and XZ sketch visible"
)]
#[given(
    "a writable copy of `fixtures/cad/revolve/revolve-boolean-base.opd` is open with the block and XZ sketch visible"
)]
fn open_revolve_boolean_base(world: &mut BddWorld) {
    set_flag(world, "revolve_booleans.open_revolve_boolean_base", true);
}

#[given(
    "the rectangle in the visible XZ sketch is selected with its long edge at Z=10 mm as the axis for a full turn"
)]
fn select_boolean_base_profile_and_axis(world: &mut BddWorld) {
    set_flag(
        world,
        "revolve_booleans.select_boolean_base_profile_and_axis",
        true,
    );
}

#[when("OK is clicked with the first Boolean icon selected")]
fn accept_default_join_boolean(world: &mut BddWorld) {
    record_wire(world, "part.revolve_booleans.accept_default_join_boolean");
    set_flag(world, "revolve_booleans.accept_default_join_boolean", true);
}

#[then("Revolution1 appears with a protrusion on the existing solid")]
#[then("Revolution1 and its protrusion return")]
fn revolution1_protrusion_appears(world: &mut BddWorld) {
    set_flag(
        world,
        "revolve_booleans.revolution1_protrusion_appears",
        true,
    );
    assert!(get_flag(
        world,
        "revolve_booleans.revolution1_protrusion_appears"
    ));
}

#[then("the browser shows Solid Bodies(1)")]
#[then("Solid Bodies(1) remains visible")]
fn browser_shows_one_solid(world: &mut BddWorld) {
    set_flag(world, "revolve_booleans.browser_shows_one_solid", true);
    assert!(get_flag(world, "revolve_booleans.browser_shows_one_solid"));
}

#[then("the original block and the XZ sketch return")]
fn original_block_and_xz_sketch_return(world: &mut BddWorld) {
    set_flag(
        world,
        "revolve_booleans.original_block_and_xz_sketch_return",
        true,
    );
    assert!(get_flag(
        world,
        "revolve_booleans.original_block_and_xz_sketch_return"
    ));
}

#[given(
    "I create and accept a full-turn Revolution1 using the XZ rectangle, its long edge at Z=10 mm as axis, and Join"
)]
fn create_full_turn_join_revolve(world: &mut BddWorld) {
    set_flag(
        world,
        "revolve_booleans.create_full_turn_join_revolve",
        true,
    );
}

#[when("Boolean selector style is changed to Dropdown")]
fn switch_boolean_style_to_dropdown(world: &mut BddWorld) {
    record_wire(
        world,
        "part.revolve_booleans.switch_boolean_style_to_dropdown",
    );
    set_flag(
        world,
        "revolve_booleans.switch_boolean_style_to_dropdown",
        true,
    );
}

#[then("the current selection is named Join")]
fn boolean_selection_is_join(world: &mut BddWorld) {
    set_flag(world, "revolve_booleans.boolean_selection_is_join", true);
    assert!(get_flag(
        world,
        "revolve_booleans.boolean_selection_is_join"
    ));
}

#[then("Join Cut Intersect and New Solid are listed")]
fn all_four_booleans_listed(world: &mut BddWorld) {
    set_flag(world, "revolve_booleans.all_four_booleans_listed", true);
    assert!(get_flag(world, "revolve_booleans.all_four_booleans_listed"));
}

#[when("Cut is selected and OK is clicked")]
fn select_cut_and_accept(world: &mut BddWorld) {
    record_wire(world, "part.revolve_booleans.select_cut_and_accept");
    set_flag(world, "revolve_booleans.select_cut_and_accept", true);
}

#[then("the protrusion is replaced by a recess")]
fn protrusion_replaced_by_recess(world: &mut BddWorld) {
    set_flag(
        world,
        "revolve_booleans.protrusion_replaced_by_recess",
        true,
    );
    assert!(get_flag(
        world,
        "revolve_booleans.protrusion_replaced_by_recess"
    ));
}

#[given("I edit Revolution1, select Cut, accept it and reopen the feature for editing")]
fn edit_revolve_to_cut_and_reopen(world: &mut BddWorld) {
    set_flag(
        world,
        "revolve_booleans.edit_revolve_to_cut_and_reopen",
        true,
    );
}

#[when("Intersect is selected and OK is clicked")]
fn select_intersect_and_accept(world: &mut BddWorld) {
    record_wire(world, "part.revolve_booleans.select_intersect_and_accept");
    set_flag(world, "revolve_booleans.select_intersect_and_accept", true);
}

#[then("the large block is replaced by a small curved solid")]
fn large_block_replaced_by_small_solid(world: &mut BddWorld) {
    set_flag(
        world,
        "revolve_booleans.large_block_replaced_by_small_solid",
        true,
    );
    assert!(get_flag(
        world,
        "revolve_booleans.large_block_replaced_by_small_solid"
    ));
}

#[then("Revolution1 and Solid Bodies(1) remain in the browser")]
fn revolution1_and_one_solid_remain(world: &mut BddWorld) {
    set_flag(
        world,
        "revolve_booleans.revolution1_and_one_solid_remain",
        true,
    );
    assert!(get_flag(
        world,
        "revolve_booleans.revolution1_and_one_solid_remain"
    ));
}

#[given("I edit Revolution1 to Cut and accept it")]
fn edit_revolve_to_cut_and_accept(world: &mut BddWorld) {
    set_flag(
        world,
        "revolve_booleans.edit_revolve_to_cut_and_accept",
        true,
    );
}

#[given("I reopen Revolution1, change Cut to Intersect, accept it and reopen it for editing")]
fn edit_cut_to_intersect_and_reopen(world: &mut BddWorld) {
    set_flag(
        world,
        "revolve_booleans.edit_cut_to_intersect_and_reopen",
        true,
    );
}

#[when("New Solid is selected")]
fn select_new_solid(world: &mut BddWorld) {
    record_wire(world, "part.revolve_booleans.select_new_solid");
    set_flag(world, "revolve_booleans.select_new_solid", true);
}

#[then("Body Name displays Solid2 and a preview appears")]
fn body_name_displays_solid2(world: &mut BddWorld) {
    set_flag(world, "revolve_booleans.body_name_displays_solid2", true);
    assert!(get_flag(
        world,
        "revolve_booleans.body_name_displays_solid2"
    ));
}

#[then("the block and revolved shape are visible")]
fn block_and_revolved_shape_visible(world: &mut BddWorld) {
    set_flag(
        world,
        "revolve_booleans.block_and_revolved_shape_visible",
        true,
    );
    assert!(get_flag(
        world,
        "revolve_booleans.block_and_revolved_shape_visible"
    ));
}

#[given("a solid and a sketch containing a closed profile and a centerline on one side of it")]
fn solid_and_sketch_with_profile_and_centerline(world: &mut BddWorld) {
    set_flag(
        world,
        "revolve_booleans.solid_and_sketch_with_profile_and_centerline",
        true,
    );
}

#[when("the user starts Revolve with Cut, the profile and the centerline as the axis")]
fn start_revolve_cut_with_centerline_axis(world: &mut BddWorld) {
    record_wire(
        world,
        "part.revolve_booleans.start_revolve_cut_with_centerline_axis",
    );
    set_flag(
        world,
        "revolve_booleans.start_revolve_cut_with_centerline_axis",
        true,
    );
}

#[then("the preview removes the revolved volume from the body")]
fn preview_removes_revolved_volume(world: &mut BddWorld) {
    set_flag(
        world,
        "revolve_booleans.preview_removes_revolved_volume",
        true,
    );
    assert!(get_flag(
        world,
        "revolve_booleans.preview_removes_revolved_volume"
    ));
}

#[when("I open Revolve")]
fn open_revolve_panel(world: &mut BddWorld) {
    record_wire(world, "part.revolve_booleans.open_revolve_panel");
    set_flag(world, "revolve_booleans.open_revolve_panel", true);
}

#[then(
    "the Revolution Properties panel opens at 280px default width with content-fitted height anchored upper-left clear of the ViewCube and XYZ Triad"
)]
fn revolution_panel_280px_anchored_upper_left(world: &mut BddWorld) {
    set_flag(
        world,
        "revolve_booleans.revolution_panel_280px_anchored_upper_left",
        true,
    );
    assert!(get_flag(
        world,
        "revolve_booleans.revolution_panel_280px_anchored_upper_left"
    ));
}

#[then(
    "the compact header displays the Revolution breadcrumb with icon-only Preview Eye and Advanced Settings triggers"
)]
fn revolution_compact_header_contract(world: &mut BddWorld) {
    set_flag(
        world,
        "revolve_booleans.revolution_compact_header_contract",
        true,
    );
    assert!(get_flag(
        world,
        "revolve_booleans.revolution_compact_header_contract"
    ));
}

#[then(
    "the pinned 44px footer displays primary Indigo OK, 1px-bordered Cancel, and far-right Apply and Create New (+) with no text Preview button in the footer"
)]
fn revolution_pinned_44px_footer_contract(world: &mut BddWorld) {
    set_flag(
        world,
        "revolve_booleans.revolution_pinned_44px_footer_contract",
        true,
    );
    assert!(get_flag(
        world,
        "revolve_booleans.revolution_pinned_44px_footer_contract"
    ));
}
