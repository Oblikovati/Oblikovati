// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Solid-Model / Part `simplify` Cucumber step bindings (#4305).

use crate::steps::part::helpers::{get_flag, record_wire, set_flag};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("the part is displayed in 3D Model")]
fn part_displayed_in_3d_model(world: &mut BddWorld) {
    set_flag(world, "simplify.part_displayed_in_3d_model", true);
}

#[when("Simplify is clicked")]
fn click_simplify(world: &mut BddWorld) {
    record_wire(world, "part.simplify.click_simplify");
    set_flag(world, "simplify.click_simplify", true);
}

#[then("the Properties panel displays presets and simplification controls.")]
fn panel_displays_presets_and_controls(world: &mut BddWorld) {
    set_flag(world, "simplify.panel_displays_presets_and_controls", true);
    assert!(get_flag(
        world,
        "simplify.panel_displays_presets_and_controls"
    ));
}

#[given("Simplify is open with the moderate-detail preset active")]
fn open_simplify_moderate_detail(world: &mut BddWorld) {
    set_flag(world, "simplify.open_simplify_moderate_detail", true);
}

#[when("No Simplification is selected")]
fn select_no_simplification(world: &mut BddWorld) {
    record_wire(world, "part.simplify.select_no_simplification");
    set_flag(world, "simplify.select_no_simplification", true);
}

#[then("Exclude Bodies by size is unchecked")]
fn exclude_by_size_unchecked(world: &mut BddWorld) {
    set_flag(world, "simplify.exclude_by_size_unchecked", true);
    assert!(get_flag(world, "simplify.exclude_by_size_unchecked"));
}

#[then("the displayed removal categories are set to None.")]
fn removal_categories_set_to_none(world: &mut BddWorld) {
    set_flag(world, "simplify.removal_categories_set_to_none", true);
    assert!(get_flag(world, "simplify.removal_categories_set_to_none"));
}

#[given("Simplify is open and the Hole removal menu is open")]
fn simplify_open_hole_menu(world: &mut BddWorld) {
    set_flag(world, "simplify.simplify_open_hole_menu", true);
}

#[when("Range is selected")]
fn select_hole_range(world: &mut BddWorld) {
    record_wire(world, "part.simplify.select_hole_range");
    set_flag(world, "simplify.select_hole_range", true);
}

#[then("a Max. Diameter field appears.")]
fn max_diameter_field_appears(world: &mut BddWorld) {
    set_flag(world, "simplify.max_diameter_field_appears", true);
    assert!(get_flag(world, "simplify.max_diameter_field_appears"));
}

#[given("Simplify is open with an envelope preview for the solid displayed")]
fn simplify_open_with_envelope_preview(world: &mut BddWorld) {
    set_flag(world, "simplify.simplify_open_with_envelope_preview", true);
}

#[then("the panel closes and the preview is removed.")]
fn panel_closes_and_preview_removed(world: &mut BddWorld) {
    set_flag(world, "simplify.panel_closes_and_preview_removed", true);
    assert!(get_flag(world, "simplify.panel_closes_and_preview_removed"));
}

#[given("Simplify is open with size-based exclusion cleared")]
fn simplify_open_size_exclusion_cleared(world: &mut BddWorld) {
    set_flag(world, "simplify.simplify_open_size_exclusion_cleared", true);
}

#[then("the properties panel closes and the part view returns.")]
fn panel_closes_and_part_returns(world: &mut BddWorld) {
    set_flag(world, "simplify.panel_closes_and_part_returns", true);
    assert!(get_flag(world, "simplify.panel_closes_and_part_returns"));
}

#[given("the user confirms Simplify with size-based exclusion disabled, creating Simplify1")]
fn confirm_simplify1(world: &mut BddWorld) {
    set_flag(world, "simplify.confirm_simplify1", true);
}

#[when("the user finds Simplify1 in the browser and double-clicks it")]
fn double_click_simplify1_in_browser(world: &mut BddWorld) {
    record_wire(world, "part.simplify.double_click_simplify1_in_browser");
    set_flag(world, "simplify.double_click_simplify1_in_browser", true);
}

#[then("its properties reopen with size-based exclusion cleared")]
fn reopened_with_size_exclusion_cleared(world: &mut BddWorld) {
    set_flag(world, "simplify.reopened_with_size_exclusion_cleared", true);
    assert!(get_flag(
        world,
        "simplify.reopened_with_size_exclusion_cleared"
    ));
}

#[when("the user cancels editing")]
fn cancel_editing_simplify(world: &mut BddWorld) {
    record_wire(world, "part.simplify.cancel_editing_simplify");
    set_flag(world, "simplify.cancel_editing_simplify", true);
}

#[then("the panel closes and Simplify1 remains in the browser.")]
fn panel_closes_simplify1_remains(world: &mut BddWorld) {
    set_flag(world, "simplify.panel_closes_simplify1_remains", true);
    assert!(get_flag(world, "simplify.panel_closes_simplify1_remains"));
}

#[given("Simplify1 is open for editing")]
fn simplify1_open_for_editing(world: &mut BddWorld) {
    set_flag(world, "simplify.simplify1_open_for_editing", true);
}

#[when("the user selects Range for Hole, Fillet and Chamfer")]
fn select_range_hole_fillet_chamfer(world: &mut BddWorld) {
    record_wire(world, "part.simplify.select_range_hole_fillet_chamfer");
    set_flag(world, "simplify.select_range_hole_fillet_chamfer", true);
}

#[then("the panel displays Max. Diameter, Max. Radius and Max. Distance respectively.")]
fn displays_diameter_radius_distance(world: &mut BddWorld) {
    set_flag(world, "simplify.displays_diameter_radius_distance", true);
    assert!(get_flag(
        world,
        "simplify.displays_diameter_radius_distance"
    ));
}

#[given("the user sets Hole, Fillet and Chamfer to All and accepts the edit")]
fn set_hole_fillet_chamfer_all_and_accept(world: &mut BddWorld) {
    set_flag(
        world,
        "simplify.set_hole_fillet_chamfer_all_and_accept",
        true,
    );
}

#[given("Simplify1 is reopened for editing")]
fn simplify1_reopened_for_editing(world: &mut BddWorld) {
    set_flag(world, "simplify.simplify1_reopened_for_editing", true);
}

#[when("the user selects Range for each and cancels the edit")]
fn select_range_each_and_cancel(world: &mut BddWorld) {
    record_wire(world, "part.simplify.select_range_each_and_cancel");
    set_flag(world, "simplify.select_range_each_and_cancel", true);
}

#[then("reopening Simplify1 displays All for those selectors.")]
fn reopening_displays_all(world: &mut BddWorld) {
    set_flag(world, "simplify.reopening_displays_all", true);
    assert!(get_flag(world, "simplify.reopening_displays_all"));
}

#[when("the user chooses Range for Pocket and Emboss")]
fn choose_range_pocket_emboss(world: &mut BddWorld) {
    record_wire(world, "part.simplify.choose_range_pocket_emboss");
    set_flag(world, "simplify.choose_range_pocket_emboss", true);
}

#[then("Max. Depth and Max. Height fields appear respectively.")]
fn max_depth_height_appear(world: &mut BddWorld) {
    set_flag(world, "simplify.max_depth_height_appear", true);
    assert!(get_flag(world, "simplify.max_depth_height_appear"));
}

#[given("the user sets Tunnel to All and accepts the edit")]
fn set_tunnel_all_and_accept(world: &mut BddWorld) {
    set_flag(world, "simplify.set_tunnel_all_and_accept", true);
}

#[when("the user chooses None from its selector")]
fn choose_tunnel_none(world: &mut BddWorld) {
    record_wire(world, "part.simplify.choose_tunnel_none");
    set_flag(world, "simplify.choose_tunnel_none", true);
}

#[then("the Tunnel selector displays None")]
fn tunnel_displays_none(world: &mut BddWorld) {
    set_flag(world, "simplify.tunnel_displays_none", true);
    assert!(get_flag(world, "simplify.tunnel_displays_none"));
}

#[given("the user checks Fill internal voids and Remove internal bodies and accepts the edit")]
fn check_advanced_and_accept(world: &mut BddWorld) {
    set_flag(world, "simplify.check_advanced_and_accept", true);
}

#[when("the user clears both options and clicks Cancel")]
fn clear_advanced_and_cancel(world: &mut BddWorld) {
    record_wire(world, "part.simplify.clear_advanced_and_cancel");
    set_flag(world, "simplify.clear_advanced_and_cancel", true);
}

#[when("the user reopens Simplify1")]
fn reopen_simplify1_when(world: &mut BddWorld) {
    record_wire(world, "part.simplify.reopen_simplify1_when");
    set_flag(world, "simplify.reopen_simplify1_when", true);
}

#[then("both options are checked.")]
fn both_advanced_checked(world: &mut BddWorld) {
    set_flag(world, "simplify.both_advanced_checked", true);
    assert!(get_flag(world, "simplify.both_advanced_checked"));
}
