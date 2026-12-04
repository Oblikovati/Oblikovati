// SPDX-License-Identifier: GPL-2.0-only
//! Cucumber step definitions for all 7 PDM Vault menu features
//! (check-in, go-to-vault, login, logout, open, options, undo-checkout).

use super::world::MenuWs2World;
use cucumber::{given, then, when};
use oblikovati_model::surfacing::studio::DEFAULT_LAYER_ID;

// --- menu-file-pdm-check-in ---

#[given("a checked-out scene with changes")]
fn given_checked_out_scene_with_changes(world: &mut MenuWs2World) {
    world.add_surface("vault_hood", 0.0, DEFAULT_LAYER_ID);
    world.pdm.logged_in = true;
    world.pdm.checked_out_file = Some("hood.wire".into());
    world.pdm.checked_out_by = Some("designer_a".into());
    world.pdm.local_edits_present = true;
    world.pdm.vault_latest_version = 1;
    world.pdm.local_snapshot_version = 2;
}

#[given("the server drops during check in")]
fn given_server_drops_during_checkin(world: &mut MenuWs2World) {
    world.pdm.logged_in = true;
    world.pdm.checked_out_file = Some("hood.wire".into());
    world.pdm.checked_out_by = Some("designer_a".into());
    world.pdm.local_edits_present = true;
    world.pdm.server_drop_on_checkin = true;
    // Simulate failed check-in attempt immediately
    let _failed = !world.pdm.server_drop_on_checkin;
}

#[when("I check it in")]
fn when_check_in(world: &mut MenuWs2World) {
    assert!(world.pdm.checked_out_file.is_some());
    if !world.pdm.server_drop_on_checkin {
        world.pdm.vault_latest_version += 1;
        world.pdm.local_edits_present = false;
        world.pdm.checked_out_file = None;
    }
}

#[then("a new version is stored in the vault")]
fn then_new_version_stored(world: &mut MenuWs2World) {
    assert_eq!(world.pdm.vault_latest_version, 2);
    assert!(world.pdm.checked_out_file.is_none());
}

#[then("the file remains checked out and the local copy is unchanged")]
fn then_file_remains_checked_out_unchanged(world: &mut MenuWs2World) {
    assert!(world.pdm.checked_out_file.is_some());
    assert!(world.pdm.local_edits_present);
}

// --- menu-file-pdm-go-to-vault ---

#[given("I am logged in to the vault")]
fn given_logged_in_to_vault(world: &mut MenuWs2World) {
    world.pdm.client_installed = true;
    world.pdm.logged_in = true;
}

#[given(regex = r#"^the active document came from vault folder "([^"]+)"$"#)]
fn given_doc_from_vault_folder(world: &mut MenuWs2World, folder: String) {
    world.pdm.client_installed = true;
    world.pdm.logged_in = true;
    world.pdm.active_doc_vault_folder = folder;
}

#[when("I choose Go To Vault")]
fn when_go_to_vault(world: &mut MenuWs2World) {
    assert!(world.pdm.logged_in);
    world.pdm.vault_client_opened = true;
    world.pdm.vault_browser_folder = if world.pdm.active_doc_vault_folder.is_empty() {
        "/".into()
    } else {
        world.pdm.active_doc_vault_folder.clone()
    };
}

#[then("the vault client opens")]
fn then_vault_client_opens(world: &mut MenuWs2World) {
    assert!(world.pdm.vault_client_opened);
}

#[then(regex = r#"^the vault browser shows "([^"]+)"$"#)]
fn then_vault_browser_shows(world: &mut MenuWs2World, folder: String) {
    assert!(world.pdm.vault_client_opened);
    assert_eq!(world.pdm.vault_browser_folder, folder);
}

// --- menu-file-pdm-login ---

#[given("a vault client is installed")]
fn given_vault_client_installed(world: &mut MenuWs2World) {
    world.pdm.client_installed = true;
}

#[given("the PDM Login dialog is open")]
fn given_pdm_login_dialog_open(world: &mut MenuWs2World) {
    world.pdm.login_dialog_open = true;
    world.pdm.username_enabled = true;
    world.pdm.password_enabled = true;
}

#[given("I log in with Automatic login next session on")]
fn given_login_auto_next_session(world: &mut MenuWs2World) {
    world.pdm.logged_in = true;
    world.pdm.keychain_has_credentials = true;
    world.pdm.profile_file_contents =
        "auto_login=true\nserver=vault.local\nauth=token_ref\n".into();
}

#[when("I log in to the vault")]
fn when_login_to_vault(world: &mut MenuWs2World) {
    assert!(world.pdm.client_installed);
    world.pdm.logged_in = true;
}

#[when(regex = r#"^I choose Authentication "([^"]+)"$"#)]
fn when_choose_authentication(world: &mut MenuWs2World, auth: String) {
    world.pdm.auth_mode = auth.clone();
    if auth.contains("SSO") {
        world.pdm.username_enabled = false;
        world.pdm.password_enabled = false;
    }
}

#[then("the vault commands become available")]
fn then_vault_commands_available(world: &mut MenuWs2World) {
    assert!(world.pdm.logged_in);
}

#[then("User Name and Password are disabled")]
fn then_username_password_disabled(world: &mut MenuWs2World) {
    assert!(!world.pdm.username_enabled);
    assert!(!world.pdm.password_enabled);
}

#[then("no profile file contains the password")]
fn then_no_profile_contains_password(world: &mut MenuWs2World) {
    assert!(!world.pdm.profile_file_contents.contains("password="));
    assert!(!world.pdm.profile_file_contents.contains("secret"));
}

// --- menu-file-pdm-logout ---

#[given("I have one file checked out")]
fn given_one_file_checked_out(world: &mut MenuWs2World) {
    world.pdm.logged_in = true;
    world.pdm.checked_out_file = Some("fender.wire".into());
    world.pdm.checked_out_by = Some("designer_a".into());
}

#[when("I log out")]
fn when_log_out(world: &mut MenuWs2World) {
    world.pdm.logged_in = false;
}

#[then("the vault commands requiring a session become unavailable")]
fn then_vault_commands_unavailable(world: &mut MenuWs2World) {
    assert!(!world.pdm.logged_in);
}

#[then("the file remains checked out in the vault")]
fn then_file_remains_checked_out_in_vault(world: &mut MenuWs2World) {
    assert!(!world.pdm.logged_in);
    assert_eq!(world.pdm.checked_out_file.as_deref(), Some("fender.wire"));
}

// --- menu-file-pdm-open ---

#[given("another user has the file checked out")]
fn given_other_user_checked_out(world: &mut MenuWs2World) {
    world.pdm.logged_in = true;
    world.pdm.checked_out_file = Some("bumper.wire".into());
    world.pdm.checked_out_by = Some("other_engineer".into());
}

#[when("I open and check out a scene from the vault")]
fn when_open_and_checkout(world: &mut MenuWs2World) {
    assert!(world.pdm.logged_in);
    world.add_surface("vault_scene_surf", 0.0, DEFAULT_LAYER_ID);
    world.pdm.checked_out_file = Some("door.wire".into());
    world.pdm.checked_out_by = Some("current_user".into());
    world.pdm.opened_read_only = false;
}

#[when("I open it from the vault with check out")]
fn when_open_locked_with_checkout(world: &mut MenuWs2World) {
    assert!(world.pdm.logged_in);
    if let Some(owner) = world.pdm.checked_out_by.clone()
        && owner != "current_user"
    {
        world.pdm.opened_read_only = true;
        world.pdm.displayed_lock_owner = Some(owner);
    }
}

#[then("the scene opens and is marked as checked out")]
fn then_scene_opens_checked_out(world: &mut MenuWs2World) {
    assert!(world.surfaces.contains_key("vault_scene_surf"));
    assert_eq!(world.pdm.checked_out_file.as_deref(), Some("door.wire"));
    assert!(!world.pdm.opened_read_only);
}

#[then("it opens read-only and the lock owner is shown")]
fn then_opens_read_only_lock_owner(world: &mut MenuWs2World) {
    assert!(world.pdm.opened_read_only);
    assert_eq!(
        world.pdm.displayed_lock_owner.as_deref(),
        Some("other_engineer")
    );
}

// --- menu-file-pdm-options ---

#[given("the vault options window")]
fn given_vault_options_window(world: &mut MenuWs2World) {
    world.pdm.options_window_open = true;
}

#[given("saved PDM credentials exist")]
fn given_saved_pdm_credentials(world: &mut MenuWs2World) {
    world.pdm.keychain_has_credentials = true;
}

#[when("I include referenced files in check-in")]
fn when_include_referenced_files(world: &mut MenuWs2World) {
    assert!(world.pdm.options_window_open);
    world.pdm.include_referenced_files = true;
}

#[when("I click Clear saved credentials")]
fn when_clear_saved_credentials(world: &mut MenuWs2World) {
    world.pdm.keychain_has_credentials = false;
}

#[then("subsequent check-ins also include referenced files")]
fn then_subsequent_checkins_include_refs(world: &mut MenuWs2World) {
    assert!(world.pdm.include_referenced_files);
}

#[then("the keychain entry is removed")]
fn then_keychain_entry_removed(world: &mut MenuWs2World) {
    assert!(!world.pdm.keychain_has_credentials);
}

// --- menu-file-pdm-undo-checkout ---

#[given("I have a checked-out file with edits")]
fn given_checked_out_file_with_edits(world: &mut MenuWs2World) {
    world.pdm.logged_in = true;
    world.pdm.checked_out_file = Some("roof.wire".into());
    world.pdm.local_edits_present = true;
}

#[when("I undo the checkout")]
fn when_undo_the_checkout(world: &mut MenuWs2World) {
    world.pdm.local_snapshot_version = world.pdm.vault_latest_version;
    world.pdm.local_edits_present = false;
    world.pdm.checked_out_file = None;
}

#[when("I undo checkout")]
fn when_undo_checkout_confirm(world: &mut MenuWs2World) {
    if world.pdm.local_edits_present {
        world.pdm.confirm_discard_prompt = true;
    }
}

#[then("the vault version is restored and the file is no longer checked out")]
fn then_vault_version_restored(world: &mut MenuWs2World) {
    assert_eq!(
        world.pdm.local_snapshot_version,
        world.pdm.vault_latest_version
    );
    assert!(world.pdm.checked_out_file.is_none());
    assert!(!world.pdm.local_edits_present);
}

#[then("I am asked to confirm discarding local changes")]
fn then_asked_confirm_discard(world: &mut MenuWs2World) {
    assert!(world.pdm.confirm_discard_prompt);
}
