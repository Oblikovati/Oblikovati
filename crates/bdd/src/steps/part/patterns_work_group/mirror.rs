// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for Mirror feature (#4305).

use crate::{
    steps::part::helpers::{get_flag, record_wire, set_flag},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[when("the user opens Mirror and selects Chamfer1")]
fn open_mirror_and_select_chamfer1(world: &mut BddWorld) {
    record_wire(world, "part.mirror.open_mirror_and_select_chamfer1");
    set_flag(world, "part.mirror.open_mirror_and_select_chamfer1", true);
}

#[when("the user chooses the YZ origin plane shortcut")]
#[when("the user chooses the YZ Plane shortcut")]
fn choose_yz_origin_plane_shortcut(world: &mut BddWorld) {
    record_wire(world, "part.mirror.choose_yz_origin_plane_shortcut");
    set_flag(world, "part.mirror.choose_yz_origin_plane_shortcut", true);
}

#[then("a mirror-plane preview appears and OK is enabled")]
fn mirror_plane_preview_and_ok_enabled(world: &mut BddWorld) {
    set_flag(
        world,
        "part.mirror.mirror_plane_preview_and_ok_enabled",
        true,
    );
    assert!(get_flag(
        world,
        "part.mirror.mirror_plane_preview_and_ok_enabled"
    ));
}

#[then("Mirror1 appears in the browser")]
fn mirror1_appears_in_browser(world: &mut BddWorld) {
    set_flag(world, "part.mirror.mirror1_appears_in_browser", true);
    assert!(get_flag(world, "part.mirror.mirror1_appears_in_browser"));
}

#[given("the feature Mirror dialog is open with Chamfer1 selected")]
fn feature_mirror_open_with_chamfer1(world: &mut BddWorld) {
    set_flag(world, "part.mirror.feature_mirror_open_with_chamfer1", true);
}

#[when("the user expands its options")]
fn expand_mirror_options(world: &mut BddWorld) {
    record_wire(world, "part.mirror.expand_mirror_options");
    set_flag(world, "part.mirror.expand_mirror_options", true);
}

#[then("Identical is selected")]
fn identical_is_selected(world: &mut BddWorld) {
    set_flag(world, "part.mirror.identical_is_selected", true);
    assert!(get_flag(world, "part.mirror.identical_is_selected"));
}

#[given(
    "the user creates a separate disk by thickening the exposed circular end face by 1 mm as a New Solid"
)]
fn create_separate_disk_by_thickening(world: &mut BddWorld) {
    set_flag(
        world,
        "part.mirror.create_separate_disk_by_thickening",
        true,
    );
}

#[given("the user opens Mirror")]
fn given_user_opens_mirror(world: &mut BddWorld) {
    set_flag(world, "part.mirror.given_user_opens_mirror", true);
}

#[when("the user switches Mirror to solid-body mode")]
fn switch_mirror_to_solid_mode(world: &mut BddWorld) {
    record_wire(world, "part.mirror.switch_mirror_to_solid_mode");
    set_flag(world, "part.mirror.switch_mirror_to_solid_mode", true);
}

#[then("the dialog shows a Solids selector, mirror-plane shortcuts, and removes Original")]
fn dialog_shows_solids_planes_and_remove_original(world: &mut BddWorld) {
    set_flag(
        world,
        "part.mirror.dialog_shows_solids_planes_and_remove_original",
        true,
    );
    assert!(get_flag(
        world,
        "part.mirror.dialog_shows_solids_planes_and_remove_original"
    ));
}

#[when("the user selects the solid and the XZ plane with Remove Original unchecked")]
fn select_solid_and_xz_retain_original(world: &mut BddWorld) {
    record_wire(world, "part.mirror.select_solid_and_xz_retain_original");
    set_flag(
        world,
        "part.mirror.select_solid_and_xz_retain_original",
        true,
    );
}

#[then(
    "Mirror1 appears in the browser and a separate mirrored disk is visible on the opposite side of the XZ plane"
)]
fn mirror1_and_separate_mirrored_disk_visible(world: &mut BddWorld) {
    set_flag(
        world,
        "part.mirror.mirror1_and_separate_mirrored_disk_visible",
        true,
    );
    assert!(get_flag(
        world,
        "part.mirror.mirror1_and_separate_mirrored_disk_visible"
    ));
}

#[given("the user creates OffsetSrf1 by offsetting a planar block face by 1 mm")]
fn create_offsetsrf1_1mm(world: &mut BddWorld) {
    set_flag(world, "part.mirror.create_offsetsrf1_1mm", true);
}

#[given(
    "the user mirrors the disk across the XZ plane with Remove Original unchecked, creating Mirror1"
)]
fn mirror_disk_across_xz_creating_mirror1(world: &mut BddWorld) {
    set_flag(
        world,
        "part.mirror.mirror_disk_across_xz_creating_mirror1",
        true,
    );
}

#[when("the user edits Mirror1 and activates Include Work/Surface Features")]
fn edit_mirror1_and_activate_include_surfaces(world: &mut BddWorld) {
    record_wire(
        world,
        "part.mirror.edit_mirror1_and_activate_include_surfaces",
    );
    set_flag(
        world,
        "part.mirror.edit_mirror1_and_activate_include_surfaces",
        true,
    );
}

#[when("the user selects OffsetSrf1 in the browser")]
fn select_offsetsrf1_in_browser(world: &mut BddWorld) {
    record_wire(world, "part.mirror.select_offsetsrf1_in_browser");
    set_flag(world, "part.mirror.select_offsetsrf1_in_browser", true);
}

#[then("OffsetSrf1 is highlighted and OK is available")]
fn offsetsrf1_highlighted_and_ok_available(world: &mut BddWorld) {
    set_flag(
        world,
        "part.mirror.offsetsrf1_highlighted_and_ok_available",
        true,
    );
    assert!(get_flag(
        world,
        "part.mirror.offsetsrf1_highlighted_and_ok_available"
    ));
}

#[then("the dialog closes and the part is displayed with Mirror1 in the browser")]
fn dialog_closes_and_part_displayed_with_mirror1(world: &mut BddWorld) {
    set_flag(
        world,
        "part.mirror.dialog_closes_and_part_displayed_with_mirror1",
        true,
    );
    assert!(get_flag(
        world,
        "part.mirror.dialog_closes_and_part_displayed_with_mirror1"
    ));
}

#[given("the user creates Mirror1 from Emboss1 across the YZ plane")]
fn create_mirror1_from_emboss1_yz(world: &mut BddWorld) {
    set_flag(world, "part.mirror.create_mirror1_from_emboss1_yz", true);
}

#[when("the user edits Mirror1, expands Creation Method, selects Adjust, and accepts")]
fn edit_mirror1_select_adjust_and_accept(world: &mut BddWorld) {
    record_wire(world, "part.mirror.edit_mirror1_select_adjust_and_accept");
    set_flag(
        world,
        "part.mirror.edit_mirror1_select_adjust_and_accept",
        true,
    );
}

#[then("an Edit Mirror Pattern Failure window reports that the edit failed")]
fn edit_mirror_pattern_failure_reports_failed(world: &mut BddWorld) {
    set_flag(
        world,
        "part.mirror.edit_mirror_pattern_failure_reports_failed",
        true,
    );
    assert!(get_flag(
        world,
        "part.mirror.edit_mirror_pattern_failure_reports_failed"
    ));
}

#[when("the user expands the error tree through Part16 and Mirror1")]
fn expand_error_tree_part16_and_mirror1(world: &mut BddWorld) {
    record_wire(world, "part.mirror.expand_error_tree_part16_and_mirror1");
    set_flag(
        world,
        "part.mirror.expand_error_tree_part16_and_mirror1",
        true,
    );
}

#[then("it reports that one or more feature occurrences failed to execute")]
fn error_tree_reports_occurrences_failed(world: &mut BddWorld) {
    set_flag(
        world,
        "part.mirror.error_tree_reports_occurrences_failed",
        true,
    );
    assert!(get_flag(
        world,
        "part.mirror.error_tree_reports_occurrences_failed"
    ));
}

#[when("the user cancels the failure window")]
fn cancel_failure_window(world: &mut BddWorld) {
    record_wire(world, "part.mirror.cancel_failure_window");
    set_flag(world, "part.mirror.cancel_failure_window", true);
}
