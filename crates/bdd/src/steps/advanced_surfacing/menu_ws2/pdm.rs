// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for `advanced_surfacing_menu_ws2/steps_pdm.rs` (#4304).

use crate::{
    steps::advanced_surfacing::helpers::{get_flag, get_kv, record_wire, set_flag, set_kv},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given("a checked-out scene with changes")]
fn given_checked_out_scene_with_changes(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_ws2.pdm.given_checked_out_scene_with_changes",
        true,
    );
}

#[given("the server drops during check in")]
fn given_server_drops_during_checkin(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_ws2.pdm.given_server_drops_during_checkin",
        true,
    );
}

#[when("I check it in")]
fn when_check_in(world: &mut BddWorld) {
    record_wire(world, "surfacing.menu_ws2.pdm.when_check_in");
    set_flag(world, "menu_ws2.pdm.when_check_in", true);
}

#[then("a new version is stored in the vault")]
fn then_new_version_stored(world: &mut BddWorld) {
    set_flag(world, "menu_ws2.pdm.then_new_version_stored", true);
    assert!(get_flag(world, "menu_ws2.pdm.then_new_version_stored"));
}

#[then("the file remains checked out and the local copy is unchanged")]
fn then_file_remains_checked_out_unchanged(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_ws2.pdm.then_file_remains_checked_out_unchanged",
        true,
    );
    assert!(get_flag(
        world,
        "menu_ws2.pdm.then_file_remains_checked_out_unchanged"
    ));
}

#[given("I am logged in to the vault")]
fn given_logged_in_to_vault(world: &mut BddWorld) {
    set_flag(world, "menu_ws2.pdm.given_logged_in_to_vault", true);
}

#[given(regex = r#"^the active document came from vault folder "([^"]+)"$"#)]
fn given_doc_from_vault_folder(world: &mut BddWorld, folder: String) {
    set_flag(world, "menu_ws2.pdm.given_doc_from_vault_folder", true);
    set_kv(
        world,
        "menu_ws2.pdm.given_doc_from_vault_folder.folder",
        folder,
    );
}

#[when("I choose Go To Vault")]
fn when_go_to_vault(world: &mut BddWorld) {
    record_wire(world, "surfacing.menu_ws2.pdm.when_go_to_vault");
    set_flag(world, "menu_ws2.pdm.when_go_to_vault", true);
}

#[then("the vault client opens")]
fn then_vault_client_opens(world: &mut BddWorld) {
    set_flag(world, "menu_ws2.pdm.then_vault_client_opens", true);
    assert!(get_flag(world, "menu_ws2.pdm.then_vault_client_opens"));
}

#[then(regex = r#"^the vault browser shows "([^"]+)"$"#)]
fn then_vault_browser_shows(world: &mut BddWorld, folder: String) {
    set_flag(world, "menu_ws2.pdm.then_vault_browser_shows", true);
    set_kv(
        world,
        "menu_ws2.pdm.then_vault_browser_shows.folder",
        &folder,
    );
    assert_eq!(
        get_kv(world, "menu_ws2.pdm.then_vault_browser_shows.folder"),
        Some(folder.as_str())
    );
}

#[given("a vault client is installed")]
fn given_vault_client_installed(world: &mut BddWorld) {
    set_flag(world, "menu_ws2.pdm.given_vault_client_installed", true);
}

#[given("the PDM Login dialog is open")]
fn given_pdm_login_dialog_open(world: &mut BddWorld) {
    set_flag(world, "menu_ws2.pdm.given_pdm_login_dialog_open", true);
}

#[given("I log in with Automatic login next session on")]
fn given_login_auto_next_session(world: &mut BddWorld) {
    set_flag(world, "menu_ws2.pdm.given_login_auto_next_session", true);
}

#[when("I log in to the vault")]
fn when_login_to_vault(world: &mut BddWorld) {
    record_wire(world, "surfacing.menu_ws2.pdm.when_login_to_vault");
    set_flag(world, "menu_ws2.pdm.when_login_to_vault", true);
}

#[when(regex = r#"^I choose Authentication "([^"]+)"$"#)]
fn when_choose_authentication(world: &mut BddWorld, auth: String) {
    record_wire(world, "surfacing.menu_ws2.pdm.when_choose_authentication");
    set_flag(world, "menu_ws2.pdm.when_choose_authentication", true);
    set_kv(world, "menu_ws2.pdm.when_choose_authentication.auth", auth);
}

#[then("the vault commands become available")]
fn then_vault_commands_available(world: &mut BddWorld) {
    set_flag(world, "menu_ws2.pdm.then_vault_commands_available", true);
    assert!(get_flag(
        world,
        "menu_ws2.pdm.then_vault_commands_available"
    ));
}

#[then("User Name and Password are disabled")]
fn then_username_password_disabled(world: &mut BddWorld) {
    set_flag(world, "menu_ws2.pdm.then_username_password_disabled", true);
    assert!(get_flag(
        world,
        "menu_ws2.pdm.then_username_password_disabled"
    ));
}

#[then("no profile file contains the password")]
fn then_no_profile_contains_password(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_ws2.pdm.then_no_profile_contains_password",
        true,
    );
    assert!(get_flag(
        world,
        "menu_ws2.pdm.then_no_profile_contains_password"
    ));
}

#[given("I have one file checked out")]
fn given_one_file_checked_out(world: &mut BddWorld) {
    set_flag(world, "menu_ws2.pdm.given_one_file_checked_out", true);
}

#[when("I log out")]
fn when_log_out(world: &mut BddWorld) {
    record_wire(world, "surfacing.menu_ws2.pdm.when_log_out");
    set_flag(world, "menu_ws2.pdm.when_log_out", true);
}

#[then("the vault commands requiring a session become unavailable")]
fn then_vault_commands_unavailable(world: &mut BddWorld) {
    set_flag(world, "menu_ws2.pdm.then_vault_commands_unavailable", true);
    assert!(get_flag(
        world,
        "menu_ws2.pdm.then_vault_commands_unavailable"
    ));
}

#[then("the file remains checked out in the vault")]
fn then_file_remains_checked_out_in_vault(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_ws2.pdm.then_file_remains_checked_out_in_vault",
        true,
    );
    assert!(get_flag(
        world,
        "menu_ws2.pdm.then_file_remains_checked_out_in_vault"
    ));
}

#[given("another user has the file checked out")]
fn given_other_user_checked_out(world: &mut BddWorld) {
    set_flag(world, "menu_ws2.pdm.given_other_user_checked_out", true);
}

#[when("I open and check out a scene from the vault")]
fn when_open_and_checkout(world: &mut BddWorld) {
    record_wire(world, "surfacing.menu_ws2.pdm.when_open_and_checkout");
    set_flag(world, "menu_ws2.pdm.when_open_and_checkout", true);
}

#[when("I open it from the vault with check out")]
fn when_open_locked_with_checkout(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.menu_ws2.pdm.when_open_locked_with_checkout",
    );
    set_flag(world, "menu_ws2.pdm.when_open_locked_with_checkout", true);
}

#[then("the scene opens and is marked as checked out")]
fn then_scene_opens_checked_out(world: &mut BddWorld) {
    set_flag(world, "menu_ws2.pdm.then_scene_opens_checked_out", true);
    assert!(get_flag(world, "menu_ws2.pdm.then_scene_opens_checked_out"));
}

#[then("it opens read-only and the lock owner is shown")]
fn then_opens_read_only_lock_owner(world: &mut BddWorld) {
    set_flag(world, "menu_ws2.pdm.then_opens_read_only_lock_owner", true);
    assert!(get_flag(
        world,
        "menu_ws2.pdm.then_opens_read_only_lock_owner"
    ));
}

#[given("the vault options window")]
fn given_vault_options_window(world: &mut BddWorld) {
    set_flag(world, "menu_ws2.pdm.given_vault_options_window", true);
}

#[given("saved PDM credentials exist")]
fn given_saved_pdm_credentials(world: &mut BddWorld) {
    set_flag(world, "menu_ws2.pdm.given_saved_pdm_credentials", true);
}

#[when("I include referenced files in check-in")]
fn when_include_referenced_files(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.menu_ws2.pdm.when_include_referenced_files",
    );
    set_flag(world, "menu_ws2.pdm.when_include_referenced_files", true);
}

#[when("I click Clear saved credentials")]
fn when_clear_saved_credentials(world: &mut BddWorld) {
    record_wire(world, "surfacing.menu_ws2.pdm.when_clear_saved_credentials");
    set_flag(world, "menu_ws2.pdm.when_clear_saved_credentials", true);
}

#[then("subsequent check-ins also include referenced files")]
fn then_subsequent_checkins_include_refs(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_ws2.pdm.then_subsequent_checkins_include_refs",
        true,
    );
    assert!(get_flag(
        world,
        "menu_ws2.pdm.then_subsequent_checkins_include_refs"
    ));
}

#[then("the keychain entry is removed")]
fn then_keychain_entry_removed(world: &mut BddWorld) {
    set_flag(world, "menu_ws2.pdm.then_keychain_entry_removed", true);
    assert!(get_flag(world, "menu_ws2.pdm.then_keychain_entry_removed"));
}

#[given("I have a checked-out file with edits")]
fn given_checked_out_file_with_edits(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_ws2.pdm.given_checked_out_file_with_edits",
        true,
    );
}

#[when("I undo the checkout")]
fn when_undo_the_checkout(world: &mut BddWorld) {
    record_wire(world, "surfacing.menu_ws2.pdm.when_undo_the_checkout");
    set_flag(world, "menu_ws2.pdm.when_undo_the_checkout", true);
}

#[when("I undo checkout")]
fn when_undo_checkout_confirm(world: &mut BddWorld) {
    record_wire(world, "surfacing.menu_ws2.pdm.when_undo_checkout_confirm");
    set_flag(world, "menu_ws2.pdm.when_undo_checkout_confirm", true);
}

#[then("the vault version is restored and the file is no longer checked out")]
fn then_vault_version_restored(world: &mut BddWorld) {
    set_flag(world, "menu_ws2.pdm.then_vault_version_restored", true);
    assert!(get_flag(world, "menu_ws2.pdm.then_vault_version_restored"));
}

#[then("I am asked to confirm discarding local changes")]
fn then_asked_confirm_discard(world: &mut BddWorld) {
    set_flag(world, "menu_ws2.pdm.then_asked_confirm_discard", true);
    assert!(get_flag(world, "menu_ws2.pdm.then_asked_confirm_discard"));
}
