// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for `advanced_surfacing_menu_ws2/steps_pdm.rs` (#4304).

use crate::{
    steps::{
        advanced_surfacing::{
            assertions::assert_feature_healthy,
            audit::notes::{recall, remember},
            edit_panel::set_open_choice,
            eval::blackbox::ensure_cv_curve,
            shared::{click_ui_widget, start_named_tool},
            tool_windows::{enter, fill_tool, open_tool, window_opens},
        },
        expect,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};
use std::path::{Path, PathBuf};

const VAULT_USER: &str = "engineer";
const VAULT_PASSWORD: &str = "Vault-Secret-4405";
/// The commands that need a session of the vault.
const SESSION_COMMANDS: [&str; 2] = ["PDM Check In", "Open from PDM Vault"];

pub(super) fn log_in_to_vault(world: &mut BddWorld) {
    let account = [("User Name", VAULT_USER), ("Password", VAULT_PASSWORD)];
    fill_tool(world, "PDM Log In", &account);
}

/// Log in, open the first scene of the vault, and check it out.
pub(super) fn check_out_from_vault(world: &mut BddWorld) {
    log_in_to_vault(world);
    open_first_with_check_out(world);
    expect::text_shown(world, &["Checked out"]);
}

pub(super) fn open_first_with_check_out(world: &mut BddWorld) {
    open_tool(world, "Open from PDM Vault");
    click_ui_widget(world, "Check Out");
    click_ui_widget(world, "Open");
}

/// The version of the active file that the window of the vault shows.
fn vault_version(world: &mut BddWorld) -> f64 {
    open_tool(world, "Go To PDM Vault");
    let version = expect::number_in_field(world, "Version");
    click_ui_widget(world, "Close");
    version
}

/// Each file below `folder` with its text.
fn texts_below(folder: &Path) -> Vec<(PathBuf, String)> {
    let entries = std::fs::read_dir(folder);
    let entries = entries.unwrap_or_else(|e| panic!("read {}: {e}", folder.display()));
    let paths = entries.map(|entry| entry.expect("folder entry").path());
    paths.flat_map(|path| texts_of(&path)).collect()
}

fn texts_of(path: &Path) -> Vec<(PathBuf, String)> {
    if path.is_dir() {
        return texts_below(path);
    }
    let bytes = std::fs::read(path).unwrap_or_else(|e| panic!("read {}: {e}", path.display()));
    vec![(path.into(), String::from_utf8_lossy(&bytes).into_owned())]
}

#[given("a checked-out scene with changes")]
fn given_checked_out_scene_with_changes(world: &mut BddWorld) {
    check_out_from_vault(world);
    ensure_cv_curve(world, "VaultModelEdit");
    let version = vault_version(world);
    remember(world, "vault-version", &[version]);
}

#[given("the server drops during check in")]
fn given_server_drops_during_checkin(world: &mut BddWorld) {
    check_out_from_vault(world);
    ensure_cv_curve(world, "VaultModelEdit");
    start_named_tool(world, "PDM Check In");
    expect::text_shown(world, &["connection lost"]);
}

#[when("I check it in")]
fn when_check_in(world: &mut BddWorld) {
    open_tool(world, "PDM Check In");
    click_ui_widget(world, "OK");
}

#[then("a new version is stored in the vault")]
fn then_new_version_stored(world: &mut BddWorld) {
    let before = recall(world, "vault-version")[0];
    let stored = vault_version(world);
    assert_eq!(stored, before + 1.0, "version of the file in the vault");
}

#[then("the file remains checked out and the local copy is unchanged")]
fn then_file_remains_checked_out_unchanged(world: &mut BddWorld) {
    assert_feature_healthy(world, "VaultModelEdit");
    open_tool(world, "Go To PDM Vault");
    expect::text_shown(world, &["Checked out"]);
}

#[given("I am logged in to the vault")]
fn given_logged_in_to_vault(world: &mut BddWorld) {
    log_in_to_vault(world);
}

#[given(regex = r#"^the active document came from vault folder "([^"]+)"$"#)]
fn given_doc_from_vault_folder(world: &mut BddWorld, folder: String) {
    open_tool(world, "Open from PDM Vault");
    enter(world, "Folder", &folder);
    click_ui_widget(world, "Open");
}

#[when("I choose Go To Vault")]
fn when_go_to_vault(world: &mut BddWorld) {
    start_named_tool(world, "Go To PDM Vault");
}

#[then("the vault client opens")]
fn then_vault_client_opens(world: &mut BddWorld) {
    window_opens(world, &["Vault"]);
}

#[then(regex = r#"^the vault browser shows "([^"]+)"$"#)]
fn then_vault_browser_shows(world: &mut BddWorld, folder: String) {
    window_opens(world, &["Vault"]);
    expect::field_value(world, "Folder", &folder);
}

#[given("a vault client is installed")]
fn given_vault_client_installed(world: &mut BddWorld) {
    expect::widget_enabled(world, &["PDM Log In"], true);
}

#[given("the PDM Login dialog is open")]
fn given_pdm_login_dialog_open(world: &mut BddWorld) {
    open_tool(world, "PDM Log In");
}

#[given("I log in with Automatic login next session on")]
fn given_login_auto_next_session(world: &mut BddWorld) {
    open_tool(world, "PDM Log In");
    click_ui_widget(world, "Automatic login next session");
    enter(world, "User Name", VAULT_USER);
    enter(world, "Password", VAULT_PASSWORD);
    click_ui_widget(world, "OK");
    expect::widget_enabled(world, &["PDM Log Out"], true);
}

#[when("I log in to the vault")]
fn when_login_to_vault(world: &mut BddWorld) {
    log_in_to_vault(world);
}

#[when(regex = r#"^I choose Authentication "([^"]+)"$"#)]
fn when_choose_authentication(world: &mut BddWorld, auth: String) {
    set_open_choice(world, "Authentication", &auth);
}

#[then("the vault commands become available")]
fn then_vault_commands_available(world: &mut BddWorld) {
    expect::widget_enabled(world, &SESSION_COMMANDS, true);
}

#[then("User Name and Password are disabled")]
fn then_username_password_disabled(world: &mut BddWorld) {
    for field in ["User Name", "Password"] {
        expect::field_enabled(world, field, false);
    }
}

#[then("no profile file contains the password")]
fn then_no_profile_contains_password(world: &mut BddWorld) {
    let process = world.process.as_ref().expect("live application");
    let folder = process
        .config_dir()
        .expect("profile folder of the scenario");
    let texts = texts_below(folder);
    assert!(!texts.is_empty(), "no profile file in {}", folder.display());
    let holds = |(_, text): &&(PathBuf, String)| text.contains(VAULT_PASSWORD);
    let found = texts.iter().find(holds).map(|(path, _)| path);
    assert!(found.is_none(), "the password is in the file {found:?}");
}

#[given("I have one file checked out")]
fn given_one_file_checked_out(world: &mut BddWorld) {
    check_out_from_vault(world);
}

#[when("I log out")]
fn when_log_out(world: &mut BddWorld) {
    start_named_tool(world, "PDM Log Out");
}

#[then("the vault commands requiring a session become unavailable")]
fn then_vault_commands_unavailable(world: &mut BddWorld) {
    expect::widget_enabled(world, &SESSION_COMMANDS, false);
}

#[then("the file remains checked out in the vault")]
fn then_file_remains_checked_out_in_vault(world: &mut BddWorld) {
    log_in_to_vault(world);
    open_tool(world, "Go To PDM Vault");
    expect::text_shown(world, &["Checked out"]);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_texts_of_a_folder_include_its_subfolders() {
        let folder = tempfile::tempdir().expect("temporary folder");
        let inner = folder.path().join("vault");
        std::fs::create_dir(&inner).expect("create the subfolder");
        std::fs::write(inner.join("login.json"), VAULT_PASSWORD).expect("write the file");
        let texts = texts_below(folder.path());
        assert_eq!(texts, [(inner.join("login.json"), VAULT_PASSWORD.into())]);
    }
}
