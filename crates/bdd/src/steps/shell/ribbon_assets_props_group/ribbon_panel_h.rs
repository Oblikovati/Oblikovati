// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Application / Shell Cucumber steps for `ribbon_panel_h` (#4307).

use crate::{
    steps::shell::helpers::{step_check, step_op},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[then("the context menu offers \"Customize User Commands\"")]
fn context_offers_customization(world: &mut BddWorld) {
    step_check(world, "ribbon_panel", "context_offers_customization");
}

#[then("the dialog closes and the full 3D Model ribbon remains visible")]
fn customization_closed_with_model_ribbon(world: &mut BddWorld) {
    step_check(
        world,
        "ribbon_panel",
        "customization_closed_with_model_ribbon",
    );
}

#[given("the 3D Model tab is selected")]
fn model_tab_selected(world: &mut BddWorld) {
    step_op(world, "ribbon_panel", "model_tab_selected");
}

#[then("its ribbon panels appear temporarily")]
fn temporary_model_panels(world: &mut BddWorld) {
    step_check(world, "ribbon_panel", "temporary_model_panels");
}

#[then("the temporary ribbon and pinned additional area remain visible")]
fn temporary_pinned_expansion_remains(world: &mut BddWorld) {
    step_check(world, "ribbon_panel", "temporary_pinned_expansion_remains");
}

#[then("the additional commands appear below the temporary ribbon")]
fn additional_below_temporary(world: &mut BddWorld) {
    step_check(world, "ribbon_panel", "additional_below_temporary");
}

#[then("the temporary ribbon and its additional command area close")]
fn temporary_model_closes(world: &mut BddWorld) {
    step_check(world, "ribbon_panel", "temporary_model_closes");
}

#[given("the ribbon appearance is \"Normal\"")]
fn normal_appearance(world: &mut BddWorld) {
    step_op(world, "ribbon_panel", "normal_appearance");
}

#[when("the user right-clicks the lower Modify title and opens \"Ribbon Appearance\"")]
fn open_appearance(world: &mut BddWorld) {
    step_op(world, "ribbon_panel", "open_appearance");
}

#[when("the user opens the \"Ribbon Appearance\" submenu")]
fn open_appearance_submenu(world: &mut BddWorld) {
    step_op(world, "ribbon_panel", "open_appearance_submenu");
}

#[then("\"Normal\" is checked and the Modify additional commands remain visible")]
fn normal_checked_with_expansion(world: &mut BddWorld) {
    step_check(world, "ribbon_panel", "normal_checked_with_expansion");
}

#[when("the user selects the checked \"Normal\" option")]
fn select_normal(world: &mut BddWorld) {
    step_op(world, "ribbon_panel", "select_normal");
}

#[then("the ribbon displays command icons without their command labels")]
fn icon_only_ribbon(world: &mut BddWorld) {
    step_check(world, "ribbon_panel", "icon_only_ribbon");
}

#[then("\"Text Off\" is checked")]
fn text_off_checked(world: &mut BddWorld) {
    step_check(world, "ribbon_panel", "text_off_checked");
}

#[then("the full ribbon displays its command labels again")]
fn restored_labels(world: &mut BddWorld) {
    step_check(world, "ribbon_panel", "restored_labels");
}

#[then("the full ribbon remains visible with command labels")]
fn full_ribbon_with_labels(world: &mut BddWorld) {
    step_check(world, "ribbon_panel", "full_ribbon_with_labels");
}

#[given("`fixtures/cad/blank-metric-part.opd` is open in the MCAD Software")]
#[given("`fixtures/cad/blank-metric-part.opd` is active in the MCAD Software")]
#[given("`fixtures/cad/blank-metric-part.opd` is open and active")]
fn open_blank_metric_part(world: &mut BddWorld) {
    step_op(world, "ribbon_panel", "open_blank_metric_part");
}

#[given(
    "`fixtures/cad/blank-metric-part.opd` is open with the full 3D Model ribbon displayed in the MCAD Software"
)]
fn open_blank_metric_part_with_full_ribbon(world: &mut BddWorld) {
    step_op(
        world,
        "ribbon_panel",
        "open_blank_metric_part_with_full_ribbon",
    );
}

#[given("the Options additional command area is closed")]
#[then("the Options additional command area closes")]
#[then("the Options additional-command area is closed")]
#[then("the Options additional command area is no longer visible")]
#[then("the Options additional command area is not automatically reopened")]
fn options_closed(world: &mut BddWorld) {
    step_op(world, "ribbon_panel", "options_closed");
    step_check(world, "ribbon_panel", "options_closed");
}

#[given("the Options panel displays its additional commands")]
#[given("the Options additional command area is open and unpinned")]
#[when("the user opens the Options additional command area")]
fn open_options(world: &mut BddWorld) {
    step_op(world, "ribbon_panel", "open_options");
}

#[when("the user opens the Highlight New drop-down in the main Options panel")]
fn open_highlight_new(world: &mut BddWorld) {
    step_op(world, "ribbon_panel", "open_highlight_new");
}

#[then("the drop-down menu appears over the additional command area")]
fn highlight_new_over_options(world: &mut BddWorld) {
    step_check(world, "ribbon_panel", "highlight_new_over_options");
}

#[then("the Options additional command area remains visible behind the menu")]
#[then("the Options additional command area remains visible")]
fn options_still_visible(world: &mut BddWorld) {
    step_check(world, "ribbon_panel", "options_still_visible");
}

#[then("the drop-down menu closes")]
fn highlight_new_closed(world: &mut BddWorld) {
    step_check(world, "ribbon_panel", "highlight_new_closed");
}

#[then("it appears beneath the Options panel over the viewport")]
fn options_below_panel(world: &mut BddWorld) {
    step_check(world, "ribbon_panel", "options_below_panel");
}

#[then("Reset UI Layout is displayed")]
fn reset_is_displayed(world: &mut BddWorld) {
    step_check(world, "ribbon_panel", "reset_is_displayed");
}

#[then("iLogic Configuration is displayed")]
fn ilogic_is_displayed(world: &mut BddWorld) {
    step_check(world, "ribbon_panel", "ilogic_is_displayed");
}

#[then("Reset UI Layout and iLogic Configuration are displayed")]
fn options_commands_are_displayed(world: &mut BddWorld) {
    step_check(world, "ribbon_panel", "options_commands_are_displayed");
}

#[when("the user activates Reset UI Layout")]
fn request_reset(world: &mut BddWorld) {
    step_op(world, "ribbon_panel", "request_reset");
}

#[then("a confirmation dialog warns that the UI layout will be reset to its default")]
fn reset_warning(world: &mut BddWorld) {
    step_check(world, "ribbon_panel", "reset_warning");
}

#[then("the dialog offers Yes and No")]
fn reset_choices(world: &mut BddWorld) {
    step_check(world, "ribbon_panel", "reset_choices");
}

#[when("the user clicks No")]
fn cancel_reset(world: &mut BddWorld) {
    step_op(world, "ribbon_panel", "cancel_reset");
}

#[then("the confirmation dialog closes")]
fn reset_closed(world: &mut BddWorld) {
    step_check(world, "ribbon_panel", "reset_closed");
}

#[given("the full Tools ribbon uses the Cycle Through All display policy")]
fn full_tools_cycling(world: &mut BddWorld) {
    step_op(world, "ribbon_panel", "full_tools_cycling");
}

#[given("the Options additional command area is open and pinned")]
fn pin_options(world: &mut BddWorld) {
    step_op(world, "ribbon_panel", "pin_options");
}

#[given("clicking outside the panel leaves the additional area open")]
fn pinned_options_stays_open(world: &mut BddWorld) {
    step_op(world, "ribbon_panel", "pinned_options_stays_open");
}

#[then("the ribbon shows compact panel buttons")]
fn options_group_button(world: &mut BddWorld) {
    step_check(world, "ribbon_panel", "options_group_button");
}

#[when("the user continues the display cycle to restore the full ribbon")]
fn restore_full_tools(world: &mut BddWorld) {
    step_op(world, "ribbon_panel", "restore_full_tools");
}

#[when("the user opens the Options additional command area and clicks outside it")]
fn reopened_options_dismisses(world: &mut BddWorld) {
    step_op(world, "ribbon_panel", "reopened_options_dismisses");
}
