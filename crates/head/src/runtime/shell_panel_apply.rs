// SPDX-License-Identifier: GPL-2.0-only
//! Real workspace state mutations for all 11 [`ShellPanelKind`] declarative panels (#4307).
//!
//! Every apply returns `Err` on a real failure so the panel stays open with the error in the
//! status bar; asset, layout, and search panels live in `shell_panel_apply_assets`.

use super::DesktopRuntime;
use oblikovati_api::{
    client::Caller,
    types::{QUADRANT_NORTH, STARTUP_EMPTY_WORKSPACE, STARTUP_NEW_PART},
    wire::*,
};
use oblikovati_command_core::{PanelControlSpec, PropertyPanelSpec};
use oblikovati_foundation::DocumentKind;
use oblikovati_gui::ShellPanelKind;
use oblikovati_workspace::{DesignProject, DocumentFiles, WorkspaceHost};
use serde::Serialize;

impl<F: DocumentFiles> DesktopRuntime<F> {
    pub(super) fn dispatch_shell_panel_apply(
        &mut self,
        kind: ShellPanelKind,
        spec: Option<&PropertyPanelSpec>,
    ) -> Result<String, String> {
        match kind {
            ShellPanelKind::HomeNewDocument => self.apply_home_new_document(spec),
            ShellPanelKind::Projects => Ok(self.apply_projects(spec)),
            ShellPanelKind::DocumentSettings => self.apply_document_settings(spec),
            ShellPanelKind::ApplicationOptions => self.apply_application_options(spec),
            ShellPanelKind::RibbonCustomization => Ok(self.apply_ribbon_customization(spec)),
            ShellPanelKind::KeyboardMarkingMenu => self.apply_keyboard_marking_menu(spec),
            ShellPanelKind::ThemeColorScheme => self.apply_theme_color_scheme(spec),
            ShellPanelKind::MaterialAppearanceBrowser => self.apply_material_browser(spec),
            ShellPanelKind::ModelStateTable => self.apply_model_state_table(spec),
            ShellPanelKind::CommandSearch => self.apply_command_search(spec),
            ShellPanelKind::WindowLayoutDocking => self.apply_window_layout(spec),
        }
    }

    pub(super) fn call_workspace_json<T: Serialize>(
        &mut self,
        method: &str,
        args: &T,
    ) -> Result<Vec<u8>, String> {
        let req = serde_json::to_vec(args).map_err(|e| {
            format!("{method} arguments: expected a JSON-serializable request: {e}")
        })?;
        let host = WorkspaceHost::new(&mut self.workspace, &mut self.guids, &self.version);
        host.call(method, &req).map_err(|e| {
            let sent = String::from_utf8_lossy(&req);
            format!("{method} rejected {sent}: {e}")
        })
    }

    /// Refresh the display after a panel changed the active document, quoting the panel.
    pub(super) fn sync_display_after_panel(&mut self, panel: &str) -> Result<(), String> {
        self.sync_display_from_workspace()
            .map(|_| ())
            .map_err(|e| format!("{panel}: failed to refresh the display: {e}"))
    }

    fn apply_home_new_document(
        &mut self,
        spec: Option<&PropertyPanelSpec>,
    ) -> Result<String, String> {
        let kind_str = spec_choice(spec, "document_kind").unwrap_or("Part");
        let kind = parse_document_kind(kind_str)?;
        let name = spec_text(spec, "document_name")
            .filter(|s| !s.is_empty())
            .unwrap_or("Part1");
        self.workspace
            .create_document(kind, name, &self.version, &mut self.guids)
            .map_err(|e| format!("Failed to create {kind_str} document {name:?}: {e}"))?;
        self.sync_display_after_panel("New Document")?;
        Ok(format!("Created {kind_str} {name}"))
    }

    fn apply_projects(&mut self, spec: Option<&PropertyPanelSpec>) -> String {
        let name = spec_text(spec, "project_name")
            .filter(|s| !s.trim().is_empty())
            .unwrap_or("Default");
        let root = spec_text(spec, "workspace_path")
            .filter(|s| !s.trim().is_empty())
            .unwrap_or(".");
        let mut project = DesignProject::new(name, root);
        project.add_search_path(root);
        *self.workspace.project_mut() = project;
        format!("Applied Projects ({name})")
    }

    fn apply_document_settings(
        &mut self,
        spec: Option<&PropertyPanelSpec>,
    ) -> Result<String, String> {
        let unit = spec_choice(spec, "length_unit").unwrap_or("mm").to_owned();
        let angle = spec_choice(spec, "angle_unit").unwrap_or("deg").to_owned();
        let opts = &mut self.workspace.preferences_mut().options;
        opts.default_length_unit.clone_from(&unit);
        opts.default_angle_unit.clone_from(&angle);
        if let Some(auto) = spec_toggle(spec, "auto_recompute") {
            opts.auto_recompute_downstream = auto;
        }
        self.sync_active_document_units(&unit, &angle)?;
        Ok(format!("Applied Document Settings ({unit}/{angle})"))
    }

    fn sync_active_document_units(&mut self, length: &str, angle: &str) -> Result<(), String> {
        if self.workspace.active_document_id().is_none() {
            return Ok(());
        }
        let args = serde_json::json!({ "lengthUnit": length, "angleUnit": angle });
        self.call_workspace_json(METHOD_DOCUMENTS_SET_UNITS, &args)
            .map(|_| ())
    }

    fn apply_application_options(
        &mut self,
        spec: Option<&PropertyPanelSpec>,
    ) -> Result<String, String> {
        if let Some(theme) = spec_choice(spec, "theme") {
            self.set_active_theme(theme)?;
        }
        if let Some(startup) = spec_choice(spec, "startup_action") {
            self.sync_startup_option(startup)?;
        }
        if let Some(hud) = spec_toggle(spec, "hud_enabled") {
            self.sync_hud_option(hud)?;
        }
        if let Some(save_deps) = spec_toggle(spec, "save_dependents") {
            self.sync_save_dependents_option(save_deps)?;
        }
        Ok("Applied Application Options".into())
    }

    pub(super) fn set_active_theme(&mut self, label: &str) -> Result<(), String> {
        let themes = &mut self.workspace.preferences_mut().themes;
        themes.set_active(&label.to_ascii_lowercase())
    }

    fn sync_startup_option(&mut self, label: &str) -> Result<(), String> {
        let startup_action = match label {
            "New Part" => STARTUP_NEW_PART,
            "Home" | "None" | "Empty" => STARTUP_EMPTY_WORKSPACE,
            other => {
                return Err(format!(
                    "startup action {other:?}: expected \"New Part\", \"Home\", or \"None\""
                ));
            }
        };
        let view = OptionGroupView {
            group: OPTION_GROUP_GENERAL.into(),
            general: Some(Box::new(GeneralOptionsView { startup_action })),
            ..Default::default()
        };
        self.call_workspace_json(METHOD_OPTIONS_SET_GROUP, &view)
            .map(|_| ())
    }

    fn sync_hud_option(&mut self, enabled: bool) -> Result<(), String> {
        let hud = HeadsUpDisplayOptionsView {
            enabled,
            pointer_input_enabled: true,
            pointer_input_in_cartesian_coordinates: true,
            dimension_input_enabled: true,
            dimension_input_in_cartesian_coordinates: true,
            create_dimensions_on_value_input: true,
        };
        self.call_workspace_json(METHOD_APPLICATION_SET_HUD_OPTIONS, &hud)
            .map(|_| ())
    }

    fn sync_save_dependents_option(&mut self, save_dependents: bool) -> Result<(), String> {
        let save = SaveOptionsView {
            save_dependents,
            old_versions_to_keep: 1,
            ..Default::default()
        };
        let view = OptionGroupView {
            group: OPTION_GROUP_SAVE.into(),
            save: Some(Box::new(save)),
            ..Default::default()
        };
        self.call_workspace_json(METHOD_OPTIONS_SET_GROUP, &view)
            .map(|_| ())
    }

    fn apply_ribbon_customization(&mut self, spec: Option<&PropertyPanelSpec>) -> String {
        if let Some(tips) = spec_toggle(spec, "show_key_tips") {
            self.shell.set_show_key_tips(tips);
        }
        if let Some(tab) = spec_text(spec, "ribbon_tab").filter(|s| !s.trim().is_empty()) {
            self.shell.ribbon_declarative_mut().select_tab(tab);
        }
        "Applied Customize Ribbon".into()
    }

    fn apply_keyboard_marking_menu(
        &mut self,
        spec: Option<&PropertyPanelSpec>,
    ) -> Result<String, String> {
        let action_id = spec_text(spec, "action_id")
            .filter(|s| !s.trim().is_empty())
            .unwrap_or("Create.Extrude");
        let shortcut = spec_text(spec, "shortcut").unwrap_or("");
        self.apply_keymap_binding(action_id, shortcut)
            .map_err(|err| {
                format!("Failed to bind shortcut {shortcut:?} for {action_id}: {err}")
            })?;
        if let Some(enabled) = spec_toggle(spec, "marking_menu_enabled") {
            self.sync_marking_menu_toggle(action_id, enabled)?;
        }
        Ok(format!(
            "Applied Customize Keyboard & Marking Menu ({action_id})"
        ))
    }

    fn apply_keymap_binding(&mut self, action_id: &str, shortcut: &str) -> Result<(), String> {
        let keymap = &mut self.workspace.preferences_mut().keymap;
        if shortcut.trim().is_empty() {
            return keymap.reset(action_id);
        }
        keymap
            .set_chord(action_id, shortcut.trim())
            .map(|_| ())
            .map_err(|e| e.to_string())
    }

    fn sync_marking_menu_toggle(&mut self, action_id: &str, enabled: bool) -> Result<(), String> {
        let env = self.workspace.active_environment();
        let mut menu = self.workspace.preferences().marking_menus.get(env);
        if !enabled {
            menu.quadrants = Some(Vec::new());
        } else if menu.quadrants.as_ref().is_none_or(Vec::is_empty) {
            menu.quadrants = Some(vec![MarkingMenuItem {
                quadrant: QUADRANT_NORTH,
                command_id: action_id.to_owned(),
            }]);
        }
        let menus = &mut self.workspace.preferences_mut().marking_menus;
        menus
            .set(menu)
            .map_err(|e| format!("Failed to update marking menu for {action_id}: {e}"))
    }
}

fn parse_document_kind(label: &str) -> Result<DocumentKind, String> {
    match label {
        "Part" => Ok(DocumentKind::Part),
        "Assembly" => Ok(DocumentKind::Assembly),
        "Drawing" => Ok(DocumentKind::Drawing),
        other => Err(format!(
            "document kind {other:?}: expected \"Part\", \"Assembly\", or \"Drawing\""
        )),
    }
}

fn control_id(control: &PanelControlSpec) -> Option<&str> {
    match control {
        PanelControlSpec::EnumChoice { id, .. }
        | PanelControlSpec::Toggle { id, .. }
        | PanelControlSpec::TextInput { id, .. } => Some(id.as_str()),
        _ => None,
    }
}

fn find_control<'a>(spec: Option<&'a PropertyPanelSpec>, id: &str) -> Option<&'a PanelControlSpec> {
    spec?
        .sections
        .iter()
        .flat_map(|s| &s.controls)
        .find(|c| control_id(c) == Some(id))
}

pub(super) fn spec_choice<'a>(spec: Option<&'a PropertyPanelSpec>, id: &str) -> Option<&'a str> {
    match find_control(spec, id)? {
        PanelControlSpec::EnumChoice { selected, .. } => Some(selected.as_str()),
        _ => None,
    }
}

pub(super) fn spec_toggle(spec: Option<&PropertyPanelSpec>, id: &str) -> Option<bool> {
    match find_control(spec, id)? {
        PanelControlSpec::Toggle { checked, .. } => Some(*checked),
        _ => None,
    }
}

pub(super) fn spec_text<'a>(spec: Option<&'a PropertyPanelSpec>, id: &str) -> Option<&'a str> {
    match find_control(spec, id)? {
        PanelControlSpec::TextInput { value, .. } => Some(value.as_str()),
        _ => None,
    }
}
