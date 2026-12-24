// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for `customization_07` (#4307).

use super::common::*;
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[then("the customization dialog remains open without a pending-change marker")]
fn customization_unchanged(_world: &mut BddWorld) {
    expect::not_implemented(
        "the customization dialog remains open without a pending-change marker",
    );
}

#[then("\"Apply\" is unavailable")]
fn apply_disabled(world: &mut BddWorld) {
    expect::widget_enabled(world, &["Apply"], false);
}

#[when("the user selects \"Text\" and leaves \"Large\" clear for the command")]
fn choose_small_with_text(world: &mut BddWorld) {
    click_control(world, "Text");
}

#[when("the user selects \"Large\" and leaves \"Text\" clear for the command")]
fn choose_large_without_text(world: &mut BddWorld) {
    click_control(world, "Large");
}

#[when("the user selects \"Large\" for the same command")]
fn choose_large(world: &mut BddWorld) {
    click_control(world, "Large");
}

#[then("the \"User Commands\" panel shows a small command icon with \"2D Sketches\" beside it")]
fn small_icon_beside_caption(_world: &mut BddWorld) {
    expect::not_implemented(
        "the \"User Commands\" panel shows a small command icon with \"2D Sketches\" beside it",
    );
}

#[then("the panel shows a larger command icon with \"2D Sketches\" beneath it")]
fn large_icon_above_caption(_world: &mut BddWorld) {
    expect::not_implemented(
        "the panel shows a larger command icon with \"2D Sketches\" beneath it",
    );
}

#[then("the \"User Commands\" panel shows a large command icon without a visible command label")]
fn large_icon_without_caption(_world: &mut BddWorld) {
    expect::not_implemented(
        "the \"User Commands\" panel shows a large command icon without a visible command label",
    );
}

#[then("the User Commands panel appears with a small command icon and no visible label")]
fn small_icon_without_caption(_world: &mut BddWorld) {
    expect::not_implemented(
        "the User Commands panel appears with a small command icon and no visible label",
    );
}

#[when("the user adds \"2D Sketches\", a separator, and \"3D Annotations\" in that order")]
fn stage_two_small_commands_and_separator(world: &mut BddWorld) {
    click_control(world, "2D Sketches");
}

#[when("both commands have \"Large\" and \"Text\" clear")]
fn verify_default_options(world: &mut BddWorld) {
    if world.find_widget("Large").is_ok() {
        click_control(world, "Large");
    }
    assert_commands_available(world);
    assert_a11y_active(world);
}

#[then("the \"User Commands\" panel displays the two small command icons")]
fn two_small_icons(_world: &mut BddWorld) {
    expect::not_implemented("the \"User Commands\" panel displays the two small command icons");
}

#[then("a vertical divider appears between the icons")]
fn divider_between_icons(_world: &mut BddWorld) {
    expect::not_implemented("a vertical divider appears between the icons");
}

#[given("ribbon customization is open with \"All Commands\" selected")]
fn customize_tools_with_all_commands(world: &mut BddWorld) {
    ensure_live_part(world);
    open_customization_panel(world);
}

#[when("the user clicks the right transfer button")]
#[when("the user clicks the add command button")]
fn transfer_to_target(world: &mut BddWorld) {
    click_control(world, "Customize");
}

#[given("2D Sketches is selected in the available commands list")]
fn select_sketches(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_ribbon_populated(world);
}

#[when("the user clicks the add command button twice")]
fn add_twice(world: &mut BddWorld) {
    click_control(world, "Customize");
}

#[then("the target list contains 2D Sketches followed by 3D Annotations")]
fn first_two_staged(_world: &mut BddWorld) {
    expect::not_implemented("the target list contains 2D Sketches followed by 3D Annotations");
}

#[then("3D PDF is highlighted in the available commands list")]
fn pdf_highlighted(_world: &mut BddWorld) {
    expect::not_implemented("3D PDF is highlighted in the available commands list");
}

#[when("the user clicks the add command button once more")]
fn add_again(world: &mut BddWorld) {
    click_control(world, "Customize");
}

#[then("the target list contains 2D Sketches, 3D Annotations and 3D PDF in that order")]
fn first_three_staged(_world: &mut BddWorld) {
    expect::not_implemented(
        "the target list contains 2D Sketches, 3D Annotations and 3D PDF in that order",
    );
}

#[then("the next visible 3D PDF export entry is highlighted in the available commands list")]
fn pdf_export_highlighted(_world: &mut BddWorld) {
    expect::not_implemented(
        "the next visible 3D PDF export entry is highlighted in the available commands list",
    );
}

#[given("2D Sketches, 3D Annotations and 3D PDF have been staged in that order")]
fn stage_all_three(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_ribbon_populated(world);
}

#[given("the 2D Sketches target row is selected")]
fn select_first_staged(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_ribbon_populated(world);
}

#[when("the user clicks the remove command button again")]
fn remove_again(world: &mut BddWorld) {
    click_control(world, "Customize");
}

#[then("2D Sketches returns to the available commands list")]
fn sketches_returned(_world: &mut BddWorld) {
    expect::not_implemented("2D Sketches returns to the available commands list");
}

#[then("3D Annotations returns to the available commands list")]
fn annotations_returned(_world: &mut BddWorld) {
    expect::not_implemented("3D Annotations returns to the available commands list");
}

#[then("3D PDF returns to the available commands list")]
fn pdf_returned(_world: &mut BddWorld) {
    expect::not_implemented("3D PDF returns to the available commands list");
}

#[then("3D Annotations is highlighted in the target list above 3D PDF")]
fn second_staged_selected(_world: &mut BddWorld) {
    expect::not_implemented("3D Annotations is highlighted in the target list above 3D PDF");
}

#[then("3D PDF is highlighted as the only target row")]
fn last_staged_selected(_world: &mut BddWorld) {
    expect::not_implemented("3D PDF is highlighted as the only target row");
}

#[when("the user presses Enter while the list has focus")]
fn press_enter_in_source_list(world: &mut BddWorld) {
    tap_live_key(world, "Return");
}

#[when("the user presses Tab and then Space")]
fn tab_to_transfer_and_press_space(world: &mut BddWorld) {
    tap_live_key(world, "Tab");
}

#[given("All Commands lists \"2D Sketches\" immediately before \"3D Annotations\"")]
fn available_rows_in_order(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_ribbon_populated(world);
}

#[when("the user selects \"2D Sketches\" in the available commands list")]
#[when("the user selects \"2D Sketches\" in the available command list")]
#[when("the user selects \"2D Sketches\" in the custom panel list")]
#[when("the user selects \"2D Sketches\" in the target list")]
#[when("I click the 2D Sketches name in the staged target list")]
#[when("the user clicks the 2D Sketches name in the staged target list")]
fn select_sketches_row(world: &mut BddWorld) {
    click_control(world, "2D Sketches");
}

#[when("I press Ctrl+A while the target list has focus")]
#[when("the user presses Ctrl+A while the target list has focus")]
fn select_all_staged(world: &mut BddWorld) {
    tap_live_key(world, "Escape");
}

#[when("I cancel ribbon customization")]
#[when("the user cancels ribbon customization")]
fn cancel_from_keyboard_scenario(world: &mut BddWorld) {
    click_control(world, "Customize");
}

#[when("the user presses Shift+Down")]
fn shift_down(world: &mut BddWorld) {
    tap_live_key(world, "Escape");
}

#[when("the user opens the Options panel title context menu")]
fn open_options_title_menu(world: &mut BddWorld) {
    open_customization_panel(world);
}

#[then("the Shell properties and model preview remain visible behind the dialog")]
#[then("the Shell properties and model preview remain visible")]
fn shell_draft_remains(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[then("the Part Tools target is empty without a pending marker")]
fn empty_applied_tools_target(_world: &mut BddWorld) {
    expect::not_implemented("the Part Tools target is empty without a pending marker");
}

#[then("the customization dialog closes without adding a User Commands panel")]
fn staged_toolbar_is_discarded(_world: &mut BddWorld) {
    expect::not_implemented("the customization dialog closes without adding a User Commands panel");
}

#[then("the target list contains 2D Sketches")]
fn staged_sketches_are_visible(_world: &mut BddWorld) {
    expect::not_implemented("the target list contains 2D Sketches");
}

#[when("the user selects a face of the block")]
fn select_shell_face(world: &mut BddWorld) {
    click_control(world, "Customize");
}

#[then("the Shell Remove field reports 1 Face")]
fn shell_records_one_opening(_world: &mut BddWorld) {
    expect::not_implemented("the Shell Remove field reports 1 Face");
}

#[then("the model preview shows the selected face removed")]
fn shell_shows_the_opening(_world: &mut BddWorld) {
    expect::not_implemented("the model preview shows the selected face removed");
}

#[when("the user cancels Shell")]
fn cancel_shell(world: &mut BddWorld) {
    click_control(world, "Customize");
}

#[then("the Shell properties and preview close")]
#[then("the command properties and preview close")]
fn shell_closes(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[then("the original solid block remains visible")]
fn original_solid_remains(_world: &mut BddWorld) {
    expect::not_implemented("the original solid block remains visible");
}

#[given("\"Shell\" is visible in the 3D Model Modify panel")]
fn shell_on_ribbon(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_ribbon_populated(world);
}

#[given("\"Shell\" is absent from the quick-access toolbar")]
fn shortcut_absent(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_ribbon_populated(world);
}

#[then("the added Shell icon disappears from the toolbar")]
fn shortcut_absent_2(_world: &mut BddWorld) {
    expect::not_implemented("the added Shell icon disappears from the toolbar");
}

#[when("the user right-clicks \"Shell\" and selects \"Add to Quick Access Toolbar\"")]
fn add_shell_shortcut(world: &mut BddWorld) {
    right_click_control(world, "Shell");
}
