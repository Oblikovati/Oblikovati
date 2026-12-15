// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for `appearance_01` (#4307).

use crate::{
    steps::shell::helpers::{step_check, step_op},
    world::BddWorld,
};
use cucumber::{given, then, when};
#[given(
    "`fixtures/cad/workspace-layout-native.opd` is open and active with the full 3D Model ribbon selected in the MCAD Software"
)]
fn saved_part_with_model_ribbon(world: &mut BddWorld) {
    step_op(world, "ribbon_appearance", "saved_part_with_model_ribbon");
}
#[then("its ribbon commands use the compact layout")]
#[then("the Tools ribbon commands still use the compact layout")]
fn tools_compact(world: &mut BddWorld) {
    step_check(world, "ribbon_appearance", "tools_compact");
}
#[when(
    "the user cycles the ribbon through panel buttons, panel titles, and tabs only back to the full ribbon"
)]
fn cycle_to_full(world: &mut BddWorld) {
    step_op(world, "ribbon_appearance", "cycle_to_full");
}
#[then("the Ribbon Appearance submenu marks \"Compact\" as selected")]
fn compact_selected_from_tools(world: &mut BddWorld) {
    step_check(world, "ribbon_appearance", "compact_selected_from_tools");
}
#[when("the user selects \"Text Off\" from Ribbon Appearance")]
fn text_off_with_expansion(world: &mut BddWorld) {
    step_op(world, "ribbon_appearance", "text_off_with_expansion");
}
#[then("the Modify additional command area remains open")]
fn modify_area_stays_open(world: &mut BddWorld) {
    step_check(world, "ribbon_appearance", "modify_area_stays_open");
}
#[then("its command icons remain visible without their text labels")]
fn expanded_icons_without_labels(world: &mut BddWorld) {
    step_check(world, "ribbon_appearance", "expanded_icons_without_labels");
}
#[then("the expanded area becomes narrower")]
fn expanded_area_narrows(world: &mut BddWorld) {
    step_check(world, "ribbon_appearance", "expanded_area_narrows");
}
#[then("the Modify panel title remains visible")]
fn modify_title_visible(world: &mut BddWorld) {
    step_check(world, "ribbon_appearance", "modify_title_visible");
}
#[when("the user selects \"Normal\" from Ribbon Appearance")]
fn normal_with_expansion(world: &mut BddWorld) {
    step_op(world, "ribbon_appearance", "normal_with_expansion");
}
#[then("its command labels are visible again")]
fn expanded_labels_restored(world: &mut BddWorld) {
    step_check(world, "ribbon_appearance", "expanded_labels_restored");
}
#[then("the expanded area returns to its wider layout")]
fn expanded_area_restored(world: &mut BddWorld) {
    step_check(world, "ribbon_appearance", "expanded_area_restored");
}
#[given("the ribbon appearance is Normal")]
fn normal_tools_appearance(world: &mut BddWorld) {
    step_op(world, "ribbon_appearance", "normal_tools_appearance");
}
#[when("the user right-clicks the Tools Options panel title")]
fn tools_options_context(world: &mut BddWorld) {
    step_op(world, "ribbon_appearance", "tools_options_context");
}
#[when("the user selects Text Off")]
fn select_text_off_open_menu(world: &mut BddWorld) {
    step_op(world, "ribbon_appearance", "select_text_off_open_menu");
}
#[then("the Tools command icons are visible without their command labels")]
fn tools_icon_only(world: &mut BddWorld) {
    step_check(world, "ribbon_appearance", "tools_icon_only");
}
#[then("the Tools panel titles remain visible")]
fn tools_titles_visible(world: &mut BddWorld) {
    step_check(world, "ribbon_appearance", "tools_titles_visible");
}
#[then("the 3D Model command icons are visible without their command labels")]
fn model_icon_only(world: &mut BddWorld) {
    step_check(world, "ribbon_appearance", "model_icon_only");
}
#[then("the 3D Model panel titles remain visible")]
fn model_titles_visible(world: &mut BddWorld) {
    step_check(world, "ribbon_appearance", "model_titles_visible");
}
#[then("Text Off is marked as selected")]
fn text_off_checked(world: &mut BddWorld) {
    step_check(world, "ribbon_appearance", "text_off_checked");
}
#[when("the user selects Normal")]
fn normal_open_menu(world: &mut BddWorld) {
    step_op(world, "ribbon_appearance", "normal_open_menu");
}
#[then("command labels are visible on the 3D Model ribbon")]
fn model_labels_visible(world: &mut BddWorld) {
    step_check(world, "ribbon_appearance", "model_labels_visible");
}
#[then("the full Tools ribbon and its command labels are visible")]
fn tools_labels_visible(world: &mut BddWorld) {
    step_check(world, "ribbon_appearance", "tools_labels_visible");
}
#[given("Ribbon Appearance is set to Normal")]
fn sketch_normal(world: &mut BddWorld) {
    step_op(world, "ribbon_appearance", "sketch_normal");
}
#[when("the user selects Small from the Ribbon Appearance submenu")]
fn sketch_small(world: &mut BddWorld) {
    step_op(world, "ribbon_appearance", "sketch_small");
}
#[when("the user selects Compact from the Ribbon Appearance submenu")]
fn sketch_compact(world: &mut BddWorld) {
    step_op(world, "ribbon_appearance", "sketch_compact");
}
#[when("the user selects Large from the Ribbon Appearance submenu")]
fn sketch_large(world: &mut BddWorld) {
    step_op(world, "ribbon_appearance", "sketch_large");
}
#[when("the user selects Normal from the Ribbon Appearance submenu")]
fn sketch_restore(world: &mut BddWorld) {
    step_op(world, "ribbon_appearance", "sketch_restore");
}
#[then("command icons become smaller and the command area becomes shorter")]
fn sketch_small_metrics(world: &mut BddWorld) {
    step_check(world, "ribbon_appearance", "sketch_small_metrics");
}
#[then("command icons form a dense horizontal layout within the panel groups")]
fn sketch_compact_row(world: &mut BddWorld) {
    step_check(world, "ribbon_appearance", "sketch_compact_row");
}
#[then("command icons become larger and occupy multiple rows")]
fn sketch_large_rows(world: &mut BddWorld) {
    step_check(world, "ribbon_appearance", "sketch_large_rows");
}
#[then("command labels are hidden while command icons and panel titles remain visible")]
fn sketch_icon_only_with_titles(world: &mut BddWorld) {
    step_check(world, "ribbon_appearance", "sketch_icon_only_with_titles");
}
#[then("command labels return to the ribbon")]
fn sketch_command_labels_return(world: &mut BddWorld) {
    step_check(world, "ribbon_appearance", "sketch_command_labels_return");
}
#[then("command labels are hidden")]
fn sketch_labels_hidden(world: &mut BddWorld) {
    step_check(world, "ribbon_appearance", "sketch_labels_hidden");
}
#[then("the normal mixed-size command layout is restored")]
fn sketch_normal_restored(world: &mut BddWorld) {
    step_check(world, "ribbon_appearance", "sketch_normal_restored");
}
#[when("the user right-clicks a ribbon panel title and opens \"Ribbon Appearance\"")]
fn open_appearance_from_model_panel(world: &mut BddWorld) {
    step_op(
        world,
        "ribbon_appearance",
        "open_appearance_from_model_panel",
    );
}
#[then("the submenu offers \"Normal\", \"Text Off\", \"Small\", \"Compact\", and \"Large\"")]
fn appearance_choices_are_available(world: &mut BddWorld) {
    step_check(
        world,
        "ribbon_appearance",
        "appearance_choices_are_available",
    );
}
#[then("\"Normal\" is marked as selected")]
#[then("Normal is checked")]
fn normal_appearance_is_selected(world: &mut BddWorld) {
    step_check(world, "ribbon_appearance", "normal_appearance_is_selected");
}
#[then("the submenu offers \"Reset Ribbon\"")]
fn reset_ribbon_is_available(world: &mut BddWorld) {
    step_check(world, "ribbon_appearance", "reset_ribbon_is_available");
}
#[then("Text Off, Small, Compact, Large and Reset Ribbon are listed")]
fn display_mode_choices(world: &mut BddWorld) {
    step_check(world, "ribbon_appearance", "display_mode_choices");
}
#[given("the full 3D Model ribbon uses the Text Off appearance")]
fn model_text_off(world: &mut BddWorld) {
    step_op(world, "ribbon_appearance", "model_text_off");
}
#[given("the full 3D Model ribbon uses the Small appearance")]
fn model_small(world: &mut BddWorld) {
    step_op(world, "ribbon_appearance", "model_small");
}
#[given("the full 3D Model ribbon uses the Compact appearance")]
fn model_compact(world: &mut BddWorld) {
    step_op(world, "ribbon_appearance", "model_compact");
}
#[when("the user selects \"Text Off\" from the Ribbon Appearance submenu")]
fn select_text_off(world: &mut BddWorld) {
    step_op(world, "ribbon_appearance", "select_text_off");
}
#[when("the user selects \"Small\" from the Ribbon Appearance submenu")]
fn select_small(world: &mut BddWorld) {
    step_op(world, "ribbon_appearance", "select_small");
}
#[when("the user selects \"Compact\" from the Ribbon Appearance submenu")]
fn select_compact(world: &mut BddWorld) {
    step_op(world, "ribbon_appearance", "select_compact");
}
#[when("the user selects \"Large\" from the Ribbon Appearance submenu")]
fn select_large(world: &mut BddWorld) {
    step_op(world, "ribbon_appearance", "select_large");
}
#[then("command icons remain visible without command labels")]
fn icon_only_commands(world: &mut BddWorld) {
    step_check(world, "ribbon_appearance", "icon_only_commands");
}
#[then("panel titles remain visible")]
#[then("the panel titles remain visible")]
fn panel_titles_remain(world: &mut BddWorld) {
    step_check(world, "ribbon_appearance", "panel_titles_remain");
}
#[then("the ribbon panels reflow")]
fn panel_positions_change(world: &mut BddWorld) {
    step_check(world, "ribbon_appearance", "panel_positions_change");
}
#[when("the user reopens the Ribbon Appearance submenu")]
fn reopen_appearance(world: &mut BddWorld) {
    step_op(world, "ribbon_appearance", "reopen_appearance");
}
#[then("\"Text Off\" is marked as selected")]
fn text_off_selected(world: &mut BddWorld) {
    step_check(world, "ribbon_appearance", "text_off_selected");
}
