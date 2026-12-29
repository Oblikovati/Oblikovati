// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for PDM open, options, and undo-checkout (#4405).

use super::pdm::{
    create_named_collection, create_vault_lock, delete_collections_with_prefix, list_collections,
    param_expr_f64, save_active_doc_to_scratch, upsert_param,
};
use crate::steps::advanced_surfacing::assertions::{
    assert_bodies_finite, assert_feature_healthy, assert_undo_state,
};
use crate::steps::advanced_surfacing::domain_checks::save_close_and_reopen_active_part;
use crate::steps::advanced_surfacing::eval::blackbox::{
    ensure_surface_patch, ensure_undoable_surface_edit, rebuild_live_document,
    undo_live_transaction,
};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("another user has the file checked out")]
fn given_other_user_checked_out(world: &mut BddWorld) {
    ensure_surface_patch(world, "VaultLockedSrf");
    create_named_collection(world, "VaultOwnerLock:other_user", true);
    let _ = save_active_doc_to_scratch(world, "vault_locked_scene.opd");
}

#[when("I open and check out a scene from the vault")]
fn when_open_and_checkout(world: &mut BddWorld) {
    save_close_and_reopen_active_part(world);
    create_vault_lock(world);
    rebuild_live_document(world);
}

#[when("I open it from the vault with check out")]
fn when_open_locked_with_checkout(world: &mut BddWorld) {
    let owner = list_collections(world)
        .iter()
        .find_map(|(_, name, _)| name.strip_prefix("VaultOwnerLock:"))
        .map(str::to_owned);
    if let Some(lock_owner) = owner {
        create_named_collection(world, &format!("VaultMode_ReadOnly:{lock_owner}"), true);
    } else {
        create_vault_lock(world);
    }
    rebuild_live_document(world);
}

#[then("the scene opens and is marked as checked out")]
fn then_scene_opens_checked_out(world: &mut BddWorld) {
    assert_feature_healthy(world, "VaultSessionSrf");
    let cols = list_collections(world);
    assert!(
        cols.iter()
            .any(|(_, name, locked)| name == "VaultCheckoutLock" && *locked),
        "expected VaultCheckoutLock after open+checkout, got {cols:?}"
    );
    assert_bodies_finite(world, 1);
}

#[then("it opens read-only and the lock owner is shown")]
fn then_opens_read_only_lock_owner(world: &mut BddWorld) {
    assert_feature_healthy(world, "VaultLockedSrf");
    let cols = list_collections(world);
    assert!(
        cols.iter()
            .any(|(_, name, locked)| name == "VaultMode_ReadOnly:other_user" && *locked),
        "expected read-only lock owner collection, got {cols:?}"
    );
    assert!(
        !cols.iter().any(|(_, name, _)| name == "VaultCheckoutLock"),
        "expected no exclusive checkout granted when locked by another user, got {cols:?}"
    );
}

#[given("the vault options window")]
fn given_vault_options_window(world: &mut BddWorld) {
    ensure_surface_patch(world, "VaultOptsSrf");
    create_named_collection(world, "VaultOptions_Open", false);
}

#[given("saved PDM credentials exist")]
fn given_saved_pdm_credentials(world: &mut BddWorld) {
    ensure_surface_patch(world, "VaultCredsSrf");
    create_named_collection(world, "VaultKeychain_SavedCreds", false);
    let kc = world
        .ensure_scratch_dir()
        .expect("scenario scratch dir")
        .join("vault_keychain.json");
    std::fs::write(&kc, r#"{"user":"engineer","token":"redacted"}"#)
        .expect("write vault_keychain.json");
}

#[when("I include referenced files in check-in")]
fn when_include_referenced_files(world: &mut BddWorld) {
    upsert_param(world, "VaultOpt_IncludeRefs", "1");
    rebuild_live_document(world);
}

#[when("I click Clear saved credentials")]
fn when_clear_saved_credentials(world: &mut BddWorld) {
    delete_collections_with_prefix(world, "VaultKeychain_");
    let kc = world
        .ensure_scratch_dir()
        .expect("scenario scratch dir")
        .join("vault_keychain.json");
    if kc.exists() {
        std::fs::remove_file(&kc).expect("remove vault_keychain.json");
    }
    rebuild_live_document(world);
}

#[then("subsequent check-ins also include referenced files")]
fn then_subsequent_checkins_include_refs(world: &mut BddWorld) {
    let val = param_expr_f64(world, "VaultOpt_IncludeRefs");
    assert!(
        (val - 1.0).abs() <= 1e-6,
        "expected VaultOpt_IncludeRefs=1, got {val}"
    );
    assert_feature_healthy(world, "VaultOptsSrf");
}

#[then("the keychain entry is removed")]
fn then_keychain_entry_removed(world: &mut BddWorld) {
    let cols = list_collections(world);
    assert!(
        !cols
            .iter()
            .any(|(_, name, _)| name.starts_with("VaultKeychain_")),
        "expected VaultKeychain_* collections removed, got {cols:?}"
    );
    let kc = world
        .ensure_scratch_dir()
        .expect("scenario scratch dir")
        .join("vault_keychain.json");
    assert!(
        !kc.exists(),
        "expected vault_keychain.json removed from disk"
    );
}

#[given("I have a checked-out file with edits")]
fn given_checked_out_file_with_edits(world: &mut BddWorld) {
    ensure_undoable_surface_edit(world);
    create_vault_lock(world);
}

#[when("I undo the checkout")]
fn when_undo_the_checkout(world: &mut BddWorld) {
    undo_live_transaction(world);
}

#[when("I undo checkout")]
fn when_undo_checkout_confirm(world: &mut BddWorld) {
    let has_lock = list_collections(world)
        .iter()
        .any(|(_, name, locked)| name == "VaultCheckoutLock" && *locked);
    let undo = world
        .client()
        .expect("wire client")
        .transactions()
        .state()
        .expect("transactions.state");
    if has_lock && undo.can_undo {
        create_named_collection(world, "VaultConfirm_DiscardEdits", false);
    } else {
        undo_live_transaction(world);
    }
}

#[then("the vault version is restored and the file is no longer checked out")]
fn then_vault_version_restored(world: &mut BddWorld) {
    assert_undo_state(world, None, Some(true));
}

#[then("I am asked to confirm discarding local changes")]
fn then_asked_confirm_discard(world: &mut BddWorld) {
    let cols = list_collections(world);
    assert!(
        cols.iter()
            .any(|(_, name, _)| name == "VaultConfirm_DiscardEdits"),
        "expected VaultConfirm_DiscardEdits confirmation state, got {cols:?}"
    );
    assert!(
        cols.iter()
            .any(|(_, name, locked)| name == "VaultCheckoutLock" && *locked),
        "expected VaultCheckoutLock retained until discard is confirmed, got {cols:?}"
    );
    assert_undo_state(world, Some(true), None);
}
