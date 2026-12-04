// SPDX-License-Identifier: GPL-2.0-only
//! Studio workspace windows, listers, panels, history view, SBD, selection sets,
//! shelves, stages, variants, and reference manager state (Milestone M49; Refs #4260, #4261).

use super::{StudioMaterialPreset, StudioShellState};
use crate::surfacing::ConstructionPlaneAid;
use crate::surfacing::curves::NurbsCurve3D;
use crate::surfacing::locators::{DeviationReport, SurfaceSectionSlice};
use crate::surfacing::primary_surfaces::NurbsSurfacePatch;
use std::collections::{BTreeMap, BTreeSet};

/// Canvas plane entry tracked by the Studio Canvas Lister.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StudioCanvasEntry {
    pub name: String,
    pub visible: bool,
    pub source_modified_after_import: bool,
}

/// Node in the Studio Scene Block Diagram (SBD) hierarchy.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StudioSbdNode {
    pub name: String,
    pub parent: Option<String>,
    pub children: Vec<String>,
}

/// Floating window geometry tracked by Gather Floating Windows.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StudioFloatingWindow {
    pub x: i32,
    pub y: i32,
    pub monitor_connected: bool,
}

/// Saved Studio Variant capturing visibility and shading overrides.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StudioVariant {
    pub name: String,
    pub hidden_objects: BTreeSet<String>,
    pub shading_preset: StudioMaterialPreset,
    pub referenced_surfaces: Vec<String>,
}

/// Externally referenced CAD file tracked by the Reference Manager.
#[derive(Clone, Debug)]
pub struct StudioReferencedFile {
    pub revision: u32,
    pub disk_revision: u32,
    pub patch: NurbsSurfacePatch,
    pub disk_patch: NurbsSurfacePatch,
    pub local_shader_override: Option<String>,
}

/// Tool shortcut item placed on a custom Studio Shelf.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StudioShelfItem {
    pub plugin_loaded: bool,
    pub greyed_out: bool,
    pub invoked_count: usize,
}

/// Studio workspace windows, listers, and organization state owned by the desktop shell.
#[derive(Clone, Debug)]
pub struct StudioWindowsState {
    pub canvases: Vec<StudioCanvasEntry>,
    pub canvas_lister_rows: Vec<(String, bool, Option<String>)>,
    pub layer_categories: BTreeMap<String, Vec<u32>>,
    pub control_panel_docked: bool,
    pub global_tessellation_on: bool,
    pub global_tessellation_tol: f64,
    pub effective_surface_tol: f64,
    pub cplanes: Vec<ConstructionPlaneAid>,
    pub active_cplane_name: String,
    pub section_slices: Vec<SurfaceSectionSlice>,
    pub promoted_section_curves: Vec<NurbsCurve3D>,
    pub deviation_reports: Vec<(String, DeviationReport)>,
    pub deviation_table_rows: Vec<(String, f64)>,
    pub max_display_threshold_mm: Option<f64>,
    pub deviation_comb_colors: Vec<(&'static str, f64)>,
    pub floating_windows: Vec<StudioFloatingWindow>,
    pub info_window_fields: BTreeMap<String, String>,
    pub layer_bar_visible: bool,
    pub layer_bar_scroll_arrows: bool,
    pub markups: Vec<String>,
    pub active_markup_idx: usize,
    pub markup_exportable: bool,
    pub history_nodes: Vec<(String, Vec<String>)>,
    pub history_suspended: bool,
    pub history_recompute_order: Vec<String>,
    pub history_highlighted_inputs: Vec<String>,
    pub object_lister_rows: Vec<String>,
    pub search_matches: Vec<String>,
    pub search_cycle_idx: usize,
    pub palette_visible: bool,
    pub referenced_file: Option<StudioReferencedFile>,
    pub sbd_nodes: BTreeMap<String, StudioSbdNode>,
    pub sbd_displayed_links: Vec<(String, String)>,
    pub selection_sets: BTreeMap<String, Vec<String>>,
    pub manual_update_on: bool,
    pub pending_set_selection: Option<String>,
    pub custom_shelves: BTreeMap<String, Vec<StudioShelfItem>>,
    pub stages: BTreeMap<String, Vec<String>>,
    pub current_stage: String,
    pub variants: BTreeMap<String, StudioVariant>,
    pub hidden_objects: BTreeSet<String>,
    pub warning_log: Vec<String>,
    pub workspace_bar_visible: bool,
    pub active_workspace_layout: String,
    pub prompt_message: Option<String>,
}

impl Default for StudioWindowsState {
    fn default() -> Self {
        Self {
            canvases: Vec::new(),
            canvas_lister_rows: Vec::new(),
            layer_categories: BTreeMap::new(),
            control_panel_docked: true,
            global_tessellation_on: false,
            global_tessellation_tol: 0.01,
            effective_surface_tol: 0.01,
            cplanes: vec![ConstructionPlaneAid::world("XY")],
            active_cplane_name: "XY".to_string(),
            section_slices: Vec::new(),
            promoted_section_curves: Vec::new(),
            deviation_reports: Vec::new(),
            deviation_table_rows: Vec::new(),
            max_display_threshold_mm: None,
            deviation_comb_colors: Vec::new(),
            floating_windows: Vec::new(),
            info_window_fields: BTreeMap::new(),
            layer_bar_visible: true,
            layer_bar_scroll_arrows: false,
            markups: Vec::new(),
            active_markup_idx: 0,
            markup_exportable: false,
            history_nodes: Vec::new(),
            history_suspended: false,
            history_recompute_order: Vec::new(),
            history_highlighted_inputs: Vec::new(),
            object_lister_rows: Vec::new(),
            search_matches: Vec::new(),
            search_cycle_idx: 0,
            palette_visible: true,
            referenced_file: None,
            sbd_nodes: BTreeMap::new(),
            sbd_displayed_links: Vec::new(),
            selection_sets: BTreeMap::new(),
            manual_update_on: false,
            pending_set_selection: None,
            custom_shelves: BTreeMap::new(),
            stages: BTreeMap::new(),
            current_stage: "StageA".to_string(),
            variants: BTreeMap::new(),
            hidden_objects: BTreeSet::new(),
            warning_log: Vec::new(),
            workspace_bar_visible: true,
            active_workspace_layout: "Default".to_string(),
            prompt_message: None,
        }
    }
}

impl StudioWindowsState {
    /// Populate Canvas Lister rows including `"File out-of-date"` badges.
    pub fn open_canvas_lister(&mut self) -> &[(String, bool, Option<String>)] {
        self.canvas_lister_rows = self
            .canvases
            .iter()
            .map(|c| {
                let status = c
                    .source_modified_after_import
                    .then(|| "File out-of-date".to_string());
                (c.name.clone(), c.visible, status)
            })
            .collect();
        &self.canvas_lister_rows
    }

    /// Resolve effective surface tessellation tolerance honoring Global Tessellation.
    pub fn resolve_surface_tessellation_tol(&mut self, surface_own_tol: f64) -> f64 {
        self.effective_surface_tol = if self.global_tessellation_on {
            self.global_tessellation_tol
        } else {
            surface_own_tol
        };
        self.effective_surface_tol
    }

    /// Attempt to delete a construction plane, protecting default XY/XZ/YZ planes.
    pub fn try_delete_cplane(&mut self, name: &str) -> bool {
        if matches!(name, "XY" | "XZ" | "YZ") && self.cplanes.iter().any(|p| p.name == name) {
            self.prompt_message =
                Some("Default planes (XY, XZ, YZ) are protected and cannot be deleted.".into());
            return false;
        }
        let before = self.cplanes.len();
        self.cplanes.retain(|p| p.name != name);
        self.cplanes.len() < before
    }

    /// Populate Deviation Table rows from registered deviation locators.
    pub fn open_deviation_table(&mut self) -> &[(String, f64)] {
        self.deviation_table_rows = self
            .deviation_reports
            .iter()
            .map(|(name, rep)| (name.clone(), rep.max_distance))
            .collect();
        &self.deviation_table_rows
    }

    /// Apply a max display threshold to deviation comb segments, greying out values above it.
    pub fn set_max_display_threshold(&mut self, threshold_mm: f64) {
        self.max_display_threshold_mm = Some(threshold_mm);
        for (color, val) in &mut self.deviation_comb_colors {
            if *val > threshold_mm {
                *color = "grey";
            }
        }
    }

    /// Gather off-screen or disconnected-monitor floating windows onto the main screen `[0..1920, 0..1080)`.
    pub fn gather_floating_windows(&mut self) {
        for win in &mut self.floating_windows {
            if !win.monitor_connected || !(0..1920).contains(&win.x) || !(0..1080).contains(&win.y)
            {
                win.x = 80;
                win.y = 80;
                win.monitor_connected = true;
            }
        }
    }

    /// Populate Information Window fields for 1 or more picked NURBS surfaces.
    pub fn populate_info_window(
        &mut self,
        picked_surfaces: &[String],
        surfaces: &BTreeMap<String, NurbsSurfacePatch>,
    ) {
        self.info_window_fields.clear();
        if picked_surfaces.len() == 1 {
            let name = &picked_surfaces[0];
            if let Some(patch) = surfaces.get(name) {
                let u_spans = patch.cv_grid.len() - patch.u_degree;
                let v_spans = patch.cv_grid[0].len() - patch.v_degree;
                self.info_window_fields.insert("Name".into(), name.clone());
                self.info_window_fields
                    .insert("U Degree".into(), patch.u_degree.to_string());
                self.info_window_fields
                    .insert("V Degree".into(), patch.v_degree.to_string());
                self.info_window_fields
                    .insert("U Spans".into(), u_spans.to_string());
                self.info_window_fields
                    .insert("V Spans".into(), v_spans.to_string());
            }
        } else if picked_surfaces.len() > 1 {
            let degrees: Vec<usize> = picked_surfaces
                .iter()
                .filter_map(|n| surfaces.get(n).map(|p| p.u_degree))
                .collect();
            let all_same = !degrees.is_empty() && degrees.windows(2).all(|w| w[0] == w[1]);
            self.info_window_fields.insert(
                "U Degree".into(),
                if all_same {
                    degrees[0].to_string()
                } else {
                    "—".into()
                },
            );
        }
    }

    /// Show Layer Bar and compute whether scroll arrows are needed (`layer_count > 12`).
    pub fn show_layer_bar(&mut self, layer_count: usize) {
        self.layer_bar_visible = true;
        self.layer_bar_scroll_arrows = layer_count > 12;
    }

    /// Advance active markup index with wrap-around.
    pub fn next_markup(&mut self) {
        if !self.markups.is_empty() {
            self.active_markup_idx = (self.active_markup_idx + 1) % self.markups.len();
        }
    }

    /// Highlight direct input nodes of `target` in the History Visualizer.
    pub fn highlight_history_inputs(&mut self, target: &str) -> &[String] {
        self.history_highlighted_inputs = self
            .history_nodes
            .iter()
            .find(|(name, _)| name == target)
            .map(|(_, inputs)| inputs.clone())
            .unwrap_or_default();
        &self.history_highlighted_inputs
    }

    /// Wildcard prefix search over `object_lister_rows` (e.g. `"door*"`).
    pub fn search_object_lister(&mut self, pattern: &str) -> &[String] {
        let prefix = pattern.trim_end_matches('*');
        self.search_matches = self
            .object_lister_rows
            .iter()
            .filter(|name| name.starts_with(prefix))
            .cloned()
            .collect();
        self.search_cycle_idx = 0;
        &self.search_matches
    }

    /// Cycle to the next search match in the Object Lister.
    pub fn next_search_match(&mut self) -> Option<&str> {
        if self.search_matches.is_empty() {
            return None;
        }
        self.search_cycle_idx = (self.search_cycle_idx + 1) % self.search_matches.len();
        self.search_matches
            .get(self.search_cycle_idx)
            .map(String::as_str)
    }

    /// Reload the active referenced file from disk, preserving any local shader override.
    pub fn reload_referenced_file(&mut self) -> bool {
        let Some(rf) = self.referenced_file.as_mut() else {
            return false;
        };
        rf.revision = rf.disk_revision;
        rf.patch = rf.disk_patch.clone();
        true
    }

    /// Build parent-child SBD links for display.
    pub fn open_sbd(&mut self) -> &[(String, String)] {
        self.sbd_displayed_links = self
            .sbd_nodes
            .values()
            .filter_map(|n| n.parent.as_ref().map(|p| (p.clone(), n.name.clone())))
            .collect();
        &self.sbd_displayed_links
    }

    /// Delete a group node and cascade-delete its children in the SBD.
    pub fn delete_sbd_group(&mut self, group_name: &str) -> bool {
        let Some(group) = self.sbd_nodes.remove(group_name) else {
            return false;
        };
        for child in group.children {
            self.sbd_nodes.remove(&child);
        }
        true
    }

    /// Refresh greyed-out state of all custom shelf items based on plugin load status.
    pub fn refresh_shelves(&mut self) {
        for items in self.custom_shelves.values_mut() {
            for item in items {
                item.greyed_out = !item.plugin_loaded;
            }
        }
    }

    /// Return `true` iff `object_id` belongs to `current_stage`.
    pub fn is_object_in_current_stage(&self, object_id: &str) -> bool {
        self.stages
            .get(&self.current_stage)
            .is_some_and(|objs| objs.iter().any(|o| o == object_id))
    }

    /// Restore a saved variant, applying visibility & shading and logging warnings for deleted surfaces.
    pub fn restore_variant(
        &mut self,
        variant_name: &str,
        live_surfaces: &BTreeMap<String, NurbsSurfacePatch>,
        shell: &mut StudioShellState,
    ) -> Result<(), String> {
        let variant = self
            .variants
            .get(variant_name)
            .cloned()
            .ok_or_else(|| format!("variant '{variant_name}' not found"))?;
        shell.material_preset = variant.shading_preset;
        self.hidden_objects.clear();
        for obj in &variant.referenced_surfaces {
            if !live_surfaces.contains_key(obj) {
                self.warning_log.push(format!(
                    "Variant '{}': skipped deleted object '{obj}'",
                    variant.name
                ));
            }
        }
        for hidden in &variant.hidden_objects {
            if live_surfaces.contains_key(hidden) {
                self.hidden_objects.insert(hidden.clone());
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gather_floating_windows_moves_offscreen_to_main_screen() {
        let mut win = StudioWindowsState::default();
        win.floating_windows.push(StudioFloatingWindow {
            x: 3200,
            y: -400,
            monitor_connected: false,
        });
        win.gather_floating_windows();
        assert!(win.floating_windows[0].monitor_connected);
        assert!((0..1920).contains(&win.floating_windows[0].x));
        assert!((0..1080).contains(&win.floating_windows[0].y));
    }

    #[test]
    fn default_xy_cplane_is_protected_from_deletion() {
        let mut win = StudioWindowsState::default();
        assert!(!win.try_delete_cplane("XY"));
        assert!(win.cplanes.iter().any(|p| p.name == "XY"));
        assert!(win.prompt_message.as_deref().unwrap().contains("protected"));
    }

    #[test]
    fn sbd_group_delete_cascades_to_children() {
        let mut win = StudioWindowsState::default();
        win.sbd_nodes.insert(
            "Group1".into(),
            StudioSbdNode {
                name: "Group1".into(),
                parent: None,
                children: vec!["A".into(), "B".into()],
            },
        );
        win.sbd_nodes.insert(
            "A".into(),
            StudioSbdNode {
                name: "A".into(),
                parent: Some("Group1".into()),
                children: Vec::new(),
            },
        );
        win.sbd_nodes.insert(
            "B".into(),
            StudioSbdNode {
                name: "B".into(),
                parent: Some("Group1".into()),
                children: Vec::new(),
            },
        );
        assert!(win.delete_sbd_group("Group1"));
        assert!(win.sbd_nodes.is_empty());
    }
}
