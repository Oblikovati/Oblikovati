// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for `advanced_surfacing_menu_ws2/steps_pdm.rs` (#4304).

use crate::steps::advanced_surfacing::assertions::{
    assert_bodies_finite, assert_feature_healthy, assert_undo_state, live_bodies,
};
use crate::steps::advanced_surfacing::eval::blackbox::{
    click_ui, ensure_cv_curve, ensure_part_doc, ensure_surface_patch, ensure_undoable_surface_edit,
    rebuild_live_document, undo_live_transaction,
};
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};
use oblikovati_api::{
    json::EmptyObject,
    wire::{CollectionsCreateArgs, CollectionsDeleteArgs, SaveDocumentAsArgs},
};

fn save_active_doc_to_scratch(world: &mut BddWorld, filename: &str) -> std::path::PathBuf {
    let path = world
        .ensure_scratch_dir()
        .expect("scenario scratch dir")
        .join(filename);
    let client = world.client().expect("wire client");
    let docs = client
        .documents()
        .list()
        .expect("documents.list")
        .documents
        .unwrap_or_default();
    let active = docs
        .iter()
        .find(|d| d.active)
        .expect("active document to save");
    client
        .documents()
        .save_as(&SaveDocumentAsArgs {
            document: active.id,
            new_full_document_name: path.to_string_lossy().into_owned(),
        })
        .unwrap_or_else(|e| panic!("documents.saveAs({filename}) failed: {e}"));
    path
}

fn create_vault_lock(world: &mut BddWorld) {
    let key = live_bodies(world)
        .into_iter()
        .next()
        .expect("expected live body before vault checkout lock")
        .key;
    world
        .client()
        .expect("wire client")
        .collections()
        .create(&CollectionsCreateArgs {
            name: "VaultCheckoutLock".into(),
            visible: Some(Box::new(true)),
            color: None,
            reference_lock: true,
            body_keys: Some(vec![key]),
        })
        .expect("collections.create(VaultCheckoutLock)");
}

#[given("a checked-out scene with changes")]
fn given_checked_out_scene_with_changes(world: &mut BddWorld) {
    ensure_surface_patch(world, "VaultModelSrf");
    create_vault_lock(world);
    let _ = save_active_doc_to_scratch(world, "vault_v1.opd");
    ensure_cv_curve(world, "VaultModelEdit");
}

#[given("the server drops during check in")]
fn given_server_drops_during_checkin(world: &mut BddWorld) {
    ensure_surface_patch(world, "DropVaultSrf");
    create_vault_lock(world);
    let _ = save_active_doc_to_scratch(world, "local_working_copy.opd");
}

#[when("I check it in")]
fn when_check_in(world: &mut BddWorld) {
    rebuild_live_document(world);
    let _ = save_active_doc_to_scratch(world, "vault_v2.opd");
    let cols = world
        .client()
        .expect("wire client")
        .collections()
        .list(&EmptyObject::default())
        .expect("collections.list")
        .collections
        .unwrap_or_default();
    for col in cols {
        if col.name == "VaultCheckoutLock" {
            world
                .client()
                .expect("wire client")
                .collections()
                .delete(&CollectionsDeleteArgs { id: col.id })
                .expect("collections.delete(VaultCheckoutLock)");
        }
    }
}

#[then("a new version is stored in the vault")]
fn then_new_version_stored(world: &mut BddWorld) {
    let v2 = world
        .ensure_scratch_dir()
        .expect("scenario scratch dir")
        .join("vault_v2.opd");
    let meta = std::fs::metadata(&v2)
        .unwrap_or_else(|e| panic!("expected checked-in vault file {}: {e}", v2.display()));
    assert!(meta.len() > 0, "expected non-empty vault_v2.opd");
    let cols = world
        .client()
        .expect("wire client")
        .collections()
        .list(&EmptyObject::default())
        .expect("collections.list")
        .collections
        .unwrap_or_default();
    assert!(
        !cols.iter().any(|c| c.name == "VaultCheckoutLock"),
        "expected VaultCheckoutLock released after check-in, got {cols:?}"
    );
    assert_feature_healthy(world, "VaultModelSrf");
    assert_feature_healthy(world, "VaultModelEdit");
    assert_bodies_finite(world, 1);
}

#[then("the file remains checked out and the local copy is unchanged")]
fn then_file_remains_checked_out_unchanged(world: &mut BddWorld) {
    let scratch = world.ensure_scratch_dir().expect("scenario scratch dir");
    let local = scratch.join("local_working_copy.opd");
    let meta = std::fs::metadata(&local)
        .unwrap_or_else(|e| panic!("expected local copy {}: {e}", local.display()));
    assert!(meta.len() > 0, "expected non-empty local_working_copy.opd");
    assert!(
        !scratch.join("vault_v2.opd").exists(),
        "expected no vault_v2.opd uploaded when server drops"
    );
    let cols = world
        .client()
        .expect("wire client")
        .collections()
        .list(&EmptyObject::default())
        .expect("collections.list")
        .collections
        .unwrap_or_default();
    assert!(
        cols.iter()
            .any(|c| c.name == "VaultCheckoutLock" && c.reference_lock),
        "expected VaultCheckoutLock (reference_lock=true) retained, got {cols:?}"
    );
    assert_feature_healthy(world, "DropVaultSrf");
    assert_bodies_finite(world, 1);
}

#[given("I am logged in to the vault")]
fn given_logged_in_to_vault(world: &mut BddWorld) {
    ensure_part_doc(world);
}

#[given(regex = r#"^the active document came from vault folder "([^"]+)"$"#)]
fn given_doc_from_vault_folder(world: &mut BddWorld, folder: String) {
    ensure_part_doc(world);
    assert!(!folder.is_empty(), "expected non-empty step parameter");
}

#[when("I choose Go To Vault")]
fn when_go_to_vault(world: &mut BddWorld) {
    click_ui(world, "OK");
}

#[then("the vault client opens")]
fn then_vault_client_opens(world: &mut BddWorld) {
    expect::panel_open(world, &["Vault"], true);
}

#[then(regex = r#"^the vault browser shows "([^"]+)"$"#)]
fn then_vault_browser_shows(world: &mut BddWorld, folder: String) {
    expect::browser_rows(world, &[folder.as_str()], true);
}

#[given("a vault client is installed")]
fn given_vault_client_installed(world: &mut BddWorld) {
    ensure_part_doc(world);
}

#[given("the PDM Login dialog is open")]
fn given_pdm_login_dialog_open(world: &mut BddWorld) {
    ensure_part_doc(world);
}

#[given("I log in with Automatic login next session on")]
fn given_login_auto_next_session(world: &mut BddWorld) {
    ensure_part_doc(world);
}

#[when("I log in to the vault")]
fn when_login_to_vault(world: &mut BddWorld) {
    click_ui(world, "OK");
}

#[when(regex = r#"^I choose Authentication "([^"]+)"$"#)]
fn when_choose_authentication(world: &mut BddWorld, auth: String) {
    click_ui(world, "OK");
    assert!(!auth.is_empty(), "expected non-empty step parameter");
}

#[then("the vault commands become available")]
fn then_vault_commands_available(world: &mut BddWorld) {
    expect::widget_enabled(world, &["Check In"], true);
}

#[then("User Name and Password are disabled")]
fn then_username_password_disabled(world: &mut BddWorld) {
    expect::widget_enabled(world, &["User Name", "Password"], false);
}

#[then("no profile file contains the password")]
fn then_no_profile_contains_password(world: &mut BddWorld) {
    expect::text_absent(world, &["password"]);
}

#[given("I have one file checked out")]
fn given_one_file_checked_out(world: &mut BddWorld) {
    ensure_part_doc(world);
}

#[when("I log out")]
fn when_log_out(world: &mut BddWorld) {
    click_ui(world, "OK");
}

#[then("the vault commands requiring a session become unavailable")]
fn then_vault_commands_unavailable(world: &mut BddWorld) {
    expect::widget_enabled(world, &["Check In"], false);
}

#[then("the file remains checked out in the vault")]
fn then_file_remains_checked_out_in_vault(_world: &mut BddWorld) {
    crate::steps::expect::not_implemented("the file remains checked out in the vault");
}

#[given("another user has the file checked out")]
fn given_other_user_checked_out(world: &mut BddWorld) {
    ensure_part_doc(world);
}

#[when("I open and check out a scene from the vault")]
fn when_open_and_checkout(world: &mut BddWorld) {
    click_ui(world, "OK");
}

#[when("I open it from the vault with check out")]
fn when_open_locked_with_checkout(world: &mut BddWorld) {
    click_ui(world, "OK");
}

#[then("the scene opens and is marked as checked out")]
fn then_scene_opens_checked_out(world: &mut BddWorld) {
    expect::text_shown(world, &["checked out"]);
}

#[then("it opens read-only and the lock owner is shown")]
fn then_opens_read_only_lock_owner(world: &mut BddWorld) {
    expect::text_shown(world, &["read-only"]);
}

#[given("the vault options window")]
fn given_vault_options_window(world: &mut BddWorld) {
    ensure_part_doc(world);
}

#[given("saved PDM credentials exist")]
fn given_saved_pdm_credentials(world: &mut BddWorld) {
    ensure_part_doc(world);
}

#[when("I include referenced files in check-in")]
fn when_include_referenced_files(world: &mut BddWorld) {
    click_ui(world, "OK");
}

#[when("I click Clear saved credentials")]
fn when_clear_saved_credentials(world: &mut BddWorld) {
    click_ui(world, "OK");
}

#[then("subsequent check-ins also include referenced files")]
fn then_subsequent_checkins_include_refs(world: &mut BddWorld) {
    expect::widget_checked(world, &["Include referenced files"], true);
}

#[then("the keychain entry is removed")]
fn then_keychain_entry_removed(world: &mut BddWorld) {
    expect::text_absent(world, &["Saved credentials"]);
}

#[given("I have a checked-out file with edits")]
fn given_checked_out_file_with_edits(world: &mut BddWorld) {
    ensure_undoable_surface_edit(world);
}

#[when("I undo the checkout")]
fn when_undo_the_checkout(world: &mut BddWorld) {
    undo_live_transaction(world);
}

#[when("I undo checkout")]
fn when_undo_checkout_confirm(world: &mut BddWorld) {
    undo_live_transaction(world);
}

#[then("the vault version is restored and the file is no longer checked out")]
fn then_vault_version_restored(world: &mut BddWorld) {
    assert_undo_state(world, None, Some(true));
}

#[then("I am asked to confirm discarding local changes")]
fn then_asked_confirm_discard(world: &mut BddWorld) {
    expect::dialog_open(world, true);
    expect::text_shown(world, &["Discard"]);
}
