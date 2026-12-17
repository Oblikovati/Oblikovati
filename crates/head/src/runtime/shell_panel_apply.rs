// SPDX-License-Identifier: GPL-2.0-only
//! Real workspace state mutations for all 11 [`ShellPanelKind`] declarative panels (#4307).

use super::DesktopRuntime;
use oblikovati_api::{
    client::Caller,
    types::{QUADRANT_NORTH, STARTUP_EMPTY_WORKSPACE, STARTUP_NEW_PART},
    wire::*,
};
use oblikovati_command_core::{PanelControlSpec, PropertyPanelSpec};
use oblikovati_foundation::DocumentKind;
use oblikovati_gui::ShellPanelKind;
use oblikovati_workspace::{DesignProject, DocumentFiles, UiScale, WorkspaceHost};
use serde::Serialize;

impl<F: DocumentFiles> DesktopRuntime<F> {
    pub(super) fn dispatch_shell_panel_apply(
        &mut self,
        kind: ShellPanelKind,
        spec: Option<&PropertyPanelSpec>,
    ) -> Result<String, String> {
        match kind {
            ShellPanelKind::HomeNewDocument => Ok(self.apply_home_new_document(spec)),
            ShellPanelKind::Projects => Ok(self.apply_projects(spec)),
            ShellPanelKind::DocumentSettings => Ok(self.apply_document_settings(spec)),
            ShellPanelKind::ApplicationOptions => Ok(self.apply_application_options(spec)),
            ShellPanelKind::RibbonCustomization => Ok(self.apply_ribbon_customization(spec)),
            ShellPanelKind::KeyboardMarkingMenu => self.apply_keyboard_marking_menu(spec),
            ShellPanelKind::ThemeColorScheme => Ok(self.apply_theme_color_scheme(spec)),
            ShellPanelKind::MaterialAppearanceBrowser => Ok(self.apply_material_browser(spec)),
            ShellPanelKind::ModelStateTable => self.apply_model_state_table(spec),
            ShellPanelKind::CommandSearch => Ok(self.apply_command_search(spec)),
            ShellPanelKind::WindowLayoutDocking => Ok(self.apply_window_layout(spec)),
        }
    }

    fn call_workspace_json<T: Serialize>(&mut self, method: &str, args: &T) -> Option<Vec<u8>> {
        let req = serde_json::to_vec(args).ok()?;
        let host = WorkspaceHost::new(&mut self.workspace, &mut self.guids, &self.version);
        host.call(method, &req).ok()
    }

    fn apply_home_new_document(&mut self, spec: Option<&PropertyPanelSpec>) -> String {
        let kind_str = spec_choice(spec, "document_kind").unwrap_or("Part");
        let kind = match kind_str {
            "Assembly" => DocumentKind::Assembly,
            "Drawing" => DocumentKind::Drawing,
            _ => DocumentKind::Part,
        };
        let name = spec_text(spec, "document_name")
            .filter(|s| !s.is_empty())
            .unwrap_or("Part1");
        let _ = self
            .workspace
            .create_document(kind, name, &self.version, &mut self.guids);
        let _ = self.sync_display_from_workspace();
        format!("Created {kind_str} {name}")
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

    fn apply_document_settings(&mut self, spec: Option<&PropertyPanelSpec>) -> String {
        let unit = spec_choice(spec, "length_unit").unwrap_or("mm").to_owned();
        let angle = spec_choice(spec, "angle_unit").unwrap_or("deg").to_owned();
        let opts = &mut self.workspace.preferences_mut().options;
        opts.default_length_unit.clone_from(&unit);
        opts.default_angle_unit.clone_from(&angle);
        if let Some(auto) = spec_toggle(spec, "auto_recompute") {
            opts.auto_recompute_downstream = auto;
        }
        self.sync_active_document_units(&unit, &angle);
        format!("Applied Document Settings ({unit}/{angle})")
    }

    fn sync_active_document_units(&mut self, length: &str, angle: &str) {
        if self.workspace.active_document_id().is_none() {
            return;
        }
        let args = serde_json::json!({ "lengthUnit": length, "angleUnit": angle });
        let _ = self.call_workspace_json(METHOD_DOCUMENTS_SET_UNITS, &args);
    }

    fn apply_application_options(&mut self, spec: Option<&PropertyPanelSpec>) -> String {
        if let Some(theme) = spec_choice(spec, "theme") {
            let _ = self
                .workspace
                .preferences_mut()
                .themes
                .set_active(&theme.to_ascii_lowercase());
        }
        if let Some(startup) = spec_choice(spec, "startup_action") {
            self.sync_startup_option(startup);
        }
        if let Some(hud) = spec_toggle(spec, "hud_enabled") {
            self.sync_hud_option(hud);
        }
        if let Some(save_deps) = spec_toggle(spec, "save_dependents") {
            self.sync_save_dependents_option(save_deps);
        }
        "Applied Application Options".into()
    }

    fn sync_startup_option(&mut self, label: &str) {
        let startup_action = match label {
            "Home" | "None" | "Empty" => STARTUP_EMPTY_WORKSPACE,
            _ => STARTUP_NEW_PART,
        };
        let view = OptionGroupView {
            group: OPTION_GROUP_GENERAL.into(),
            general: Some(Box::new(GeneralOptionsView { startup_action })),
            ..Default::default()
        };
        let _ = self.call_workspace_json(METHOD_OPTIONS_SET_GROUP, &view);
    }

    fn sync_hud_option(&mut self, enabled: bool) {
        let hud = HeadsUpDisplayOptionsView {
            enabled,
            pointer_input_enabled: true,
            pointer_input_in_cartesian_coordinates: true,
            dimension_input_enabled: true,
            dimension_input_in_cartesian_coordinates: true,
            create_dimensions_on_value_input: true,
        };
        let _ = self.call_workspace_json(METHOD_APPLICATION_SET_HUD_OPTIONS, &hud);
    }

    fn sync_save_dependents_option(&mut self, save_dependents: bool) {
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
        let _ = self.call_workspace_json(METHOD_OPTIONS_SET_GROUP, &view);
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
            self.sync_marking_menu_toggle(action_id, enabled);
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

    fn sync_marking_menu_toggle(&mut self, action_id: &str, enabled: bool) {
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
        let _ = self.workspace.preferences_mut().marking_menus.set(menu);
    }

    fn apply_theme_color_scheme(&mut self, spec: Option<&PropertyPanelSpec>) -> String {
        if let Some(theme) = spec_choice(spec, "theme") {
            let _ = self
                .workspace
                .preferences_mut()
                .themes
                .set_active(&theme.to_ascii_lowercase());
        }
        if let Some(scheme) = spec_choice(spec, "color_scheme") {
            let _ = self
                .workspace
                .preferences_mut()
                .color_schemes
                .set_active(scheme);
        }
        "Applied Theme & Color Scheme".into()
    }

    fn apply_material_browser(&mut self, spec: Option<&PropertyPanelSpec>) -> String {
        if let Some(filter) = spec_text(spec, "filter") {
            self.shell_panels.set_filter(filter);
        }
        let requested = spec_choice(spec, "material").unwrap_or("Steel");
        let material_id = self.resolve_material_id(requested);
        if self.workspace.active_document_id().is_some() {
            let args = AssignMaterialArgs {
                material_id: material_id.clone(),
                body_key: String::new(),
            };
            let _ = self.call_workspace_json(METHOD_MODEL_ASSIGN_MATERIAL, &args);
        }
        format!("Applied Material & Appearance Browser ({material_id})")
    }

    fn resolve_material_id(&mut self, requested: &str) -> String {
        let Some(bytes) = self.call_workspace_json(METHOD_MATERIALS_LIST, &serde_json::json!({}))
        else {
            return requested.to_owned();
        };
        let Ok(list) = serde_json::from_slice::<ListMaterialsResult>(&bytes) else {
            return requested.to_owned();
        };
        let materials = list.materials.unwrap_or_default();
        find_matching_material(&materials, requested).unwrap_or_else(|| requested.to_owned())
    }

    fn apply_model_state_table(
        &mut self,
        spec: Option<&PropertyPanelSpec>,
    ) -> Result<String, String> {
        let name = spec_text(spec, "state_name")
            .filter(|s| !s.trim().is_empty())
            .unwrap_or("Primary");
        let suppress = spec_toggle(spec, "suppress_selected").unwrap_or(false);
        self.workspace
            .apply_model_state_table(name, suppress)
            .map_err(|err| format!("Failed to apply model state {name:?}: {err}"))?;
        let _ = self.sync_display_from_workspace();
        Ok(format!("Applied Model State Table ({name})"))
    }

    fn apply_command_search(&mut self, spec: Option<&PropertyPanelSpec>) -> String {
        let query = spec_text(spec, "query")
            .filter(|q| !q.is_empty())
            .map(str::to_owned)
            .unwrap_or_else(|| self.shell_panels.filter_query().to_owned());
        self.shell
            .command_search_declarative_mut()
            .set_query(&query);
        let matches = self.workspace.search_commands(&query);
        let hits = matches.len();
        if !query.trim().is_empty() {
            self.execute_top_search_hit(&matches);
        }
        format!("Command Search ({query:?}): {hits} matches")
    }

    fn execute_top_search_hit(&mut self, matches: &[CommandInfo]) {
        let self_id = ShellPanelKind::CommandSearch.command_id();
        let Some(hit) = matches.iter().find(|c| c.enabled && c.id != self_id) else {
            return;
        };
        let args = ExecuteCommandArgs { id: hit.id.clone() };
        let _ = self.call_workspace_json(METHOD_COMMANDS_EXECUTE, &args);
    }

    fn apply_window_layout(&mut self, spec: Option<&PropertyPanelSpec>) -> String {
        if let Some(raw) = spec_choice(spec, "ui_scale")
            && let Ok(factor) = raw.parse::<f64>()
            && let Ok(scale) = UiScale::new(factor)
        {
            self.workspace.preferences_mut().ui_scale = scale;
        }
        let show = spec_toggle(spec, "show_browser").unwrap_or(true);
        self.shell.model_browser_declarative_mut().set_open(show);
        let edge = spec_choice(spec, "dock_edge").unwrap_or("left");
        self.sync_workspace_browser_dock(edge, show);
        "Applied Window Layout & Docking".into()
    }

    fn sync_workspace_browser_dock(&mut self, edge: &str, visible: bool) {
        let size = if visible { 280 } else { 0 };
        let layout = WorkspaceLayoutSpec {
            left_width_px: if edge == "left" { size } else { 0 },
            right_width_px: if edge == "right" { size } else { 0 },
            bottom_height_px: if edge == "bottom" && visible { 200 } else { 0 },
            ..Default::default()
        };
        let args = SetWorkspaceLayoutArgs { layout };
        let _ = self.call_workspace_json(METHOD_UI_SET_WORKSPACE_LAYOUT, &args);
    }
}

fn find_matching_material(materials: &[MaterialInfo], requested: &str) -> Option<String> {
    let needle = requested.to_ascii_lowercase();
    materials
        .iter()
        .find(|m| {
            m.id.eq_ignore_ascii_case(requested)
                || m.display_name.to_ascii_lowercase().contains(&needle)
        })
        .or_else(|| materials.first())
        .map(|m| m.id.clone())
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

fn spec_choice<'a>(spec: Option<&'a PropertyPanelSpec>, id: &str) -> Option<&'a str> {
    match find_control(spec, id)? {
        PanelControlSpec::EnumChoice { selected, .. } => Some(selected.as_str()),
        _ => None,
    }
}

fn spec_toggle(spec: Option<&PropertyPanelSpec>, id: &str) -> Option<bool> {
    match find_control(spec, id)? {
        PanelControlSpec::Toggle { checked, .. } => Some(*checked),
        _ => None,
    }
}

fn spec_text<'a>(spec: Option<&'a PropertyPanelSpec>, id: &str) -> Option<&'a str> {
    match find_control(spec, id)? {
        PanelControlSpec::TextInput { value, .. } => Some(value.as_str()),
        _ => None,
    }
}
