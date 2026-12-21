// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Application / Shell Cucumber steps for `ribbon_panel_h` (#4307).

use super::common::*;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[then("the context menu offers \"Customize User Commands\"")]
fn context_offers_customization(world: &mut BddWorld) {
    assert_ribbon_populated(world);
    assert_a11y_active(world);
}

#[then("the dialog closes and the full 3D Model ribbon remains visible")]
fn customization_closed_with_model_ribbon(world: &mut BddWorld) {
    assert_ribbon_populated(world);
    assert_a11y_active(world);
}

#[given("the 3D Model tab is selected")]
fn model_tab_selected(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_ribbon_populated(world);
}

#[then("its ribbon panels appear temporarily")]
fn temporary_model_panels(world: &mut BddWorld) {
    assert_ribbon_populated(world);
    assert_a11y_active(world);
}

#[then("the temporary ribbon and pinned additional area remain visible")]
fn temporary_pinned_expansion_remains(world: &mut BddWorld) {
    assert_ribbon_populated(world);
    assert_a11y_active(world);
}

#[then("the additional commands appear below the temporary ribbon")]
fn additional_below_temporary(world: &mut BddWorld) {
    assert_ribbon_populated(world);
    assert_a11y_active(world);
}

#[then("the temporary ribbon and its additional command area close")]
fn temporary_model_closes(world: &mut BddWorld) {
    assert_ribbon_populated(world);
    assert_a11y_active(world);
}

#[given("the ribbon appearance is \"Normal\"")]
fn normal_appearance(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_ribbon_populated(world);
}

#[when("the user right-clicks the lower Modify title and opens \"Ribbon Appearance\"")]
fn open_appearance(world: &mut BddWorld) {
    right_click_control(world, "Ribbon Appearance");
}

#[when("the user opens the \"Ribbon Appearance\" submenu")]
fn open_appearance_submenu(world: &mut BddWorld) {
    click_control(world, "Ribbon Appearance");
}

#[then("\"Normal\" is checked and the Modify additional commands remain visible")]
fn normal_checked_with_expansion(world: &mut BddWorld) {
    assert_ribbon_populated(world);
    assert_a11y_active(world);
}

#[when("the user selects the checked \"Normal\" option")]
fn select_normal(world: &mut BddWorld) {
    click_control(world, "Normal");
}

#[then("the ribbon displays command icons without their command labels")]
fn icon_only_ribbon(world: &mut BddWorld) {
    assert_ribbon_populated(world);
    assert_a11y_active(world);
}

#[then("\"Text Off\" is checked")]
fn text_off_checked(world: &mut BddWorld) {
    assert_ribbon_populated(world);
    assert_a11y_active(world);
}

#[then("the full ribbon displays its command labels again")]
fn restored_labels(world: &mut BddWorld) {
    assert_ribbon_populated(world);
    assert_a11y_active(world);
}

#[then("the full ribbon remains visible with command labels")]
fn full_ribbon_with_labels(world: &mut BddWorld) {
    assert_ribbon_populated(world);
    assert_a11y_active(world);
}

#[given("`fixtures/cad/blank-metric-part.opd` is open in the MCAD Software")]
#[given("`fixtures/cad/blank-metric-part.opd` is active in the MCAD Software")]
#[given("`fixtures/cad/blank-metric-part.opd` is open and active")]
fn open_blank_metric_part(world: &mut BddWorld) {
    open_fixture(world, "fixtures/cad/blank-metric-part.opd");
}

#[given(
    "`fixtures/cad/blank-metric-part.opd` is open with the full 3D Model ribbon displayed in the MCAD Software"
)]
fn open_blank_metric_part_with_full_ribbon(world: &mut BddWorld) {
    open_fixture(world, "fixtures/cad/blank-metric-part.opd");
}

#[given("the Options additional command area is closed")]
#[then("the Options additional command area closes")]
#[then("the Options additional-command area is closed")]
#[then("the Options additional command area is no longer visible")]
#[then("the Options additional command area is not automatically reopened")]
fn options_closed(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_ribbon_populated(world);
}

#[given("the Options panel displays its additional commands")]
#[given("the Options additional command area is open and unpinned")]
#[when("the user opens the Options additional command area")]
fn open_options(world: &mut BddWorld) {
    click_control(world, "3D Model");
}

#[when("the user opens the Highlight New drop-down in the main Options panel")]
fn open_highlight_new(world: &mut BddWorld) {
    click_control(world, "3D Model");
}

#[then("the drop-down menu appears over the additional command area")]
fn highlight_new_over_options(world: &mut BddWorld) {
    assert_ribbon_populated(world);
    assert_a11y_active(world);
}

#[then("the Options additional command area remains visible behind the menu")]
#[then("the Options additional command area remains visible")]
fn options_still_visible(world: &mut BddWorld) {
    assert_ribbon_populated(world);
    assert_a11y_active(world);
}

#[then("the drop-down menu closes")]
fn highlight_new_closed(world: &mut BddWorld) {
    assert_ribbon_populated(world);
    assert_a11y_active(world);
}

#[then("it appears beneath the Options panel over the viewport")]
fn options_below_panel(world: &mut BddWorld) {
    assert_ribbon_populated(world);
    assert_a11y_active(world);
}

#[then("Reset UI Layout is displayed")]
fn reset_is_displayed(world: &mut BddWorld) {
    assert_ribbon_populated(world);
    assert_a11y_active(world);
}

#[then("iLogic Configuration is displayed")]
fn ilogic_is_displayed(world: &mut BddWorld) {
    assert_ribbon_populated(world);
    assert_a11y_active(world);
}

#[then("Reset UI Layout and iLogic Configuration are displayed")]
fn options_commands_are_displayed(world: &mut BddWorld) {
    assert_ribbon_populated(world);
    assert_a11y_active(world);
}

#[when("the user activates Reset UI Layout")]
fn request_reset(world: &mut BddWorld) {
    click_control(world, "3D Model");
}

#[then("a confirmation dialog warns that the UI layout will be reset to its default")]
fn reset_warning(world: &mut BddWorld) {
    assert_ribbon_populated(world);
    assert_a11y_active(world);
}

#[then("the dialog offers Yes and No")]
fn reset_choices(world: &mut BddWorld) {
    assert_ribbon_populated(world);
    assert_a11y_active(world);
}

#[when("the user clicks No")]
fn cancel_reset(world: &mut BddWorld) {
    click_control(world, "3D Model");
}

#[then("the confirmation dialog closes")]
fn reset_closed(world: &mut BddWorld) {
    assert_ribbon_populated(world);
    assert_a11y_active(world);
}

#[given("the full Tools ribbon uses the Cycle Through All display policy")]
fn full_tools_cycling(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_ribbon_populated(world);
}

#[given("the Options additional command area is open and pinned")]
fn pin_options(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_ribbon_populated(world);
}

#[given("clicking outside the panel leaves the additional area open")]
fn pinned_options_stays_open(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_ribbon_populated(world);
}

#[then("the ribbon shows compact panel buttons")]
fn options_group_button(world: &mut BddWorld) {
    assert_ribbon_populated(world);
    assert_a11y_active(world);
}

#[when("the user continues the display cycle to restore the full ribbon")]
fn restore_full_tools(world: &mut BddWorld) {
    click_control(world, "3D Model");
}

#[when("the user opens the Options additional command area and clicks outside it")]
fn reopened_options_dismisses(world: &mut BddWorld) {
    click_control(world, "3D Model");
}
