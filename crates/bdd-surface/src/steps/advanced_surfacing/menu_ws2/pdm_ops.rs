// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for PDM open, options, and undo-checkout (#4405).

use super::pdm::{check_out_from_vault, log_in_to_vault, open_first_with_check_out};
use crate::{
    steps::{
        advanced_surfacing::{
            assertions::assert_feature_healthy,
            eval::blackbox::ensure_cv_curve,
            shared::{click_ui_widget, start_named_tool},
            tool_windows::open_tool,
        },
        expect,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given("another user has the file checked out")]
fn given_other_user_checked_out(world: &mut BddWorld) {
    log_in_to_vault(world);
    open_tool(world, "Go To PDM Vault");
    expect::text_shown(world, &["Locked by"]);
    click_ui_widget(world, "Close");
}

#[when("I open and check out a scene from the vault")]
fn when_open_and_checkout(world: &mut BddWorld) {
    open_first_with_check_out(world);
}

#[when("I open it from the vault with check out")]
fn when_open_locked_with_checkout(world: &mut BddWorld) {
    open_first_with_check_out(world);
}

#[then("the scene opens and is marked as checked out")]
fn then_scene_opens_checked_out(world: &mut BddWorld) {
    expect::text_shown(world, &["Checked out"]);
    expect::text_absent(world, &["Read-only"]);
}

#[then("it opens read-only and the lock owner is shown")]
fn then_opens_read_only_lock_owner(world: &mut BddWorld) {
    expect::text_shown(world, &["Read-only", "Locked by"]);
}

#[given("the vault options window")]
fn given_vault_options_window(world: &mut BddWorld) {
    open_tool(world, "PDM Options");
}

#[given("saved PDM credentials exist")]
fn given_saved_pdm_credentials(world: &mut BddWorld) {
    open_tool(world, "PDM Options");
    expect::widget_enabled(world, &["Clear saved credentials"], true);
}

#[when("I include referenced files in check-in")]
fn when_include_referenced_files(world: &mut BddWorld) {
    click_ui_widget(world, "Include referenced files");
    click_ui_widget(world, "OK");
}

#[when("I click Clear saved credentials")]
fn when_clear_saved_credentials(world: &mut BddWorld) {
    click_ui_widget(world, "Clear saved credentials");
}

#[then("subsequent check-ins also include referenced files")]
fn then_subsequent_checkins_include_refs(world: &mut BddWorld) {
    open_tool(world, "PDM Check In");
    expect::widget_checked(world, &["Include referenced files"], true);
}

#[then("the keychain entry is removed")]
fn then_keychain_entry_removed(world: &mut BddWorld) {
    expect::widget_enabled(world, &["Clear saved credentials"], false);
    open_tool(world, "PDM Log In");
    expect::field_value(world, "Password", "");
}

#[given("I have a checked-out file with edits")]
fn given_checked_out_file_with_edits(world: &mut BddWorld) {
    check_out_from_vault(world);
    ensure_cv_curve(world, "VaultModelEdit");
}

#[when("I undo the checkout")]
fn when_undo_the_checkout(world: &mut BddWorld) {
    open_tool(world, "PDM Undo Check Out");
    click_ui_widget(world, "OK");
}

#[when("I undo checkout")]
fn when_undo_checkout_confirm(world: &mut BddWorld) {
    start_named_tool(world, "PDM Undo Check Out");
}

#[then("the vault version is restored and the file is no longer checked out")]
fn then_vault_version_restored(world: &mut BddWorld) {
    expect::browser_rows(world, &["VaultModelEdit"], false);
    expect::text_absent(world, &["Checked out"]);
}

#[then("I am asked to confirm discarding local changes")]
fn then_asked_confirm_discard(world: &mut BddWorld) {
    expect::dialog_open(world, true);
    expect::text_shown(world, &["Discard local changes"]);
    assert_feature_healthy(world, "VaultModelEdit");
}
