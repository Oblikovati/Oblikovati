// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for `customization_01` (#4307).

use crate::{
    steps::shell::helpers::{step_check, step_op},
    world::BddWorld,
};
use cucumber::{given, then, when};
#[given("the Part | Tools and Assembly | Design custom targets are empty")]
fn both_targets_are_empty(world: &mut BddWorld) {
    step_op(world, "ribbon_custom", "both_targets_are_empty");
}
#[when("the user selects the Assembly | Design target")]
fn choose_assembly_design(world: &mut BddWorld) {
    step_op(world, "ribbon_custom", "choose_assembly_design");
}
#[when("the user adds \"2D Sketches\" to the Assembly | Design target")]
fn add_to_assembly(world: &mut BddWorld) {
    step_op(world, "ribbon_custom", "add_to_assembly");
}
#[then("the Part | Tools target is marked as changed")]
#[then("the Part | Tools target remains marked as changed")]
fn tools_pending(world: &mut BddWorld) {
    step_check(world, "ribbon_custom", "tools_pending");
}
#[then("the Assembly | Design target is marked as changed")]
fn assembly_pending(world: &mut BddWorld) {
    step_check(world, "ribbon_custom", "assembly_pending");
}
#[then("\"2D Sketches\" appears in the assembly target list")]
#[then("\"2D Sketches\" remains in the part target list")]
fn one_sketch_command(world: &mut BddWorld) {
    step_check(world, "ribbon_custom", "one_sketch_command");
}
#[then("the Part | Tools target is empty")]
fn tools_empty(world: &mut BddWorld) {
    step_check(world, "ribbon_custom", "tools_empty");
}
#[then("the assembly target is empty")]
#[then("the assembly target list is empty")]
fn assembly_empty(world: &mut BddWorld) {
    step_check(world, "ribbon_custom", "assembly_empty");
}
#[then("the part document remains active")]
fn original_part_active(world: &mut BddWorld) {
    step_check(world, "ribbon_custom", "original_part_active");
}
#[given("a part is active in the MCAD Software with the full 3D Model ribbon in Normal appearance")]
fn add_part_with_normal_ribbon(world: &mut BddWorld) {
    step_op(world, "ribbon_custom", "add_part_with_normal_ribbon");
}
#[given(
    "`fixtures/cad/blank-metric-part.opd` is open with the full 3D Model ribbon in Normal appearance"
)]
fn open_part_with_normal_ribbon(world: &mut BddWorld) {
    step_op(world, "ribbon_custom", "open_part_with_normal_ribbon");
}
#[given("\"Shell\" is a standard-sized button in the 3D Model \"Modify\" main panel")]
#[given("Shell uses the Standard button size in the Modify panel")]
#[given("Shell is displayed at Standard button size in the Modify panel")]
fn shell_starts_standard(world: &mut BddWorld) {
    step_op(world, "ribbon_custom", "shell_starts_standard");
}
#[when("the user right-clicks \"Shell\" and opens \"Button Size\"")]
fn open_button_size(world: &mut BddWorld) {
    step_op(world, "ribbon_custom", "open_button_size");
}
#[then("\"Standard\" is selected and \"Large\" is available")]
fn standard_selected(world: &mut BddWorld) {
    step_check(world, "ribbon_custom", "standard_selected");
}
#[when("the user chooses Large from the Shell button size menu")]
#[when("the user changes the Shell button size to Large")]
fn choose_large(world: &mut BddWorld) {
    step_op(world, "ribbon_custom", "choose_large");
}
#[when("the user chooses Standard from that menu")]
#[when("the user selects Standard for Shell")]
fn select_standard(world: &mut BddWorld) {
    step_op(world, "ribbon_custom", "select_standard");
}
#[then("\"Large\" is selected")]
#[then("Large is checked")]
fn large_selected(world: &mut BddWorld) {
    step_check(world, "ribbon_custom", "large_selected");
}
#[when("the user selects the Tools tab and then returns to 3D Model")]
fn switch_tabs(world: &mut BddWorld) {
    step_op(world, "ribbon_custom", "switch_tabs");
}
#[then("its button size menu marks Large as selected")]
fn retained_menu_selection(world: &mut BddWorld) {
    step_check(world, "ribbon_custom", "retained_menu_selection");
}
#[then("\"Shell\" is displayed with a larger icon and its label below")]
#[then("Shell is still shown as a large button")]
#[then("Shell appears as a large labeled button")]
fn shell_large(world: &mut BddWorld) {
    step_check(world, "ribbon_custom", "shell_large");
}
#[then("the other commands in the panel reflow")]
fn chamfer_reflows(world: &mut BddWorld) {
    step_check(world, "ribbon_custom", "chamfer_reflows");
}
#[then("\"Shell\" returns to a small icon with its label beside it")]
#[then("Shell returns to its standard button presentation")]
#[then("Shell returns to its standard labeled presentation")]
fn shell_standard(world: &mut BddWorld) {
    step_check(world, "ribbon_custom", "shell_standard");
}
#[when("the user selects Text Off from Ribbon Appearance")]
fn select_text_off(world: &mut BddWorld) {
    step_op(world, "ribbon_custom", "select_text_off");
}
#[when("the user restores Normal ribbon appearance")]
fn restore_normal(world: &mut BddWorld) {
    step_op(world, "ribbon_custom", "restore_normal");
}
#[then("command labels are hidden and the Modify panel title remains visible")]
fn modify_labels_hidden(world: &mut BddWorld) {
    step_check(world, "ribbon_custom", "modify_labels_hidden");
}
#[then("Shell appears as a large icon without its label")]
fn large_without_label(world: &mut BddWorld) {
    step_check(world, "ribbon_custom", "large_without_label");
}
#[when("the user opens the Shell button size submenu")]
fn reopen_from_icon(world: &mut BddWorld) {
    step_op(world, "ribbon_custom", "reopen_from_icon");
}
#[when("the user clicks \"Cancel\"")]
#[when("the user clicks Cancel")]
#[when("the user clicks Cancel without applying the changes")]
fn cancel_customization(world: &mut BddWorld) {
    step_op(world, "ribbon_custom", "cancel_customization");
}
#[given("there are no pending customization changes")]
fn no_pending_changes(world: &mut BddWorld) {
    step_op(world, "ribbon_custom", "no_pending_changes");
}
#[when("the user opens the command category list")]
#[when("the user opens the command-source list")]
#[when("the user clicks the command-source selector")]
#[when("the user clicks the command-source selector again")]
fn open_category(world: &mut BddWorld) {
    step_op(world, "ribbon_custom", "open_category");
}
#[given("the Ribbon customization dialog has no pending edits")]
fn open_clean_customization(world: &mut BddWorld) {
    step_op(world, "ribbon_custom", "open_clean_customization");
}
#[then("the command-source list closes")]
#[then("the command-source list is not open")]
fn source_list_closed(world: &mut BddWorld) {
    step_check(world, "ribbon_custom", "source_list_closed");
}
#[then("the customization dialog remains open with All Commands selected")]
fn all_commands_open(world: &mut BddWorld) {
    step_check(world, "ribbon_custom", "all_commands_open");
}
#[when("the user clicks Close again")]
fn close_again(world: &mut BddWorld) {
    step_op(world, "ribbon_custom", "close_again");
}
#[then("the command-source list opens with All Commands selected")]
fn source_list_selected(world: &mut BddWorld) {
    step_check(world, "ribbon_custom", "source_list_selected");
}
#[then("All Commands and other categories are visible in the list")]
fn categories_visible(world: &mut BddWorld) {
    step_check(world, "ribbon_custom", "categories_visible");
}
#[when("the user presses Down")]
#[when("the user presses Down again")]
fn down(world: &mut BddWorld) {
    step_op(world, "ribbon_custom", "down");
}
#[when("the user opens the command category list and presses Down")]
fn open_and_down(world: &mut BddWorld) {
    step_op(world, "ribbon_custom", "open_and_down");
}
#[then("Macros has the keyboard focus in the open list")]
#[then("Macros has keyboard focus in the open category list")]
fn macros_highlighted(world: &mut BddWorld) {
    step_check(world, "ribbon_custom", "macros_highlighted");
}
#[then("the customization dialog and category list close")]
#[then("the category list and customization dialog close")]
fn category_and_dialog_closed(world: &mut BddWorld) {
    step_check(world, "ribbon_custom", "category_and_dialog_closed");
}
#[then("the Tools ribbon and part remain visible")]
fn tools_and_part_remain(world: &mut BddWorld) {
    step_check(world, "ribbon_custom", "tools_and_part_remain");
}
#[then("the category shows All Commands")]
fn all_commands_restored(world: &mut BddWorld) {
    step_check(world, "ribbon_custom", "all_commands_restored");
}
#[given("the Part Tools custom panel target is initially empty")]
fn empty_tools_panel(world: &mut BddWorld) {
    step_op(world, "ribbon_custom", "empty_tools_panel");
}
#[when("the user opens Customize from Tools")]
#[when("the user opens Customize from Tools again")]
#[when("the user reopens Customize from Tools")]
fn open_customize_from_tools(world: &mut BddWorld) {
    step_op(world, "ribbon_custom", "open_customize_from_tools");
}
#[when("the user adds 2D Sketches to the Part Tools target")]
#[when("the user adds 2D Sketches to the target list")]
fn add_sketch_visibility(world: &mut BddWorld) {
    step_op(world, "ribbon_custom", "add_sketch_visibility");
}
#[when("the user confirms the customization")]
fn confirm_customization(world: &mut BddWorld) {
    step_op(world, "ribbon_custom", "confirm_customization");
}
#[then("a User Commands panel is visible on Tools")]
#[then("the User Commands panel is visible behind the dialog")]
#[then("the User Commands panel remains visible behind the dialog")]
fn user_panel_visible(world: &mut BddWorld) {
    step_check(world, "ribbon_custom", "user_panel_visible");
}
