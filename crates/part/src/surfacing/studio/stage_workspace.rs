// SPDX-License-Identifier: GPL-2.0-only
//! Studio multi-stage workspace, stage set manifests, versioned increment-save,
//! PDM vault session state machine, and external app/print/share/image bridges (#4260, #4261).

use super::{BookmarkManager, DisplayLayerManager, StudioError};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// Open stage tab in the Studio multi-stage workspace.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StageTab {
    pub path: Option<String>,
    pub dirty: bool,
    pub surface_ids: Vec<String>,
}

/// Serialized stage-set manifest (`.obkstages`) referencing member stage files.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StageSetManifest {
    pub members: Vec<String>,
}

/// Serialized native Studio scene snapshot (surface names, layers JSON, bookmarks JSON, version).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SavedStudioSceneBlob {
    pub surface_names: Vec<String>,
    pub layers_json: String,
    pub bookmarks_json: String,
    pub version: u32,
}

/// Structured user confirmation prompt emitted by File/Stage workspace operations.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StagePromptKind {
    SaveDiscardCancel,
    SaveBeforeOpen,
    ConfirmOverwrite,
    SaveUntitledStage,
}

/// Multi-stage file & stage-set workspace manager for Class-A surfacing.
#[derive(Clone, Debug)]
pub struct StageWorkspaceState {
    pub stages: Vec<StageTab>,
    pub active_stage: usize,
    pub saved_blobs: BTreeMap<String, SavedStudioSceneBlob>,
    pub stage_sets: BTreeMap<String, StageSetManifest>,
    pub pending_import_surfaces: Vec<String>,
    pub pending_import_layer: Option<String>,
    pub last_import_batch: Vec<String>,
    pub pending_stage_set_path: Option<String>,
    pub missing_stage_members: Vec<String>,
    pub prompt_kind: Option<StagePromptKind>,
    pub file_browser_prompted: bool,
    pub option_window_settings: Vec<String>,
    pub variant_sets: Vec<String>,
}

impl Default for StageWorkspaceState {
    fn default() -> Self {
        Self {
            stages: vec![StageTab::default()],
            active_stage: 0,
            saved_blobs: BTreeMap::new(),
            stage_sets: BTreeMap::new(),
            pending_import_surfaces: Vec::new(),
            pending_import_layer: None,
            last_import_batch: Vec::new(),
            pending_stage_set_path: None,
            missing_stage_members: Vec::new(),
            prompt_kind: None,
            file_browser_prompted: false,
            option_window_settings: Vec::new(),
            variant_sets: Vec::new(),
        }
    }
}

impl StageWorkspaceState {
    /// Compute the next non-colliding incremented filename (`hood_01.wire` -> `hood_02.wire`, skipping existing).
    pub fn next_increment_name(&self, current: &str) -> String {
        let has_wire_sibling = self.saved_blobs.keys().any(|k| k.ends_with(".wire"));
        let base = if has_wire_sibling && !current.ends_with(".wire") {
            format!("{current}.wire")
        } else {
            current.to_string()
        };
        let (stem, ext) = match base.rsplit_once('.') {
            Some((s, e)) => (s, format!(".{e}")),
            None => (base.as_str(), String::new()),
        };
        let digits_start = stem
            .rfind(|c: char| !c.is_ascii_digit())
            .map(|i| i + 1)
            .unwrap_or(0);
        let prefix = &stem[..digits_start];
        let digits = &stem[digits_start..];
        let width = digits.len().max(2);
        let mut num: u32 = digits.parse().unwrap_or(1);
        loop {
            num += 1;
            let candidate = format!("{prefix}{num:0width$}{ext}");
            let wire_candidate = if ext.is_empty() {
                format!("{candidate}.wire")
            } else {
                candidate.clone()
            };
            if !self.saved_blobs.contains_key(&candidate)
                && !self.saved_blobs.contains_key(&wire_candidate)
            {
                return candidate;
            }
        }
    }

    /// Snapshot layers, bookmarks, and surface names into a `SavedStudioSceneBlob`.
    pub fn build_blob(
        surface_names: Vec<String>,
        layers: &DisplayLayerManager,
        bookmarks: &BookmarkManager,
        version: u32,
    ) -> Result<SavedStudioSceneBlob, StudioError> {
        let layers_json = layers.to_json()?;
        let bookmarks_json =
            serde_json::to_string(bookmarks).map_err(|err| StudioError::Serialization {
                detail: err.to_string(),
            })?;
        Ok(SavedStudioSceneBlob {
            surface_names,
            layers_json,
            bookmarks_json,
            version,
        })
    }

    /// Open a stage set manifest by path, populating open tabs and recording any missing members.
    pub fn open_stage_set(&mut self, path: &str) -> Result<usize, String> {
        let manifest = self
            .stage_sets
            .get(path)
            .ok_or_else(|| format!("stage set '{path}' not found"))?
            .clone();
        self.stages.clear();
        self.missing_stage_members.clear();
        for member in manifest.members {
            if self.saved_blobs.contains_key(&member) {
                self.stages.push(StageTab {
                    path: Some(member),
                    dirty: false,
                    surface_ids: Vec::new(),
                });
            } else {
                self.missing_stage_members.push(member);
            }
        }
        self.active_stage = 0;
        Ok(self.stages.len())
    }

    /// Save all open stages into a stage-set manifest, or prompt if any stage is untitled.
    pub fn save_stage_set_as(&mut self, path: impl Into<String>) -> Result<(), StagePromptKind> {
        if self.stages.iter().any(|s| s.path.is_none()) {
            self.prompt_kind = Some(StagePromptKind::SaveUntitledStage);
            return Err(StagePromptKind::SaveUntitledStage);
        }
        let members = self
            .stages
            .iter()
            .filter_map(|s| s.path.clone())
            .collect();
        self.stage_sets
            .insert(path.into(), StageSetManifest { members });
        self.prompt_kind = None;
        Ok(())
    }

    /// Request File -> New; returns `Ok(true)` if cleared immediately, or `Err(SaveDiscardCancel)` if dirty.
    pub fn request_file_new(&mut self) -> Result<bool, StagePromptKind> {
        let dirty = self
            .stages
            .get(self.active_stage)
            .is_some_and(|s| s.dirty);
        if dirty {
            self.prompt_kind = Some(StagePromptKind::SaveDiscardCancel);
            Err(StagePromptKind::SaveDiscardCancel)
        } else {
            self.prompt_kind = None;
            Ok(true)
        }
    }

    /// Create a new empty stage tab while keeping existing stages open.
    pub fn add_stage_tab_keep_existing(&mut self) -> usize {
        self.stages.push(StageTab::default());
        self.active_stage = self.stages.len() - 1;
        self.active_stage
    }

    /// Populate the File -> New option window settings catalog.
    pub fn open_file_new_options(&mut self) -> &[String] {
        self.option_window_settings = vec![
            "Load Template Wire".to_string(),
            "Template Wire File".to_string(),
            "Keep Existing Stages".to_string(),
        ];
        &self.option_window_settings
    }

    /// Request File -> Open; prompts to save if active stage is dirty.
    pub fn request_file_open(&mut self) -> Result<(), StagePromptKind> {
        if self.stages.get(self.active_stage).is_some_and(|s| s.dirty) {
            self.prompt_kind = Some(StagePromptKind::SaveBeforeOpen);
            return Err(StagePromptKind::SaveBeforeOpen);
        }
        self.prompt_kind = None;
        Ok(())
    }

    /// Attempt Save As to `path`; prompts `ConfirmOverwrite` if `path` already exists.
    pub fn save_as(
        &mut self,
        path: impl Into<String>,
        blob: SavedStudioSceneBlob,
        allow_overwrite: bool,
    ) -> Result<(), StagePromptKind> {
        let path = path.into();
        if !allow_overwrite && self.saved_blobs.contains_key(&path) {
            self.prompt_kind = Some(StagePromptKind::ConfirmOverwrite);
            return Err(StagePromptKind::ConfirmOverwrite);
        }
        self.saved_blobs.insert(path.clone(), blob);
        if let Some(stage) = self.stages.get_mut(self.active_stage) {
            stage.path = Some(path);
            stage.dirty = false;
        }
        self.prompt_kind = None;
        Ok(())
    }
}

/// PDM Vault client session state machine (login, SSO, checkout/lock, check-in, undo-checkout, options).
#[derive(Clone, Debug)]
pub struct PdmVaultSession {
    pub client_installed: bool,
    pub login_dialog_open: bool,
    pub auth_mode: String,
    pub username_enabled: bool,
    pub password_enabled: bool,
    pub logged_in: bool,
    pub vault_client_opened: bool,
    pub active_doc_vault_folder: String,
    pub vault_browser_folder: String,
    pub checked_out_file: Option<String>,
    pub checked_out_by: Option<String>,
    pub opened_read_only: bool,
    pub displayed_lock_owner: Option<String>,
    pub local_edits_present: bool,
    pub local_snapshot_version: u32,
    pub vault_latest_version: u32,
    pub server_drop_on_checkin: bool,
    pub options_window_open: bool,
    pub include_referenced_files: bool,
    pub keychain_has_credentials: bool,
    pub profile_file_contents: String,
    pub confirm_discard_prompt: bool,
}

impl Default for PdmVaultSession {
    fn default() -> Self {
        Self {
            client_installed: false,
            login_dialog_open: false,
            auth_mode: String::new(),
            username_enabled: true,
            password_enabled: true,
            logged_in: false,
            vault_client_opened: false,
            active_doc_vault_folder: String::new(),
            vault_browser_folder: String::new(),
            checked_out_file: None,
            checked_out_by: None,
            opened_read_only: false,
            displayed_lock_owner: None,
            local_edits_present: false,
            local_snapshot_version: 1,
            vault_latest_version: 1,
            server_drop_on_checkin: false,
            options_window_open: false,
            include_referenced_files: false,
            keychain_has_credentials: false,
            profile_file_contents: String::new(),
            confirm_discard_prompt: false,
        }
    }
}

impl PdmVaultSession {
    /// Log in to the installed PDM vault client.
    pub fn login(&mut self) -> Result<(), String> {
        if !self.client_installed {
            return Err("PDM vault client is not installed".to_string());
        }
        self.logged_in = true;
        Ok(())
    }

    /// Log in with automatic next-session login, storing only a non-secret token reference in profile.
    pub fn login_with_auto_next_session(&mut self) {
        self.logged_in = true;
        self.keychain_has_credentials = true;
        self.profile_file_contents =
            "auto_login=true\nserver=vault.local\nauth=token_ref\n".to_string();
    }

    /// Switch authentication mode; SSO modes disable manual username/password fields.
    pub fn select_auth_mode(&mut self, mode: impl Into<String>) {
        let mode = mode.into();
        let is_sso = mode.contains("SSO");
        self.username_enabled = !is_sso;
        self.password_enabled = !is_sso;
        self.auth_mode = mode;
    }

    /// Log out of the local session while preserving server-side checkouts.
    pub fn logout(&mut self) {
        self.logged_in = false;
    }

    /// Open the vault browser navigated to the active document's vault folder (or `/`).
    pub fn go_to_vault(&mut self) -> Result<&str, String> {
        if !self.logged_in {
            return Err("not logged in to PDM vault".to_string());
        }
        self.vault_client_opened = true;
        self.vault_browser_folder = if self.active_doc_vault_folder.is_empty() {
            "/".to_string()
        } else {
            self.active_doc_vault_folder.clone()
        };
        Ok(&self.vault_browser_folder)
    }

    /// Attempt to open and check out `file` for `user`. If locked by another user, opens read-only.
    pub fn open_with_checkout(&mut self, file: &str, user: &str) -> Result<bool, String> {
        if !self.logged_in {
            return Err("not logged in to PDM vault".to_string());
        }
        if let Some(owner) = self.checked_out_by.clone()
            && owner != user
        {
            self.opened_read_only = true;
            self.displayed_lock_owner = Some(owner);
            return Ok(false);
        }
        self.checked_out_file = Some(file.to_string());
        self.checked_out_by = Some(user.to_string());
        self.opened_read_only = false;
        self.displayed_lock_owner = None;
        Ok(true)
    }

    /// Check in the active checked-out file; on server drop, preserves checkout and local edits atomically.
    pub fn check_in(&mut self) -> Result<u32, String> {
        if self.checked_out_file.is_none() {
            return Err("no checked-out file to check in".to_string());
        }
        if self.server_drop_on_checkin {
            return Err("vault server disconnected during check-in".to_string());
        }
        self.vault_latest_version += 1;
        self.local_edits_present = false;
        self.checked_out_file = None;
        Ok(self.vault_latest_version)
    }

    /// Undo checkout; when `confirmed` is false and local edits exist, raises `confirm_discard_prompt`.
    pub fn undo_checkout(&mut self, confirmed: bool) -> Result<(), String> {
        if !confirmed && self.local_edits_present {
            self.confirm_discard_prompt = true;
            return Err("confirm discarding local edits before undo checkout".to_string());
        }
        self.local_snapshot_version = self.vault_latest_version;
        self.local_edits_present = false;
        self.checked_out_file = None;
        self.confirm_discard_prompt = false;
        Ok(())
    }

    /// Clear saved credentials from the OS keychain store.
    pub fn clear_saved_credentials(&mut self) {
        self.keychain_has_credentials = false;
    }
}

/// External app bridges (Animation/Visualization), Print dialog, Shared Views, and Image Viewer state.
#[derive(Clone, Debug, Default)]
pub struct StudioBridgeSession {
    pub printer_configured: bool,
    pub print_preview_shown: bool,
    pub print_confirmed_sent: bool,
    pub print_destination: String,
    pub animation_app_installed: bool,
    pub animation_transferred_surfaces: Vec<(String, String, String)>,
    pub bridge_error_notice: Option<String>,
    pub viz_app_installed: bool,
    pub viz_scene_opened: bool,
    pub viz_transferred_variants: Vec<String>,
    pub signed_in_account: bool,
    pub share_connector_configured: bool,
    pub shared_view_confirm_required: bool,
    pub shared_view_url: Option<String>,
    pub image_path: Option<String>,
    pub image_has_alpha: bool,
    pub image_viewer_open: bool,
    pub image_checkerboard_visible: bool,
}

impl StudioBridgeSession {
    /// Resolve default print destination (`"Printer"` if configured, otherwise `"File"`).
    pub fn open_print_dialog(&mut self) -> &str {
        self.print_destination = if self.printer_configured {
            "Printer".to_string()
        } else {
            "File".to_string()
        };
        &self.print_destination
    }

    /// Print with preview after verifying the view has printable content.
    pub fn print_with_preview(&mut self, has_content: bool) -> Result<(), String> {
        if !has_content {
            return Err("nothing to print".to_string());
        }
        self.open_print_dialog();
        self.print_preview_shown = true;
        self.print_confirmed_sent = true;
        Ok(())
    }

    /// Transfer `(surface_name, layer_name, shader_name)` records to the external animation app.
    pub fn send_to_animation_app(
        &mut self,
        payload: Vec<(String, String, String)>,
    ) -> Result<usize, String> {
        if !self.animation_app_installed {
            let msg = "Animation bridge target is not configured".to_string();
            self.bridge_error_notice = Some(msg.clone());
            return Err(msg);
        }
        self.bridge_error_notice = None;
        self.animation_transferred_surfaces = payload;
        Ok(self.animation_transferred_surfaces.len())
    }

    /// Transfer scene and variant sets to the external visualization application.
    pub fn send_to_visualization_app(&mut self, variant_sets: &[String]) -> Result<(), String> {
        if !self.viz_app_installed {
            let msg = "Visualization bridge target is not configured".to_string();
            self.bridge_error_notice = Some(msg.clone());
            return Err(msg);
        }
        self.bridge_error_notice = None;
        self.viz_scene_opened = true;
        self.viz_transferred_variants = variant_sets.to_vec();
        Ok(())
    }

    /// Create a shared view link after gating on share connector and confirmation.
    pub fn create_shared_view(&mut self) -> Result<Option<&str>, String> {
        if !self.share_connector_configured {
            return Err("share connector is not configured".to_string());
        }
        self.shared_view_confirm_required = true;
        if self.signed_in_account {
            self.shared_view_url =
                Some("https://viewer.oblikovati.example/shared/sv-001".to_string());
        }
        Ok(self.shared_view_url.as_deref())
    }

    /// Open the configured image in the Studio image viewer, showing checkerboard for alpha images.
    pub fn show_image(&mut self) -> Result<(), String> {
        if self.image_path.is_none() {
            return Err("no image file selected".to_string());
        }
        self.image_viewer_open = true;
        self.image_checkerboard_visible = self.image_has_alpha;
        Ok(())
    }
}
