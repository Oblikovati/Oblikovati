// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for `customization_07` (#4307).

use crate::{
    steps::shell::helpers::{step_check, step_op},
    world::BddWorld,
};
use cucumber::{given, then, when};
#[then("the customization dialog remains open without a pending-change marker")]
fn customization_unchanged(world: &mut BddWorld) {
    step_check(world, "ribbon_custom", "customization_unchanged");
}
#[then("\"Apply\" is unavailable")]
fn apply_disabled(world: &mut BddWorld) {
    step_check(world, "ribbon_custom", "apply_disabled");
}
#[when("the user selects \"Text\" and leaves \"Large\" clear for the command")]
fn choose_small_with_text(world: &mut BddWorld) {
    step_op(world, "ribbon_custom", "choose_small_with_text");
}
#[when("the user selects \"Large\" and leaves \"Text\" clear for the command")]
fn choose_large_without_text(world: &mut BddWorld) {
    step_op(world, "ribbon_custom", "choose_large_without_text");
}
#[when("the user selects \"Large\" for the same command")]
fn choose_large(world: &mut BddWorld) {
    step_op(world, "ribbon_custom", "choose_large");
}
#[then("the \"User Commands\" panel shows a small command icon with \"2D Sketches\" beside it")]
fn small_icon_beside_caption(world: &mut BddWorld) {
    step_check(world, "ribbon_custom", "small_icon_beside_caption");
}
#[then("the panel shows a larger command icon with \"2D Sketches\" beneath it")]
fn large_icon_above_caption(world: &mut BddWorld) {
    step_check(world, "ribbon_custom", "large_icon_above_caption");
}
#[then("the \"User Commands\" panel shows a large command icon without a visible command label")]
fn large_icon_without_caption(world: &mut BddWorld) {
    step_check(world, "ribbon_custom", "large_icon_without_caption");
}
#[then("the User Commands panel appears with a small command icon and no visible label")]
fn small_icon_without_caption(world: &mut BddWorld) {
    step_check(world, "ribbon_custom", "small_icon_without_caption");
}
#[when("the user adds \"2D Sketches\", a separator, and \"3D Annotations\" in that order")]
fn stage_two_small_commands_and_separator(world: &mut BddWorld) {
    step_op(
        world,
        "ribbon_custom",
        "stage_two_small_commands_and_separator",
    );
}
#[when("both commands have \"Large\" and \"Text\" clear")]
fn verify_default_options(world: &mut BddWorld) {
    step_op(world, "ribbon_custom", "verify_default_options");
}
#[then("the \"User Commands\" panel displays the two small command icons")]
fn two_small_icons(world: &mut BddWorld) {
    step_check(world, "ribbon_custom", "two_small_icons");
}
#[then("a vertical divider appears between the icons")]
fn divider_between_icons(world: &mut BddWorld) {
    step_check(world, "ribbon_custom", "divider_between_icons");
}
#[given("ribbon customization is open with \"All Commands\" selected")]
fn customize_tools_with_all_commands(world: &mut BddWorld) {
    step_op(world, "ribbon_custom", "customize_tools_with_all_commands");
}
#[when("the user clicks the right transfer button")]
#[when("the user clicks the add command button")]
fn transfer_to_target(world: &mut BddWorld) {
    step_op(world, "ribbon_custom", "transfer_to_target");
}
#[given("2D Sketches is selected in the available commands list")]
fn select_sketches(world: &mut BddWorld) {
    step_op(world, "ribbon_custom", "select_sketches");
}
#[when("the user clicks the add command button twice")]
fn add_twice(world: &mut BddWorld) {
    step_op(world, "ribbon_custom", "add_twice");
}
#[then("the target list contains 2D Sketches followed by 3D Annotations")]
fn first_two_staged(world: &mut BddWorld) {
    step_check(world, "ribbon_custom", "first_two_staged");
}
#[then("3D PDF is highlighted in the available commands list")]
fn pdf_highlighted(world: &mut BddWorld) {
    step_check(world, "ribbon_custom", "pdf_highlighted");
}
#[when("the user clicks the add command button once more")]
fn add_again(world: &mut BddWorld) {
    step_op(world, "ribbon_custom", "add_again");
}
#[then("the target list contains 2D Sketches, 3D Annotations and 3D PDF in that order")]
fn first_three_staged(world: &mut BddWorld) {
    step_check(world, "ribbon_custom", "first_three_staged");
}
#[then("the next visible 3D PDF export entry is highlighted in the available commands list")]
fn pdf_export_highlighted(world: &mut BddWorld) {
    step_check(world, "ribbon_custom", "pdf_export_highlighted");
}
#[given("2D Sketches, 3D Annotations and 3D PDF have been staged in that order")]
fn stage_all_three(world: &mut BddWorld) {
    step_op(world, "ribbon_custom", "stage_all_three");
}
#[given("the 2D Sketches target row is selected")]
fn select_first_staged(world: &mut BddWorld) {
    step_op(world, "ribbon_custom", "select_first_staged");
}
#[when("the user clicks the remove command button again")]
fn remove_again(world: &mut BddWorld) {
    step_op(world, "ribbon_custom", "remove_again");
}
#[then("2D Sketches returns to the available commands list")]
fn sketches_returned(world: &mut BddWorld) {
    step_check(world, "ribbon_custom", "sketches_returned");
}
#[then("3D Annotations returns to the available commands list")]
fn annotations_returned(world: &mut BddWorld) {
    step_check(world, "ribbon_custom", "annotations_returned");
}
#[then("3D PDF returns to the available commands list")]
fn pdf_returned(world: &mut BddWorld) {
    step_check(world, "ribbon_custom", "pdf_returned");
}
#[then("3D Annotations is highlighted in the target list above 3D PDF")]
fn second_staged_selected(world: &mut BddWorld) {
    step_check(world, "ribbon_custom", "second_staged_selected");
}
#[then("3D PDF is highlighted as the only target row")]
fn last_staged_selected(world: &mut BddWorld) {
    step_check(world, "ribbon_custom", "last_staged_selected");
}
#[when("the user presses Enter while the list has focus")]
fn press_enter_in_source_list(world: &mut BddWorld) {
    step_op(world, "ribbon_custom", "press_enter_in_source_list");
}
#[when("the user presses Tab and then Space")]
fn tab_to_transfer_and_press_space(world: &mut BddWorld) {
    step_op(world, "ribbon_custom", "tab_to_transfer_and_press_space");
}
#[given("All Commands lists \"2D Sketches\" immediately before \"3D Annotations\"")]
fn available_rows_in_order(world: &mut BddWorld) {
    step_op(world, "ribbon_custom", "available_rows_in_order");
}
#[when("the user selects \"2D Sketches\" in the available commands list")]
#[when("the user selects \"2D Sketches\" in the available command list")]
#[when("the user selects \"2D Sketches\" in the custom panel list")]
#[when("the user selects \"2D Sketches\" in the target list")]
#[when("I click the 2D Sketches name in the staged target list")]
#[when("the user clicks the 2D Sketches name in the staged target list")]
fn select_sketches_row(world: &mut BddWorld) {
    step_op(world, "ribbon_custom", "select_sketches_row");
}
#[when("I press Ctrl+A while the target list has focus")]
#[when("the user presses Ctrl+A while the target list has focus")]
fn select_all_staged(world: &mut BddWorld) {
    step_op(world, "ribbon_custom", "select_all_staged");
}
#[when("I cancel ribbon customization")]
#[when("the user cancels ribbon customization")]
fn cancel_from_keyboard_scenario(world: &mut BddWorld) {
    step_op(world, "ribbon_custom", "cancel_from_keyboard_scenario");
}
#[when("the user presses Shift+Down")]
fn shift_down(world: &mut BddWorld) {
    step_op(world, "ribbon_custom", "shift_down");
}
#[when("the user opens the Options panel title context menu")]
fn open_options_title_menu(world: &mut BddWorld) {
    step_op(world, "ribbon_custom", "open_options_title_menu");
}
#[then("the Shell properties and model preview remain visible behind the dialog")]
#[then("the Shell properties and model preview remain visible")]
fn shell_draft_remains(world: &mut BddWorld) {
    step_check(world, "ribbon_custom", "shell_draft_remains");
}
#[then("the Part Tools target is empty without a pending marker")]
fn empty_applied_tools_target(world: &mut BddWorld) {
    step_check(world, "ribbon_custom", "empty_applied_tools_target");
}
#[then("the customization dialog closes without adding a User Commands panel")]
fn staged_toolbar_is_discarded(world: &mut BddWorld) {
    step_check(world, "ribbon_custom", "staged_toolbar_is_discarded");
}
#[then("the target list contains 2D Sketches")]
fn staged_sketches_are_visible(world: &mut BddWorld) {
    step_check(world, "ribbon_custom", "staged_sketches_are_visible");
}
#[when("the user selects a face of the block")]
fn select_shell_face(world: &mut BddWorld) {
    step_op(world, "ribbon_custom", "select_shell_face");
}
#[then("the Shell Remove field reports 1 Face")]
fn shell_records_one_opening(world: &mut BddWorld) {
    step_check(world, "ribbon_custom", "shell_records_one_opening");
}
#[then("the model preview shows the selected face removed")]
fn shell_shows_the_opening(world: &mut BddWorld) {
    step_check(world, "ribbon_custom", "shell_shows_the_opening");
}
#[when("the user cancels Shell")]
fn cancel_shell(world: &mut BddWorld) {
    step_op(world, "ribbon_custom", "cancel_shell");
}
#[then("the Shell properties and preview close")]
#[then("the command properties and preview close")]
fn shell_closes(world: &mut BddWorld) {
    step_check(world, "ribbon_custom", "shell_closes");
}
#[then("the original solid block remains visible")]
fn original_solid_remains(world: &mut BddWorld) {
    step_check(world, "ribbon_custom", "original_solid_remains");
}
#[given("\"Shell\" is visible in the 3D Model Modify panel")]
fn shell_on_ribbon(world: &mut BddWorld) {
    step_op(world, "ribbon_custom", "shell_on_ribbon");
}
#[given("\"Shell\" is absent from the quick-access toolbar")]
#[then("the added Shell icon disappears from the toolbar")]
fn shortcut_absent(world: &mut BddWorld) {
    step_op(world, "ribbon_custom", "shortcut_absent");
}
#[when("the user right-clicks \"Shell\" and selects \"Add to Quick Access Toolbar\"")]
fn add_shell_shortcut(world: &mut BddWorld) {
    step_op(world, "ribbon_custom", "add_shell_shortcut");
}
