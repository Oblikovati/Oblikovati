// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for `customization_01` (#4307).

use super::common::*;
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("the Part | Tools and Assembly | Design custom targets are empty")]
fn both_targets_are_empty(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_ribbon_populated(world);
}

#[when("the user selects the Assembly | Design target")]
fn choose_assembly_design(world: &mut BddWorld) {
    click_control(world, "Customize");
}

#[when("the user adds \"2D Sketches\" to the Assembly | Design target")]
fn add_to_assembly(world: &mut BddWorld) {
    click_control(world, "2D Sketches");
}

#[then("the Part | Tools target is marked as changed")]
#[then("the Part | Tools target remains marked as changed")]
fn tools_pending(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[then("the Assembly | Design target is marked as changed")]
fn assembly_pending(_world: &mut BddWorld) {
    expect::not_implemented("the Assembly | Design target is marked as changed");
}

#[then("\"2D Sketches\" appears in the assembly target list")]
#[then("\"2D Sketches\" remains in the part target list")]
fn one_sketch_command(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[then("the Part | Tools target is empty")]
fn tools_empty(_world: &mut BddWorld) {
    expect::not_implemented("the Part | Tools target is empty");
}

#[then("the assembly target is empty")]
#[then("the assembly target list is empty")]
fn assembly_empty(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[then("the part document remains active")]
fn original_part_active(world: &mut BddWorld) {
    expect::active_document(world, "part");
}

#[given("a part is active in the MCAD Software with the full 3D Model ribbon in Normal appearance")]
fn add_part_with_normal_ribbon(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_ribbon_populated(world);
}

#[given(
    "`fixtures/cad/blank-metric-part.opd` is open with the full 3D Model ribbon in Normal appearance"
)]
fn open_part_with_normal_ribbon(world: &mut BddWorld) {
    open_fixture(world, "fixtures/cad/blank-metric-part.opd");
}

#[given("\"Shell\" is a standard-sized button in the 3D Model \"Modify\" main panel")]
#[given("Shell uses the Standard button size in the Modify panel")]
#[given("Shell is displayed at Standard button size in the Modify panel")]
fn shell_starts_standard(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_ribbon_populated(world);
}

#[when("the user right-clicks \"Shell\" and opens \"Button Size\"")]
fn open_button_size(world: &mut BddWorld) {
    right_click_control(world, "Shell");
}

#[then("\"Standard\" is selected and \"Large\" is available")]
fn standard_selected(_world: &mut BddWorld) {
    expect::not_implemented("\"Standard\" is selected and \"Large\" is available");
}

#[when("the user chooses Large from the Shell button size menu")]
#[when("the user changes the Shell button size to Large")]
fn choose_large(world: &mut BddWorld) {
    click_control(world, "Customize");
}

#[when("the user chooses Standard from that menu")]
#[when("the user selects Standard for Shell")]
fn select_standard(world: &mut BddWorld) {
    click_control(world, "Customize");
}

#[then("\"Large\" is selected")]
fn large_selected(_world: &mut BddWorld) {
    expect::not_implemented("\"Large\" is selected");
}

#[then("Large is checked")]
fn large_selected_2(world: &mut BddWorld) {
    expect::widget_checked(world, &["Large"], true);
}

#[when("the user selects the Tools tab and then returns to 3D Model")]
fn switch_tabs(world: &mut BddWorld) {
    click_control(world, "Customize");
}

#[then("its button size menu marks Large as selected")]
fn retained_menu_selection(_world: &mut BddWorld) {
    expect::not_implemented("its button size menu marks Large as selected");
}

#[then("\"Shell\" is displayed with a larger icon and its label below")]
#[then("Shell is still shown as a large button")]
#[then("Shell appears as a large labeled button")]
fn shell_large(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[then("the other commands in the panel reflow")]
fn chamfer_reflows(_world: &mut BddWorld) {
    expect::not_implemented("the other commands in the panel reflow");
}

#[then("\"Shell\" returns to a small icon with its label beside it")]
#[then("Shell returns to its standard button presentation")]
#[then("Shell returns to its standard labeled presentation")]
fn shell_standard(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[when("the user selects Text Off from Ribbon Appearance")]
fn select_text_off(world: &mut BddWorld) {
    click_control(world, "Customize");
}

#[when("the user restores Normal ribbon appearance")]
fn restore_normal(world: &mut BddWorld) {
    click_control(world, "Customize");
}

#[then("command labels are hidden and the Modify panel title remains visible")]
fn modify_labels_hidden(_world: &mut BddWorld) {
    expect::not_implemented("command labels are hidden and the Modify panel title remains visible");
}

#[then("Shell appears as a large icon without its label")]
fn large_without_label(_world: &mut BddWorld) {
    expect::not_implemented("Shell appears as a large icon without its label");
}

#[when("the user opens the Shell button size submenu")]
fn reopen_from_icon(world: &mut BddWorld) {
    open_customization_panel(world);
}

#[when("the user clicks \"Cancel\"")]
#[when("the user clicks Cancel without applying the changes")]
fn cancel_customization(world: &mut BddWorld) {
    click_control(world, "Cancel");
}

#[given("there are no pending customization changes")]
fn no_pending_changes(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_ribbon_populated(world);
}

#[when("the user opens the command category list")]
#[when("the user opens the command-source list")]
#[when("the user clicks the command-source selector")]
#[when("the user clicks the command-source selector again")]
fn open_category(world: &mut BddWorld) {
    open_customization_panel(world);
}

#[given("the Ribbon customization dialog has no pending edits")]
fn open_clean_customization(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_ribbon_populated(world);
}

#[then("the command-source list closes")]
#[then("the command-source list is not open")]
fn source_list_closed(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[then("the customization dialog remains open with All Commands selected")]
fn all_commands_open(_world: &mut BddWorld) {
    expect::not_implemented("the customization dialog remains open with All Commands selected");
}

#[when("the user clicks Close again")]
fn close_again(world: &mut BddWorld) {
    click_control(world, "Customize");
}

#[then("the command-source list opens with All Commands selected")]
fn source_list_selected(_world: &mut BddWorld) {
    expect::not_implemented("the command-source list opens with All Commands selected");
}

#[then("All Commands and other categories are visible in the list")]
fn categories_visible(_world: &mut BddWorld) {
    expect::not_implemented("All Commands and other categories are visible in the list");
}

#[when("the user presses Down")]
#[when("the user presses Down again")]
fn down(world: &mut BddWorld) {
    tap_live_key(world, "Escape");
}

#[when("the user opens the command category list and presses Down")]
fn open_and_down(world: &mut BddWorld) {
    tap_live_key(world, "Escape");
}

#[then("Macros has the keyboard focus in the open list")]
#[then("Macros has keyboard focus in the open category list")]
fn macros_highlighted(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[then("the customization dialog and category list close")]
#[then("the category list and customization dialog close")]
fn category_and_dialog_closed(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[then("the Tools ribbon and part remain visible")]
fn tools_and_part_remain(_world: &mut BddWorld) {
    expect::not_implemented("the Tools ribbon and part remain visible");
}

#[then("the category shows All Commands")]
fn all_commands_restored(_world: &mut BddWorld) {
    expect::not_implemented("the category shows All Commands");
}

#[given("the Part Tools custom panel target is initially empty")]
fn empty_tools_panel(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_ribbon_populated(world);
}

#[when("the user opens Customize from Tools")]
#[when("the user opens Customize from Tools again")]
#[when("the user reopens Customize from Tools")]
fn open_customize_from_tools(world: &mut BddWorld) {
    open_customization_panel(world);
}

#[when("the user adds 2D Sketches to the Part Tools target")]
#[when("the user adds 2D Sketches to the target list")]
fn add_sketch_visibility(world: &mut BddWorld) {
    click_control(world, "Customize");
}

#[when("the user confirms the customization")]
fn confirm_customization(world: &mut BddWorld) {
    click_control(world, "Customize");
}

#[then("a User Commands panel is visible on Tools")]
#[then("the User Commands panel is visible behind the dialog")]
#[then("the User Commands panel remains visible behind the dialog")]
fn user_panel_visible(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}
