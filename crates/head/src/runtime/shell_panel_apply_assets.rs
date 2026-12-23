// SPDX-License-Identifier: GPL-2.0-only
//! Theme, material, model-state, command-search, and docking shell panel applies (#4307).
//!
//! Each apply propagates real failures as `Err` quoting the offending value and expected shape.

use super::{
    DesktopRuntime,
    shell_panel_apply::{spec_choice, spec_text, spec_toggle},
};
use oblikovati_api::wire::*;
use oblikovati_command_core::PropertyPanelSpec;
use oblikovati_foundation::UiScaleOptions;
use oblikovati_gui::{ShellDockEdge, ShellPanelKind};
use oblikovati_workspace::DocumentFiles;

impl<F: DocumentFiles> DesktopRuntime<F> {
    pub(super) fn apply_theme_color_scheme(
        &mut self,
        spec: Option<&PropertyPanelSpec>,
    ) -> Result<String, String> {
        if let Some(theme) = spec_choice(spec, "theme") {
            self.set_active_theme(theme)?;
        }
        if let Some(scheme) = spec_choice(spec, "color_scheme") {
            let schemes = &mut self.workspace.preferences_mut().color_schemes;
            schemes.set_active(scheme)?;
        }
        Ok("Applied Theme & Color Scheme".into())
    }

    /// Without an active document there is nothing to assign to, which is an intentional no-op.
    pub(super) fn apply_material_browser(
        &mut self,
        spec: Option<&PropertyPanelSpec>,
    ) -> Result<String, String> {
        if let Some(filter) = spec_text(spec, "filter") {
            self.shell.shell_panel_interaction_mut().set_filter(filter);
        }
        let requested = spec_choice(spec, "material").unwrap_or("Steel");
        if self.workspace.active_document_id().is_none() {
            return Ok(format!(
                "Applied Material & Appearance Browser ({requested})"
            ));
        }
        self.assign_active_material(requested)
    }

    fn assign_active_material(&mut self, requested: &str) -> Result<String, String> {
        let material_id = self.resolve_material_id(requested)?;
        let args = AssignMaterialArgs {
            material_id: material_id.clone(),
            body_key: String::new(),
        };
        self.call_workspace_json(METHOD_MODEL_ASSIGN_MATERIAL, &args)?;
        Ok(format!(
            "Applied Material & Appearance Browser ({material_id})"
        ))
    }

    fn resolve_material_id(&mut self, requested: &str) -> Result<String, String> {
        let bytes = self.call_workspace_json(METHOD_MATERIALS_LIST, &serde_json::json!({}))?;
        let list = serde_json::from_slice::<ListMaterialsResult>(&bytes).map_err(|e| {
            format!("{METHOD_MATERIALS_LIST} reply: expected ListMaterialsResult JSON: {e}")
        })?;
        let materials = list.materials.unwrap_or_default();
        find_matching_material(&materials, requested).ok_or_else(|| {
            let ids: Vec<&str> = materials.iter().map(|m| m.id.as_str()).collect();
            format!("material {requested:?}: expected a material id or name among {ids:?}")
        })
    }

    pub(super) fn apply_model_state_table(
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
        self.sync_display_after_panel("Model State Table")?;
        Ok(format!("Applied Model State Table ({name})"))
    }

    pub(super) fn apply_command_search(
        &mut self,
        spec: Option<&PropertyPanelSpec>,
    ) -> Result<String, String> {
        let query = self.resolve_search_query(spec);
        self.shell
            .command_search_declarative_mut()
            .set_query(&query);
        let matches = self.workspace.search_commands(&query);
        let hits = matches.len();
        if !query.trim().is_empty() {
            self.execute_top_search_hit(&matches)?;
        }
        Ok(format!("Command Search ({query:?}): {hits} matches"))
    }

    fn resolve_search_query(&self, spec: Option<&PropertyPanelSpec>) -> String {
        spec_text(spec, "query")
            .filter(|q| !q.is_empty())
            .map(str::to_owned)
            .unwrap_or_else(|| {
                self.shell
                    .shell_panel_interaction()
                    .filter_query()
                    .to_owned()
            })
    }

    /// No enabled hit other than Command Search itself is an intentional no-op.
    fn execute_top_search_hit(&mut self, matches: &[CommandInfo]) -> Result<(), String> {
        let self_id = ShellPanelKind::CommandSearch.command_id();
        let Some(hit) = matches.iter().find(|c| c.enabled && c.id != self_id) else {
            return Ok(());
        };
        let args = ExecuteCommandArgs { id: hit.id.clone() };
        self.call_workspace_json(METHOD_COMMANDS_EXECUTE, &args)
            .map(|_| ())
    }

    pub(super) fn apply_window_layout(
        &mut self,
        spec: Option<&PropertyPanelSpec>,
    ) -> Result<String, String> {
        if let Some(raw) = spec_choice(spec, "ui_scale") {
            self.workspace.preferences_mut().ui_scale = parse_ui_scale(raw)?;
        }
        let show = spec_toggle(spec, "show_browser").unwrap_or(true);
        self.shell.model_browser_declarative_mut().set_open(show);
        let edge = spec_choice(spec, "dock_edge")
            .map(ShellDockEdge::parse)
            .transpose()?
            .unwrap_or(ShellDockEdge::Left);
        self.sync_workspace_browser_dock(edge, show)?;
        Ok("Applied Window Layout & Docking".into())
    }

    fn sync_workspace_browser_dock(
        &mut self,
        edge: ShellDockEdge,
        visible: bool,
    ) -> Result<(), String> {
        let args = SetWorkspaceLayoutArgs {
            layout: browser_dock_layout(edge, visible),
        };
        self.call_workspace_json(METHOD_UI_SET_WORKSPACE_LAYOUT, &args)
            .map(|_| ())
    }
}

fn browser_dock_layout(edge: ShellDockEdge, visible: bool) -> WorkspaceLayoutSpec {
    let size = if visible { 280 } else { 0 };
    WorkspaceLayoutSpec {
        left_width_px: if edge == ShellDockEdge::Left { size } else { 0 },
        right_width_px: if edge == ShellDockEdge::Right {
            size
        } else {
            0
        },
        bottom_height_px: if edge == ShellDockEdge::Bottom && visible {
            200
        } else {
            0
        },
        ..Default::default()
    }
}

/// One factor for text and icons. The text has the smaller range, thus it gives the limits.
fn parse_ui_scale(raw: &str) -> Result<UiScaleOptions, String> {
    let factor = raw.trim().parse::<f32>().map_err(|e| {
        format!("ui scale {raw:?}: expected a decimal factor such as \"1.25\": {e}")
    })?;
    let scale = UiScaleOptions::new(factor, factor)?;
    if scale.font() != factor {
        return Err(format!("ui scale {raw:?}: expected a factor from 0.5 to 2"));
    }
    Ok(scale)
}

fn find_matching_material(materials: &[MaterialInfo], requested: &str) -> Option<String> {
    let needle = requested.to_ascii_lowercase();
    materials
        .iter()
        .find(|m| m.id.eq_ignore_ascii_case(requested))
        .or_else(|| {
            materials
                .iter()
                .find(|m| m.display_name.to_ascii_lowercase().contains(&needle))
        })
        .map(|m| m.id.clone())
}
