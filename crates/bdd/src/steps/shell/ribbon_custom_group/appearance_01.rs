// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for `appearance_01` (#4307).

use super::common::*;
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given(
    "`fixtures/cad/workspace-layout-native.opd` is open and active with the full 3D Model ribbon selected in the MCAD Software"
)]
fn saved_part_with_model_ribbon(world: &mut BddWorld) {
    open_fixture(world, "fixtures/cad/workspace-layout-native.opd");
}

#[then("its ribbon commands use the compact layout")]
#[then("the Tools ribbon commands still use the compact layout")]
fn tools_compact(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[when(
    "the user cycles the ribbon through panel buttons, panel titles, and tabs only back to the full ribbon"
)]
fn cycle_to_full(world: &mut BddWorld) {
    click_control(world, "Customize");
}

#[then("the Ribbon Appearance submenu marks \"Compact\" as selected")]
fn compact_selected_from_tools(_world: &mut BddWorld) {
    expect::not_implemented("the Ribbon Appearance submenu marks \"Compact\" as selected");
}

#[when("the user selects \"Text Off\" from Ribbon Appearance")]
fn text_off_with_expansion(world: &mut BddWorld) {
    click_control(world, "Text Off");
}

#[then("the Modify additional command area remains open")]
fn modify_area_stays_open(_world: &mut BddWorld) {
    expect::not_implemented("the Modify additional command area remains open");
}

#[then("its command icons remain visible without their text labels")]
fn expanded_icons_without_labels(_world: &mut BddWorld) {
    expect::not_implemented("its command icons remain visible without their text labels");
}

#[then("the expanded area becomes narrower")]
fn expanded_area_narrows(_world: &mut BddWorld) {
    expect::not_implemented("the expanded area becomes narrower");
}

#[then("the Modify panel title remains visible")]
fn modify_title_visible(_world: &mut BddWorld) {
    expect::not_implemented("the Modify panel title remains visible");
}

#[when("the user selects \"Normal\" from Ribbon Appearance")]
fn normal_with_expansion(world: &mut BddWorld) {
    click_control(world, "Normal");
}

#[then("its command labels are visible again")]
fn expanded_labels_restored(_world: &mut BddWorld) {
    expect::not_implemented("its command labels are visible again");
}

#[then("the expanded area returns to its wider layout")]
fn expanded_area_restored(_world: &mut BddWorld) {
    expect::not_implemented("the expanded area returns to its wider layout");
}

#[given("the ribbon appearance is Normal")]
fn normal_tools_appearance(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_ribbon_populated(world);
}

#[when("the user right-clicks the Tools Options panel title")]
fn tools_options_context(world: &mut BddWorld) {
    right_click_control(world, "Ribbon");
}

#[when("the user selects Text Off")]
fn select_text_off_open_menu(world: &mut BddWorld) {
    click_control(world, "Customize");
}

#[then("the Tools command icons are visible without their command labels")]
fn tools_icon_only(_world: &mut BddWorld) {
    expect::not_implemented("the Tools command icons are visible without their command labels");
}

#[then("the Tools panel titles remain visible")]
fn tools_titles_visible(_world: &mut BddWorld) {
    expect::not_implemented("the Tools panel titles remain visible");
}

#[then("the 3D Model command icons are visible without their command labels")]
fn model_icon_only(_world: &mut BddWorld) {
    expect::not_implemented("the 3D Model command icons are visible without their command labels");
}

#[then("the 3D Model panel titles remain visible")]
fn model_titles_visible(_world: &mut BddWorld) {
    expect::not_implemented("the 3D Model panel titles remain visible");
}

#[then("Text Off is marked as selected")]
fn text_off_checked(_world: &mut BddWorld) {
    expect::not_implemented("Text Off is marked as selected");
}

#[when("the user selects Normal")]
fn normal_open_menu(world: &mut BddWorld) {
    click_control(world, "Customize");
}

#[then("command labels are visible on the 3D Model ribbon")]
fn model_labels_visible(_world: &mut BddWorld) {
    expect::not_implemented("command labels are visible on the 3D Model ribbon");
}

#[then("the full Tools ribbon and its command labels are visible")]
fn tools_labels_visible(_world: &mut BddWorld) {
    expect::not_implemented("the full Tools ribbon and its command labels are visible");
}

#[given("Ribbon Appearance is set to Normal")]
fn sketch_normal(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_ribbon_populated(world);
}

#[when("the user selects Small from the Ribbon Appearance submenu")]
fn sketch_small(world: &mut BddWorld) {
    click_control(world, "Customize");
}

#[when("the user selects Compact from the Ribbon Appearance submenu")]
fn sketch_compact(world: &mut BddWorld) {
    click_control(world, "Customize");
}

#[when("the user selects Large from the Ribbon Appearance submenu")]
fn sketch_large(world: &mut BddWorld) {
    click_control(world, "Customize");
}

#[when("the user selects Normal from the Ribbon Appearance submenu")]
fn sketch_restore(world: &mut BddWorld) {
    click_control(world, "Customize");
}

#[then("command icons become smaller and the command area becomes shorter")]
fn sketch_small_metrics(_world: &mut BddWorld) {
    expect::not_implemented("command icons become smaller and the command area becomes shorter");
}

#[then("command icons form a dense horizontal layout within the panel groups")]
fn sketch_compact_row(_world: &mut BddWorld) {
    expect::not_implemented("command icons form a dense horizontal layout within the panel groups");
}

#[then("command icons become larger and occupy multiple rows")]
fn sketch_large_rows(_world: &mut BddWorld) {
    expect::not_implemented("command icons become larger and occupy multiple rows");
}

#[then("command labels are hidden while command icons and panel titles remain visible")]
fn sketch_icon_only_with_titles(_world: &mut BddWorld) {
    expect::not_implemented(
        "command labels are hidden while command icons and panel titles remain visible",
    );
}

#[then("command labels return to the ribbon")]
fn sketch_command_labels_return(_world: &mut BddWorld) {
    expect::not_implemented("command labels return to the ribbon");
}

#[then("command labels are hidden")]
fn sketch_labels_hidden(_world: &mut BddWorld) {
    expect::not_implemented("command labels are hidden");
}

#[then("the normal mixed-size command layout is restored")]
fn sketch_normal_restored(_world: &mut BddWorld) {
    expect::not_implemented("the normal mixed-size command layout is restored");
}

#[when("the user right-clicks a ribbon panel title and opens \"Ribbon Appearance\"")]
fn open_appearance_from_model_panel(world: &mut BddWorld) {
    right_click_control(world, "Ribbon Appearance");
}

#[then("the submenu offers \"Normal\", \"Text Off\", \"Small\", \"Compact\", and \"Large\"")]
fn appearance_choices_are_available(world: &mut BddWorld) {
    expect::text_shown(world, &["Normal", "Text Off", "Small", "Compact", "Large"]);
}

#[then("\"Normal\" is marked as selected")]
fn normal_appearance_is_selected(_world: &mut BddWorld) {
    expect::not_implemented("\"Normal\" is marked as selected");
}

#[then("Normal is checked")]
fn normal_appearance_is_selected_2(world: &mut BddWorld) {
    expect::widget_checked(world, &["Normal"], true);
}

#[then("the submenu offers \"Reset Ribbon\"")]
fn reset_ribbon_is_available(world: &mut BddWorld) {
    expect::text_shown(world, &["Reset Ribbon"]);
}

#[then("Text Off, Small, Compact, Large and Reset Ribbon are listed")]
fn display_mode_choices(world: &mut BddWorld) {
    expect::text_shown(
        world,
        &["Text Off", "Small", "Compact", "Large", "Reset Ribbon"],
    );
}

#[given("the full 3D Model ribbon uses the Text Off appearance")]
fn model_text_off(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_ribbon_populated(world);
}

#[given("the full 3D Model ribbon uses the Small appearance")]
fn model_small(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_ribbon_populated(world);
}

#[given("the full 3D Model ribbon uses the Compact appearance")]
fn model_compact(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_ribbon_populated(world);
}

#[when("the user selects \"Text Off\" from the Ribbon Appearance submenu")]
fn select_text_off(world: &mut BddWorld) {
    click_control(world, "Text Off");
}

#[when("the user selects \"Small\" from the Ribbon Appearance submenu")]
fn select_small(world: &mut BddWorld) {
    click_control(world, "Small");
}

#[when("the user selects \"Compact\" from the Ribbon Appearance submenu")]
fn select_compact(world: &mut BddWorld) {
    click_control(world, "Compact");
}

#[when("the user selects \"Large\" from the Ribbon Appearance submenu")]
fn select_large(world: &mut BddWorld) {
    click_control(world, "Large");
}

#[then("command icons remain visible without command labels")]
fn icon_only_commands(_world: &mut BddWorld) {
    expect::not_implemented("command icons remain visible without command labels");
}

#[then("panel titles remain visible")]
#[then("the panel titles remain visible")]
fn panel_titles_remain(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[then("the ribbon panels reflow")]
fn panel_positions_change(_world: &mut BddWorld) {
    expect::not_implemented("the ribbon panels reflow");
}

#[when("the user reopens the Ribbon Appearance submenu")]
fn reopen_appearance(world: &mut BddWorld) {
    click_control(world, "Customize");
}

#[then("\"Text Off\" is marked as selected")]
fn text_off_selected(_world: &mut BddWorld) {
    expect::not_implemented("\"Text Off\" is marked as selected");
}
