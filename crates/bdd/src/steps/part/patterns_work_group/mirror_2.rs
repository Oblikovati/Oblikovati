// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for Mirror (part 2: plane editing, mode switching) (#4305).

use crate::steps::{
    expect,
    part::{
        panel,
        patterns_work_group::{
            mirror::{
                PANEL, PLANE, choose_yz_origin_plane_shortcut, mirror1_appears_in_browser,
                open_mirror_and_select_chamfer1,
            },
            pattern_panel,
        },
        preview_view,
    },
};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[then("the MCAD Software returns to the part display")]
fn returns_to_part_display(world: &mut BddWorld) {
    expect::dialog_open(world, false);
}

#[given("the user creates Mirror1 from Chamfer1 across the YZ origin plane")]
fn create_mirror1_from_chamfer1_yz(world: &mut BddWorld) {
    open_mirror_and_select_chamfer1(world);
    choose_yz_origin_plane_shortcut(world);
    panel::accept(world, PANEL.title);
    mirror1_appears_in_browser(world);
}

#[given("Mirror1 is open and its YZ Plane is highlighted")]
fn mirror1_open_with_yz_highlighted(world: &mut BddWorld) {
    panel::reopen(world, "Mirror1", PANEL.title);
    panel::field_holds(world, PLANE, "1/1");
}

#[when("the user chooses the XZ Plane shortcut")]
fn choose_xz_plane_shortcut(world: &mut BddWorld) {
    world.part.last_preview = Some(preview_view::shown_on_a_side(world).numbers());
    panel::clear(world, PLANE);
    panel::pick_row(world, PLANE, "XZ Plane");
}

#[then("the plane highlight and mirror preview change")]
fn plane_highlight_and_preview_change(world: &mut BddWorld) {
    panel::field_holds(world, PLANE, "1/1");
    let before = world.part.last_preview.expect("the preview before");
    preview_view::wait_until(world, "a preview at another place", |now| {
        now.numbers() != before
    });
    // The new place can be on a side that this view does not show.
    preview_view::shown_on_a_side(world);
}

#[when("the user accepts and reopens Mirror1")]
fn accept_and_reopen_mirror1(world: &mut BddWorld) {
    PANEL.accept_and_reopen(world, "Mirror1");
}

#[then("XZ Plane is highlighted and its plane preview is displayed")]
fn xz_highlighted_and_preview_displayed(world: &mut BddWorld) {
    panel::field_holds(world, PLANE, "1/1");
    preview_view::shown_on_a_side(world);
}

#[given("a new Mirror dialog is open in feature mode with no selections")]
fn new_mirror_dialog_open_no_selections(world: &mut BddWorld) {
    panel::open(world, PANEL.command, PANEL.title);
    panel::press(world, "Features", "radio button");
    // The panel takes the only solid of the part when it opens.
    panel::make_empty(world, pattern_panel::SOURCES);
    expect::widget_enabled(world, &["OK"], false);
}

#[then("the plane is highlighted and OK remains disabled")]
#[then("the plane remains highlighted and OK is disabled")]
fn plane_highlighted_and_ok_disabled(world: &mut BddWorld) {
    panel::field_holds(world, PLANE, "1/1");
    expect::widget_enabled(world, &["OK"], false);
}

#[when("the user selects Chamfer1")]
fn select_chamfer1_in_browser(world: &mut BddWorld) {
    panel::pick_row(world, pattern_panel::SOURCES, "Chamfer1");
}

#[when("the user switches to solid-body mode and then back to feature mode")]
fn switch_solid_and_back_to_feature_mode(world: &mut BddWorld) {
    panel::press(world, "Solid", "radio button");
    panel::press(world, "Features", "radio button");
}
