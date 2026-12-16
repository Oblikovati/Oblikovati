// SPDX-License-Identifier: GPL-2.0-only
//! Dockable Mirror Components dialog for the Assembly environment.
mod controls;
mod types;

pub use types::{
    GuiAssemblyMirrorAction, GuiAssemblyMirrorCommitRow, GuiAssemblyMirrorPick,
    GuiAssemblyMirrorRequest, GuiAssemblyMirrorStage,
};

use crate::declarative::view_models::assembly_dialogs::{
    DEFAULT_MIRROR_FILE_NAME_RULE, GuiAssemblyMirrorPlane as AssemblyMirrorPlane,
    GuiAssemblyMirrorStatus as AssemblyMirrorStatus,
    GuiMirrorFileNameTokens as MirrorFileNameTokens, evaluate_file_name_rule,
};
use crate::{
    GuiCommandState, GuiShellAction,
    application::document_creation::workspaces::WorkspaceArea,
    dockable_lifecycle::{DockRegistry, DockableState},
    dockable_window::DockableWindow,
};
use imgui::{Condition, Ui};
use std::path::Path;

const DIALOG_TITLE: &str = "Mirror Components";

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct AssemblyMirrorRow {
    pub(super) occurrence_path: Vec<(u64, u64, usize)>,
    pub(super) occurrence_name: String,
    pub(super) component: String,
    pub(super) status: AssemblyMirrorStatus,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct FileNameTableEntry {
    pub(super) source_name: String,
    pub(super) output_name: String,
    pub(super) location: String,
    pub(super) status: String,
}

pub(crate) struct AssemblyMirrorDialog {
    dock: DockableState,
    open: bool,
    document: Option<u64>,
    stage: GuiAssemblyMirrorStage,
    rows: Vec<AssemblyMirrorRow>,
    selected_row: Option<usize>,
    plane: Option<AssemblyMirrorPlane>,
    mirror_relationships: bool,
    ground_new_components: bool,
    options_expanded: bool,
    reuse_standard_content: bool,
    preview_mirrored: bool,
    preview_reused: bool,
    preview_standard_content: bool,
    create_new_assembly: bool,
    file_name_rule: String,
    consumed_pick_seq: u64,
    pending_origin_highlight: Option<usize>,
}

impl Default for AssemblyMirrorDialog {
    fn default() -> Self {
        Self {
            dock: DockableState::default(),
            open: false,
            document: None,
            stage: GuiAssemblyMirrorStage::Status,
            rows: Vec::new(),
            selected_row: None,
            plane: None,
            mirror_relationships: true,
            ground_new_components: false,
            options_expanded: false,
            reuse_standard_content: true,
            preview_mirrored: true,
            preview_reused: true,
            preview_standard_content: true,
            create_new_assembly: false,
            file_name_rule: DEFAULT_MIRROR_FILE_NAME_RULE.to_owned(),
            consumed_pick_seq: 0,
            pending_origin_highlight: None,
        }
    }
}

impl DockableWindow for AssemblyMirrorDialog {}

impl AssemblyMirrorDialog {
    pub(crate) fn register_dockable(&self, registry: &mut DockRegistry) -> Result<(), String> {
        registry.register::<Self>(DIALOG_TITLE, &self.dock)
    }

    #[cfg(test)]
    pub(crate) fn is_open(&self) -> bool {
        self.open
    }

    pub(crate) fn status_prompt(&self) -> Option<&'static str> {
        if !self.open {
            return None;
        }
        Some(match self.stage {
            GuiAssemblyMirrorStage::Status => "Select components and mirror plane",
            GuiAssemblyMirrorStage::FileNames => "Review mirror file names",
        })
    }

    pub(crate) fn take_origin_highlight(&mut self) -> Option<usize> {
        self.pending_origin_highlight.take()
    }

    pub(crate) fn open(&mut self, state: &GuiCommandState, actions: &mut Vec<GuiShellAction>) {
        let consumed = state
            .assembly_mirror_pick
            .as_ref()
            .map_or(0, |pick| pick.seq);
        *self = Self {
            open: true,
            document: state.document,
            consumed_pick_seq: consumed,
            ..Self::default()
        };
        actions.push(GuiShellAction::AssemblyMirror(
            GuiAssemblyMirrorAction::Open,
        ));
    }

    pub(crate) fn close(&mut self, actions: &mut Vec<GuiShellAction>) {
        if self.open {
            actions.push(GuiShellAction::AssemblyMirror(
                GuiAssemblyMirrorAction::Clear,
            ));
        }
        self.open = false;
        self.document = None;
        self.stage = GuiAssemblyMirrorStage::Status;
        self.pending_origin_highlight = None;
    }

    pub(super) fn select_plane(
        &mut self,
        plane: AssemblyMirrorPlane,
        actions: &mut Vec<GuiShellAction>,
    ) {
        self.plane = Some(plane);
        self.pending_origin_highlight = Some(plane.origin_row_index());
        actions.push(GuiShellAction::AssemblyMirror(
            GuiAssemblyMirrorAction::SelectPlane(Some(plane)),
        ));
    }

    pub(super) fn can_advance_to_file_names(&self) -> bool {
        self.plane.is_some()
            && self
                .rows
                .iter()
                .any(|row| row.status != AssemblyMirrorStatus::Exclude)
    }

    pub(super) fn has_new_files(&self) -> bool {
        self.create_new_assembly
            || self
                .rows
                .iter()
                .any(|row| row.status == AssemblyMirrorStatus::Mirror)
    }

    pub(super) fn can_accept(&self, state: &GuiCommandState) -> bool {
        if !self.can_advance_to_file_names() || state.document != self.document {
            return false;
        }
        if self.has_new_files() && self.file_name_rule.trim().is_empty() {
            return false;
        }
        true
    }

    pub(super) fn assembly_display_name(&self, state: &GuiCommandState) -> String {
        state
            .browser
            .as_ref()
            .map(|b| b.name.clone())
            .filter(|root| !root.is_empty())
            .unwrap_or_else(|| "Assembly".to_owned())
    }

    pub(super) fn build_file_name_entries(
        &self,
        state: &GuiCommandState,
    ) -> Vec<FileNameTableEntry> {
        let asm_file = assembly_source_file_name(state);
        let asm_stem = file_stem_or(&asm_file, "Assembly");
        let project_name = active_project_name(state);
        let mut entries = Vec::new();
        let asm_output = if self.create_new_assembly {
            self.evaluate_name(&asm_stem, &project_name, &asm_stem, 1, "oad")
                .unwrap_or_default()
        } else {
            asm_file.clone()
        };
        entries.push(FileNameTableEntry {
            source_name: asm_file,
            output_name: asm_output,
            location: "Source Path".to_owned(),
            status: if self.create_new_assembly {
                "New File".to_owned()
            } else {
                "Existing".to_owned()
            },
        });
        let mut unique = 1u32;
        for row in self
            .rows
            .iter()
            .filter(|row| row.status == AssemblyMirrorStatus::Mirror)
        {
            let comp_file = component_file_name(&row.component);
            let comp_stem = file_stem_or(&comp_file, &row.occurrence_name);
            let output_name = self
                .evaluate_name(&asm_stem, &project_name, &comp_stem, unique, "opd")
                .unwrap_or_default();
            unique = unique.saturating_add(1);
            entries.push(FileNameTableEntry {
                source_name: row.occurrence_name.clone(),
                output_name,
                location: "Source Path".to_owned(),
                status: "New File".to_owned(),
            });
        }
        entries
    }

    pub(super) fn build_commit_request(
        &self,
        state: &GuiCommandState,
    ) -> Option<GuiAssemblyMirrorRequest> {
        let document = state.document?;
        let plane = self.plane?;
        let asm_file = assembly_source_file_name(state);
        let asm_stem = file_stem_or(&asm_file, "Assembly");
        let project_name = active_project_name(state);
        let assembly_output_name = if self.create_new_assembly {
            Some(
                self.evaluate_name(&asm_stem, &project_name, &asm_stem, 1, "oad")
                    .ok()?,
            )
        } else {
            None
        };
        let mut unique = 1u32;
        let mut commit_rows = Vec::new();
        for row in &self.rows {
            if row.status == AssemblyMirrorStatus::Exclude {
                continue;
            }
            let output_file_name = if row.status == AssemblyMirrorStatus::Mirror {
                let comp_file = component_file_name(&row.component);
                let comp_stem = file_stem_or(&comp_file, &row.occurrence_name);
                let name = self
                    .evaluate_name(&asm_stem, &project_name, &comp_stem, unique, "opd")
                    .ok()?;
                unique = unique.saturating_add(1);
                Some(name)
            } else {
                None
            };
            commit_rows.push(GuiAssemblyMirrorCommitRow {
                occurrence_path: row.occurrence_path.clone(),
                occurrence_name: row.occurrence_name.clone(),
                component: row.component.clone(),
                status: row.status,
                output_file_name,
            });
        }
        Some(GuiAssemblyMirrorRequest {
            document,
            generation: state.document_generation.unwrap_or(0),
            plane,
            mirror_relationships: self.mirror_relationships,
            ground_new_components: self.ground_new_components,
            reuse_standard_content: self.reuse_standard_content,
            create_new_assembly: self.create_new_assembly,
            assembly_output_name,
            rows: commit_rows,
        })
    }

    fn evaluate_name(
        &self,
        assembly_name: &str,
        project_name: &str,
        source_file_name: &str,
        unique_number: u32,
        extension: &str,
    ) -> Result<String, String> {
        let tokens = MirrorFileNameTokens {
            assembly_name,
            project_name,
            source_file_name,
            year: 2026,
            month: 11,
            day: 29,
            unique_number,
        };
        evaluate_file_name_rule(&self.file_name_rule, &tokens, extension)
    }

    fn absorb_pick(&mut self, state: &GuiCommandState) {
        let Some(pick) = state.assembly_mirror_pick.as_ref() else {
            return;
        };
        if Some(pick.document) != self.document || pick.seq <= self.consumed_pick_seq {
            return;
        }
        self.consumed_pick_seq = pick.seq;
        if let Some(existing) = self
            .rows
            .iter()
            .position(|row| row.occurrence_path == pick.occurrence_path)
        {
            self.selected_row = Some(existing);
            return;
        }
        self.rows.push(AssemblyMirrorRow {
            occurrence_path: pick.occurrence_path.clone(),
            occurrence_name: pick.occurrence_name.clone(),
            component: pick.component.clone(),
            status: AssemblyMirrorStatus::Mirror,
        });
        self.selected_row = Some(self.rows.len().saturating_sub(1));
    }

    pub(crate) fn panel(
        &mut self,
        ui: &Ui,
        state: &GuiCommandState,
        area: WorkspaceArea,
        actions: &mut Vec<GuiShellAction>,
    ) {
        if !self.open {
            return;
        }
        if state.document != self.document
            || state.document_type != Some(oblikovati_api::types::DOCUMENT_ASSEMBLY)
        {
            self.close(actions);
            return;
        }
        self.absorb_pick(state);
        let (pos, size) = controls::configure_initial_window(ui, area);
        let mut keep_open = true;
        Self::dockable_window(ui, DIALOG_TITLE, &mut keep_open)
            .position(pos, Condition::FirstUseEver)
            .size(size, Condition::FirstUseEver)
            .build(|| {
                crate::accessibility::record_dialog(ui, DIALOG_TITLE);
                self.draw_body(ui, state, actions);
            });
        if !keep_open && self.open {
            self.close(actions);
        }
    }
}

fn assembly_source_file_name(state: &GuiCommandState) -> String {
    let root = state
        .browser
        .as_ref()
        .map(|b| b.name.as_str())
        .filter(|s| !s.is_empty())
        .unwrap_or("Assembly");
    format!("{root}.oad")
}

fn component_file_name(component: &str) -> String {
    Path::new(component)
        .file_name()
        .and_then(|s| s.to_str())
        .filter(|s| !s.is_empty())
        .unwrap_or(component)
        .to_owned()
}

fn file_stem_or(file_name: &str, fallback: &str) -> String {
    Path::new(file_name)
        .file_stem()
        .and_then(|s| s.to_str())
        .filter(|s| !s.is_empty())
        .unwrap_or(fallback)
        .to_owned()
}

fn active_project_name(state: &GuiCommandState) -> String {
    state
        .projects
        .iter()
        .find(|p| p.active)
        .map(|p| p.name.clone())
        .unwrap_or_else(|| "Default".to_owned())
}

#[cfg(test)]
mod tests {
    use super::*;
    use oblikovati_api::types::DOCUMENT_ASSEMBLY;

    fn assembly_state() -> GuiCommandState {
        GuiCommandState {
            document: Some(1),
            document_type: Some(DOCUMENT_ASSEMBLY),
            document_generation: Some(2),
            ..GuiCommandState::default()
        }
    }

    #[test]
    fn defaults_and_status_transitions_match_specification() {
        let mut dialog = AssemblyMirrorDialog::default();
        let mut state = assembly_state();
        let mut actions = Vec::new();
        dialog.open(&state, &mut actions);
        assert!(dialog.is_open());
        assert_eq!(dialog.stage, GuiAssemblyMirrorStage::Status);
        assert!(dialog.rows.is_empty());
        assert!(!dialog.can_advance_to_file_names());
        assert!(dialog.mirror_relationships);
        assert!(!dialog.ground_new_components);
        assert!(dialog.reuse_standard_content);
        assert!(dialog.preview_mirrored);
        assert!(dialog.preview_reused);
        assert!(dialog.preview_standard_content);
        assert!(!dialog.create_new_assembly);

        state.assembly_mirror_pick = Some(GuiAssemblyMirrorPick {
            document: 1,
            generation: 2,
            seq: 1,
            occurrence_path: vec![(1, 2, 1)],
            occurrence_name: "LayoutComponent:2".into(),
            component: "extrusion/extrusion-rect-8mm.opd".into(),
        });
        dialog.absorb_pick(&state);
        assert_eq!(dialog.rows.len(), 1);
        assert!(!dialog.can_advance_to_file_names());

        dialog.select_plane(AssemblyMirrorPlane::Yz, &mut actions);
        assert!(dialog.can_advance_to_file_names());
        assert_eq!(dialog.take_origin_highlight(), Some(0));

        dialog.rows[0].status = AssemblyMirrorStatus::Exclude;
        assert!(!dialog.can_advance_to_file_names());
        dialog.rows[0].status = AssemblyMirrorStatus::Reuse;
        assert!(dialog.can_advance_to_file_names());
        let entries = dialog.build_file_name_entries(&state);
        assert_eq!(entries.len(), 1);
    }

    #[test]
    fn empty_rule_disables_ok_and_create_new_assembly_suffixes_row() {
        let mut dialog = AssemblyMirrorDialog::default();
        let mut state = assembly_state();
        let mut actions = Vec::new();
        dialog.open(&state, &mut actions);
        state.assembly_mirror_pick = Some(GuiAssemblyMirrorPick {
            document: 1,
            generation: 2,
            seq: 1,
            occurrence_path: vec![(1, 2, 1)],
            occurrence_name: "LayoutComponent:2".into(),
            component: "extrusion/extrusion-rect-8mm.opd".into(),
        });
        dialog.absorb_pick(&state);
        dialog.select_plane(AssemblyMirrorPlane::Yz, &mut actions);

        let entries = dialog.build_file_name_entries(&state);
        assert_eq!(entries.len(), 2);
        assert_eq!(entries[1].output_name, "extrusion-rect-8mm_MIR.opd");
        assert_eq!(entries[1].status, "New File");

        dialog.create_new_assembly = true;
        let entries_new = dialog.build_file_name_entries(&state);
        assert!(entries_new[0].output_name.ends_with("_MIR.oad"));
        assert_eq!(entries_new[0].status, "New File");

        dialog.file_name_rule.clear();
        assert!(!dialog.can_accept(&state));
        dialog.file_name_rule = DEFAULT_MIRROR_FILE_NAME_RULE.to_owned();
        assert!(dialog.can_accept(&state));
    }
}
