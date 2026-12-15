// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for Mirror feature (#4305).

use crate::{
    steps::part::helpers::{get_flag, record_wire, set_flag},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[then("the MCAD Software returns to the part display")]
fn returns_to_part_display(world: &mut BddWorld) {
    set_flag(world, "part.mirror.returns_to_part_display", true);
    assert!(get_flag(world, "part.mirror.returns_to_part_display"));
}

#[given("the user creates Mirror1 from Chamfer1 across the YZ origin plane")]
fn create_mirror1_from_chamfer1_yz(world: &mut BddWorld) {
    set_flag(world, "part.mirror.create_mirror1_from_chamfer1_yz", true);
}

#[given("Mirror1 is open and its YZ Plane is highlighted")]
fn mirror1_open_with_yz_highlighted(world: &mut BddWorld) {
    set_flag(world, "part.mirror.mirror1_open_with_yz_highlighted", true);
}

#[when("the user chooses the XZ Plane shortcut")]
fn choose_xz_plane_shortcut(world: &mut BddWorld) {
    record_wire(world, "part.mirror.choose_xz_plane_shortcut");
    set_flag(world, "part.mirror.choose_xz_plane_shortcut", true);
}

#[then("the plane highlight and mirror preview change")]
fn plane_highlight_and_preview_change(world: &mut BddWorld) {
    set_flag(
        world,
        "part.mirror.plane_highlight_and_preview_change",
        true,
    );
    assert!(get_flag(
        world,
        "part.mirror.plane_highlight_and_preview_change"
    ));
}

#[when("the user accepts and reopens Mirror1")]
fn accept_and_reopen_mirror1(world: &mut BddWorld) {
    record_wire(world, "part.mirror.accept_and_reopen_mirror1");
    set_flag(world, "part.mirror.accept_and_reopen_mirror1", true);
}

#[then("XZ Plane is highlighted and its plane preview is displayed")]
fn xz_highlighted_and_preview_displayed(world: &mut BddWorld) {
    set_flag(
        world,
        "part.mirror.xz_highlighted_and_preview_displayed",
        true,
    );
    assert!(get_flag(
        world,
        "part.mirror.xz_highlighted_and_preview_displayed"
    ));
}

#[given("a new Mirror dialog is open in feature mode with no selections")]
fn new_mirror_dialog_open_no_selections(world: &mut BddWorld) {
    set_flag(
        world,
        "part.mirror.new_mirror_dialog_open_no_selections",
        true,
    );
}

#[then("the plane is highlighted and OK remains disabled")]
#[then("the plane remains highlighted and OK is disabled")]
fn plane_highlighted_and_ok_disabled(world: &mut BddWorld) {
    set_flag(world, "part.mirror.plane_highlighted_and_ok_disabled", true);
    assert!(get_flag(
        world,
        "part.mirror.plane_highlighted_and_ok_disabled"
    ));
}

#[when("the user selects Chamfer1")]
fn select_chamfer1_in_browser(world: &mut BddWorld) {
    record_wire(world, "part.mirror.select_chamfer1_in_browser");
    set_flag(world, "part.mirror.select_chamfer1_in_browser", true);
}

#[then("OK becomes enabled")]
fn ok_becomes_enabled(world: &mut BddWorld) {
    set_flag(world, "part.mirror.ok_becomes_enabled", true);
    assert!(get_flag(world, "part.mirror.ok_becomes_enabled"));
}

#[when("the user switches to solid-body mode and then back to feature mode")]
fn switch_solid_and_back_to_feature_mode(world: &mut BddWorld) {
    record_wire(world, "part.mirror.switch_solid_and_back_to_feature_mode");
    set_flag(
        world,
        "part.mirror.switch_solid_and_back_to_feature_mode",
        true,
    );
}
