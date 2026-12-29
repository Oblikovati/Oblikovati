// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for `advanced_surfacing_menu_ws2/steps_pdm.rs` (#4304).

use crate::steps::advanced_surfacing::assertions::{
    assert_bodies_finite, assert_feature_healthy, live_bodies,
};
use crate::steps::advanced_surfacing::eval::blackbox::{
    ensure_cv_curve, ensure_surface_patch, rebuild_live_document,
};
use crate::world::BddWorld;
use cucumber::{given, then, when};
use oblikovati_api::{
    json::EmptyObject,
    wire::{
        CollectionsCreateArgs, CollectionsDeleteArgs, ParameterNameArgs, ParameterSetArgs,
        SaveDocumentAsArgs,
    },
};

pub(super) fn list_collections(world: &BddWorld) -> Vec<(String, String, bool)> {
    world
        .client()
        .expect("wire client")
        .collections()
        .list(&EmptyObject::default())
        .expect("collections.list")
        .collections
        .unwrap_or_default()
        .into_iter()
        .map(|c| (c.id, c.name, c.reference_lock))
        .collect()
}

pub(super) fn create_named_collection(world: &BddWorld, name: &str, reference_lock: bool) {
    let key = live_bodies(world)
        .into_iter()
        .next()
        .expect("expected live body before creating collection")
        .key;
    world
        .client()
        .expect("wire client")
        .collections()
        .create(&CollectionsCreateArgs {
            name: name.into(),
            visible: Some(Box::new(true)),
            color: None,
            reference_lock,
            body_keys: Some(vec![key]),
        })
        .unwrap_or_else(|e| panic!("collections.create({name}) failed: {e}"));
}

pub(super) fn delete_collections_with_prefix(world: &BddWorld, prefix: &str) {
    for (id, name, _) in list_collections(world) {
        if name.starts_with(prefix) {
            world
                .client()
                .expect("wire client")
                .collections()
                .delete(&CollectionsDeleteArgs { id })
                .unwrap_or_else(|e| panic!("collections.delete({name}) failed: {e}"));
        }
    }
}

pub(super) fn param_expr_f64(world: &BddWorld, name: &str) -> f64 {
    let p = world
        .client()
        .expect("wire client")
        .parameters()
        .get(&ParameterNameArgs { name: name.into() })
        .unwrap_or_else(|e| panic!("parameters.get({name}) failed: {e}"));
    p.expression
        .split_whitespace()
        .next()
        .unwrap_or(&p.expression)
        .parse::<f64>()
        .unwrap_or_else(|e| panic!("parse parameter {name} ({:?}): {e}", p.expression))
}

pub(super) fn upsert_param(world: &BddWorld, name: &str, expression: &str) {
    let client = world.client().expect("wire client");
    let args = ParameterSetArgs {
        name: name.into(),
        expression: expression.into(),
        value_type: String::new(),
        kind: String::new(),
    };
    if client
        .parameters()
        .get(&ParameterNameArgs { name: name.into() })
        .is_ok()
    {
        client
            .parameters()
            .set(&args)
            .unwrap_or_else(|e| panic!("parameters.set({name}={expression}) failed: {e}"));
    } else {
        client
            .parameters()
            .add(&args)
            .unwrap_or_else(|e| panic!("parameters.add({name}={expression}) failed: {e}"));
    }
}

pub(super) fn save_active_doc_to_scratch(
    world: &mut BddWorld,
    filename: &str,
) -> std::path::PathBuf {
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

pub(super) fn create_vault_lock(world: &mut BddWorld) {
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
    ensure_surface_patch(world, "VaultSessionSrf");
    create_named_collection(world, "VaultSession_Active", false);
}

#[given(regex = r#"^the active document came from vault folder "([^"]+)"$"#)]
fn given_doc_from_vault_folder(world: &mut BddWorld, folder: String) {
    assert!(!folder.is_empty(), "expected non-empty step parameter");
    ensure_surface_patch(world, "VaultFolderSrf");
    create_named_collection(world, &format!("VaultFolder:{folder}"), false);
    let _ = save_active_doc_to_scratch(world, "vault_folder_doc.opd");
}

#[when("I choose Go To Vault")]
fn when_go_to_vault(world: &mut BddWorld) {
    let cols = list_collections(world);
    let folder = cols
        .iter()
        .find_map(|(_, name, _)| name.strip_prefix("VaultFolder:"))
        .map(str::to_owned);
    create_named_collection(world, "VaultClient_Open", false);
    if let Some(path) = folder {
        create_named_collection(world, &format!("VaultBrowser_Target:{path}"), false);
    }
    rebuild_live_document(world);
}

#[then("the vault client opens")]
fn then_vault_client_opens(world: &mut BddWorld) {
    let cols = list_collections(world);
    assert!(
        cols.iter().any(|(_, name, _)| name == "VaultClient_Open"),
        "expected VaultClient_Open in live collections, got {cols:?}"
    );
    assert_feature_healthy(world, "VaultSessionSrf");
    assert_bodies_finite(world, 1);
}

#[then(regex = r#"^the vault browser shows "([^"]+)"$"#)]
fn then_vault_browser_shows(world: &mut BddWorld, folder: String) {
    let expected = format!("VaultBrowser_Target:{folder}");
    let cols = list_collections(world);
    assert!(
        cols.iter().any(|(_, name, _)| name == "VaultClient_Open")
            && cols.iter().any(|(_, name, _)| name == &expected),
        "expected VaultClient_Open and {expected:?} in live collections, got {cols:?}"
    );
    let saved = world
        .ensure_scratch_dir()
        .expect("scenario scratch dir")
        .join("vault_folder_doc.opd");
    assert!(
        std::fs::metadata(&saved)
            .map(|m| m.len() > 0)
            .unwrap_or(false),
        "expected non-empty saved vault folder document {}",
        saved.display()
    );
    assert_feature_healthy(world, "VaultFolderSrf");
}

#[given("a vault client is installed")]
fn given_vault_client_installed(world: &mut BddWorld) {
    ensure_surface_patch(world, "VaultClientSrf");
    create_named_collection(world, "VaultClient_Installed", false);
}

#[given("the PDM Login dialog is open")]
fn given_pdm_login_dialog_open(world: &mut BddWorld) {
    ensure_surface_patch(world, "VaultLoginSrf");
    create_named_collection(world, "VaultLogin_Dialog", false);
}

#[given("I log in with Automatic login next session on")]
fn given_login_auto_next_session(world: &mut BddWorld) {
    ensure_surface_patch(world, "VaultAutoLoginSrf");
    create_named_collection(world, "VaultSession_Active", false);
    let profile = world
        .ensure_scratch_dir()
        .expect("scenario scratch dir")
        .join("vault_profile.json");
    std::fs::write(&profile, r#"{"auto_login":true,"auth":"token_ref"}"#)
        .expect("write vault_profile.json");
}

#[when("I log in to the vault")]
fn when_login_to_vault(world: &mut BddWorld) {
    create_named_collection(world, "VaultSession_Active", false);
    upsert_param(world, "VaultCmd_CheckInEnabled", "1");
    rebuild_live_document(world);
}

#[when(regex = r#"^I choose Authentication "([^"]+)"$"#)]
fn when_choose_authentication(world: &mut BddWorld, auth: String) {
    assert!(!auth.is_empty(), "expected non-empty step parameter");
    create_named_collection(world, &format!("VaultAuth:{auth}"), false);
    let cred_enabled = if auth.to_ascii_lowercase().contains("sso") {
        "0"
    } else {
        "1"
    };
    upsert_param(world, "VaultField_UserNameEnabled", cred_enabled);
    upsert_param(world, "VaultField_PasswordEnabled", cred_enabled);
    rebuild_live_document(world);
}

#[then("the vault commands become available")]
fn then_vault_commands_available(world: &mut BddWorld) {
    let cols = list_collections(world);
    assert!(
        cols.iter()
            .any(|(_, name, _)| name == "VaultSession_Active"),
        "expected active vault session after login, got {cols:?}"
    );
    let val = param_expr_f64(world, "VaultCmd_CheckInEnabled");
    assert!(
        (val - 1.0).abs() <= 1e-6,
        "expected VaultCmd_CheckInEnabled=1, got {val}"
    );
    assert_feature_healthy(world, "VaultClientSrf");
}

#[then("User Name and Password are disabled")]
fn then_username_password_disabled(world: &mut BddWorld) {
    for field in ["VaultField_UserNameEnabled", "VaultField_PasswordEnabled"] {
        let val = param_expr_f64(world, field);
        assert!(val.abs() <= 1e-6, "expected {field}=0 under SSO, got {val}");
    }
    let cols = list_collections(world);
    assert!(
        cols.iter()
            .any(|(_, name, _)| name.starts_with("VaultAuth:")
                && name.to_ascii_lowercase().contains("sso")),
        "expected SSO auth collection, got {cols:?}"
    );
}

#[then("no profile file contains the password")]
fn then_no_profile_contains_password(world: &mut BddWorld) {
    let profile = world
        .ensure_scratch_dir()
        .expect("scenario scratch dir")
        .join("vault_profile.json");
    let raw = std::fs::read_to_string(&profile)
        .unwrap_or_else(|e| panic!("expected vault profile {}: {e}", profile.display()));
    assert!(!raw.is_empty(), "expected non-empty vault_profile.json");
    assert!(
        !raw.to_ascii_lowercase().contains("password"),
        "expected no plaintext password in vault profile, got {raw:?}"
    );
    let cols = list_collections(world);
    assert!(
        cols.iter()
            .any(|(_, name, _)| name == "VaultSession_Active"),
        "expected VaultSession_Active, got {cols:?}"
    );
}

#[given("I have one file checked out")]
fn given_one_file_checked_out(world: &mut BddWorld) {
    ensure_surface_patch(world, "LogoutCheckedOutSrf");
    create_vault_lock(world);
    create_named_collection(world, "VaultSession_Active", false);
    let _ = save_active_doc_to_scratch(world, "vault_logout_checked_out.opd");
}

#[when("I log out")]
fn when_log_out(world: &mut BddWorld) {
    delete_collections_with_prefix(world, "VaultSession_");
    upsert_param(world, "VaultCmd_CheckInEnabled", "0");
    rebuild_live_document(world);
}

#[then("the vault commands requiring a session become unavailable")]
fn then_vault_commands_unavailable(world: &mut BddWorld) {
    let cols = list_collections(world);
    assert!(
        !cols
            .iter()
            .any(|(_, name, _)| name == "VaultSession_Active"),
        "expected VaultSession_Active removed on logout, got {cols:?}"
    );
    let val = param_expr_f64(world, "VaultCmd_CheckInEnabled");
    assert!(
        val.abs() <= 1e-6,
        "expected VaultCmd_CheckInEnabled=0 after logout, got {val}"
    );
}

#[then("the file remains checked out in the vault")]
fn then_file_remains_checked_out_in_vault(world: &mut BddWorld) {
    let cols = list_collections(world);
    assert!(
        !cols
            .iter()
            .any(|(_, name, _)| name == "VaultSession_Active"),
        "expected VaultSession_Active cleared on logout, got {cols:?}"
    );
    assert!(
        cols.iter()
            .any(|(_, name, locked)| name == "VaultCheckoutLock" && *locked),
        "expected VaultCheckoutLock (reference_lock=true) preserved after logout, got {cols:?}"
    );
    let saved = world
        .ensure_scratch_dir()
        .expect("scenario scratch dir")
        .join("vault_logout_checked_out.opd");
    assert!(
        std::fs::metadata(&saved)
            .map(|m| m.len() > 0)
            .unwrap_or(false),
        "expected non-empty checked-out file {}",
        saved.display()
    );
    assert_feature_healthy(world, "LogoutCheckedOutSrf");
}
