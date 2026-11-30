// SPDX-License-Identifier: GPL-2.0-only
//! Owner state machine, selection, highlighting, and live viewport input for Copy Components.
use super::*;
use oblikovati_gui::{
    GuiCopyComponentsAction, GuiCopyComponentsRow, GuiCopyComponentsStage, GuiCopyComponentsState,
    GuiOccurrencePath,
};
use oblikovati_model::assembly_copy::{
    CopyComponentNamingRow, CopyComponentStatus, DEFAULT_DISPLAY_NAME_RULE, DEFAULT_FILE_NAME_RULE,
    apply_naming_rules, proposed_assembly_copy_name,
};
use oblikovati_viewport::{ViewportEvent, ViewportInput, ViewportKey};
use std::collections::BTreeMap;

const BLUE_HIGHLIGHT: [f32; 4] = [0.12, 0.42, 0.95, 1.0];
const TURQUOISE_HIGHLIGHT: [f32; 4] = [0.10, 0.80, 0.82, 1.0];
const GREEN_HOVER_HIGHLIGHT: [f32; 4] = [0.18, 0.78, 0.32, 1.0];

pub(in crate::owner) struct CopyComponentsOwnerState {
    pub(in crate::owner) active: bool,
    pub(in crate::owner) assembly: Option<u64>,
    pub(in crate::owner) stage: GuiCopyComponentsStage,
    pub(in crate::owner) rows: Vec<GuiCopyComponentsRow>,
    pub(in crate::owner) focused_row: Option<usize>,
    pub(in crate::owner) copy_relationships: bool,
    pub(in crate::owner) ground_new_components: bool,
    pub(in crate::owner) session_ground_new_components: bool,
    pub(in crate::owner) reuse_standard_content: bool,
    pub(in crate::owner) additional_options_expanded: bool,
    pub(in crate::owner) file_name_rule: String,
    pub(in crate::owner) display_name_rule: String,
    pub(in crate::owner) increment_enabled: bool,
    pub(in crate::owner) create_new_assembly: bool,
    pub(in crate::owner) placement_cursor: Option<[f64; 3]>,
    pub(in crate::owner) placement_preview: Option<oblikovati_viewport::ViewportScene>,
    pub(in crate::owner) hovered_occurrence: Option<(u64, GuiOccurrencePath)>,
}

impl Default for CopyComponentsOwnerState {
    fn default() -> Self {
        Self {
            active: false,
            assembly: None,
            stage: GuiCopyComponentsStage::Status,
            rows: Vec::new(),
            focused_row: None,
            copy_relationships: true,
            ground_new_components: false,
            session_ground_new_components: false,
            reuse_standard_content: true,
            additional_options_expanded: false,
            file_name_rule: DEFAULT_FILE_NAME_RULE.into(),
            display_name_rule: DEFAULT_DISPLAY_NAME_RULE.into(),
            increment_enabled: true,
            create_new_assembly: false,
            placement_cursor: None,
            placement_preview: None,
            hovered_occurrence: None,
        }
    }
}

impl CopyComponentsOwnerState {
    pub(in crate::owner) fn refresh_naming(&mut self) {
        let mut naming: Vec<CopyComponentNamingRow> = self
            .rows
            .iter()
            .map(|row| CopyComponentNamingRow {
                occurrence_name: row.occurrence_name.clone(),
                source_stem: row.source_stem.clone(),
                status: row.status,
                output_base_name: row.output_base_name.clone(),
                display_name: row.display_name.clone(),
            })
            .collect();
        self.increment_enabled =
            apply_naming_rules(&mut naming, &self.file_name_rule, &self.display_name_rule);
        for (row, updated) in self.rows.iter_mut().zip(naming) {
            row.output_base_name = updated.output_base_name;
            row.display_name = updated.display_name;
        }
    }

    pub(in crate::owner) fn reset_active(&mut self) {
        self.active = false;
        self.assembly = None;
        self.stage = GuiCopyComponentsStage::Status;
        self.rows.clear();
        self.focused_row = None;
        self.placement_cursor = None;
        self.placement_preview = None;
    }
}

impl<
    O: TransactionObserver,
    W: WorkspaceObserver,
    F: DocumentFiles,
    G: GuidSource,
    R: DocumentObserverFactory<Observer = O> + HeadInvalidation,
    S: DispatchWakeup,
> DesktopOwner<O, W, F, G, R, S>
{
    pub(in crate::owner) fn gui_copy_components_state(
        &self,
        document: u64,
    ) -> Option<GuiCopyComponentsState> {
        let state = &self.create_features.copy_components;
        if !state.active || state.assembly != Some(document) {
            return None;
        }
        let assembly_name = self
            .files
            .document_info(document)
            .map(|info| info.name)
            .unwrap_or_else(|_| "Assembly".into());
        Some(GuiCopyComponentsState {
            document,
            assembly_name: assembly_name.clone(),
            stage: state.stage,
            rows: state.rows.clone(),
            focused_row: state.focused_row,
            copy_relationships: state.copy_relationships,
            ground_new_components: state.ground_new_components,
            reuse_standard_content: state.reuse_standard_content,
            additional_options_expanded: state.additional_options_expanded,
            file_name_rule: state.file_name_rule.clone(),
            display_name_rule: state.display_name_rule.clone(),
            increment_enabled: state.increment_enabled,
            increment_checked: false,
            create_new_assembly: state.create_new_assembly,
            proposed_assembly_name: proposed_assembly_copy_name(&assembly_name),
            placement_preview_active: state.placement_preview.is_some(),
        })
    }

    pub(in crate::owner) fn copy_components_action_from_gui(
        &mut self,
        action: GuiCopyComponentsAction,
    ) -> Result<bool, String> {
        let document = self
            .files
            .workspace()
            .active_document()
            .ok_or_else(|| "copy components: expected an active assembly".to_string())?;
        if let GuiCopyComponentsAction::AddFlushRelationship {
            path,
            plane,
            offset,
        } = action
        {
            self.document_host()
                .add_occurrence_flush_relationship(document, &path, &plane, offset)
                .map_err(|cause| cause.to_string())?;
            return Ok(true);
        }
        match action {
            GuiCopyComponentsAction::Open => {
                let state = &mut self.create_features.copy_components;
                let remembered_ground = state.session_ground_new_components;
                state.reset_active();
                state.active = true;
                state.assembly = Some(document);
                state.stage = GuiCopyComponentsStage::Status;
                state.copy_relationships = true;
                state.ground_new_components = remembered_ground;
                state.reuse_standard_content = true;
                state.additional_options_expanded = false;
                state.file_name_rule = DEFAULT_FILE_NAME_RULE.into();
                state.display_name_rule = DEFAULT_DISPLAY_NAME_RULE.into();
                state.increment_enabled = true;
                state.create_new_assembly = false;
                state.hovered_occurrence = None;
                self.selected_occurrence = None;
                self.part_scenes.invalidate_presentation();
                Ok(true)
            }
            GuiCopyComponentsAction::Cancel => {
                self.create_features.copy_components.reset_active();
                self.create_features.copy_components.hovered_occurrence = None;
                self.selected_occurrence = None;
                self.command_notice = Some(DesktopCommandNotice::Ready);
                self.part_scenes.invalidate_presentation();
                Ok(true)
            }
            GuiCopyComponentsAction::Next => {
                let state = &mut self.create_features.copy_components;
                if state.active
                    && state
                        .rows
                        .iter()
                        .any(|row| row.status != CopyComponentStatus::Exclude)
                {
                    state.refresh_naming();
                    state.stage = GuiCopyComponentsStage::FileNames;
                    return Ok(true);
                }
                Ok(false)
            }
            GuiCopyComponentsAction::ReturnToSelection => {
                let state = &mut self.create_features.copy_components;
                if state.active {
                    state.stage = GuiCopyComponentsStage::Status;
                    state.placement_preview = None;
                    return Ok(true);
                }
                Ok(false)
            }
            GuiCopyComponentsAction::AcceptFileNames => {
                if !self.create_features.copy_components.active {
                    return Ok(false);
                }
                self.create_features.copy_components.refresh_naming();
                self.create_features.copy_components.stage = GuiCopyComponentsStage::Placing;
                let initial_target = self
                    .create_features
                    .copy_components
                    .placement_cursor
                    .unwrap_or([0.0, 25.0, 0.0]);
                let preview = self.build_copy_placement_preview(document, initial_target)?;
                self.create_features.copy_components.placement_cursor = Some(initial_target);
                self.create_features.copy_components.placement_preview = Some(preview);
                self.part_scenes.invalidate_presentation();
                Ok(true)
            }
            GuiCopyComponentsAction::FocusRow(index) => {
                let state = &mut self.create_features.copy_components;
                if index < state.rows.len() {
                    state.focused_row = Some(index);
                    self.part_scenes.invalidate_presentation();
                    return Ok(true);
                }
                Ok(false)
            }
            GuiCopyComponentsAction::SetRowStatus { index, status } => {
                let state = &mut self.create_features.copy_components;
                if let Some(row) = state.rows.get_mut(index) {
                    row.status = status;
                    state.refresh_naming();
                    self.part_scenes.invalidate_presentation();
                    return Ok(true);
                }
                Ok(false)
            }
            GuiCopyComponentsAction::SetCopyRelationships(value) => {
                self.create_features.copy_components.copy_relationships = value;
                Ok(true)
            }
            GuiCopyComponentsAction::SetGroundNewComponents(value) => {
                self.create_features.copy_components.ground_new_components = value;
                Ok(true)
            }
            GuiCopyComponentsAction::SetAdditionalOptionsExpanded(value) => {
                self.create_features
                    .copy_components
                    .additional_options_expanded = value;
                Ok(true)
            }
            GuiCopyComponentsAction::SetReuseStandardContent(value) => {
                self.create_features.copy_components.reuse_standard_content = value;
                Ok(true)
            }
            GuiCopyComponentsAction::SetFileNameRule(rule) => {
                let state = &mut self.create_features.copy_components;
                state.file_name_rule = rule;
                state.refresh_naming();
                Ok(true)
            }
            GuiCopyComponentsAction::SetDisplayNameRule(rule) => {
                let state = &mut self.create_features.copy_components;
                state.display_name_rule = rule;
                state.refresh_naming();
                Ok(true)
            }
            GuiCopyComponentsAction::SetCreateNewAssembly(value) => {
                self.create_features.copy_components.create_new_assembly = value;
                Ok(true)
            }
            GuiCopyComponentsAction::AddFlushRelationship { .. } => Ok(false),
        }
    }

    pub(in crate::owner) fn copy_components_select_occurrence(
        &mut self,
        document: u64,
        path: &GuiOccurrencePath,
    ) -> Result<Option<bool>, String> {
        if !self.create_features.copy_components.active
            || self.create_features.copy_components.assembly != Some(document)
            || self.create_features.copy_components.stage != GuiCopyComponentsStage::Status
        {
            return Ok(None);
        }
        let Some(&(_, _, ordinal)) = path.first() else {
            return Ok(Some(false));
        };
        let session = self
            .files
            .workspace()
            .session(document)
            .map_err(|cause| cause.to_string())?;
        let Some(record) = session
            .snapshot()
            .assembly
            .as_ref()
            .and_then(|rows| rows.get(ordinal))
        else {
            return Ok(Some(false));
        };
        let occurrence_name = record.name.clone();
        let source_stem = std::path::Path::new(&record.component)
            .file_stem()
            .and_then(|stem| stem.to_str())
            .filter(|stem| !stem.is_empty())
            .unwrap_or(&record.name)
            .to_owned();
        let state = &mut self.create_features.copy_components;
        if !state.rows.iter().any(|row| row.path == *path) {
            state.rows.push(GuiCopyComponentsRow {
                path: path.clone(),
                occurrence_name,
                source_stem,
                status: CopyComponentStatus::Copy,
                output_base_name: String::new(),
                display_name: String::new(),
            });
            state.refresh_naming();
        }
        self.part_scenes.invalidate_presentation();
        Ok(Some(true))
    }

    pub(in crate::owner) fn copy_components_occurrence_highlights(
        &self,
        document: u64,
    ) -> BTreeMap<GuiOccurrencePath, [f32; 4]> {
        let mut highlights = BTreeMap::new();
        let state = &self.create_features.copy_components;
        if state.active && state.assembly == Some(document) {
            if matches!(
                state.stage,
                GuiCopyComponentsStage::Status | GuiCopyComponentsStage::FileNames
            ) {
                for (index, row) in state.rows.iter().enumerate() {
                    if row.status == CopyComponentStatus::Exclude {
                        continue;
                    }
                    let color = if state.focused_row == Some(index) {
                        TURQUOISE_HIGHLIGHT
                    } else {
                        BLUE_HIGHLIGHT
                    };
                    highlights.insert(row.path.clone(), color);
                }
            }
            return highlights;
        }
        if let Some((doc, path)) = &state.hovered_occurrence
            && *doc == document
        {
            highlights.insert(path.clone(), GREEN_HOVER_HIGHLIGHT);
        }
        highlights
    }

    pub(in crate::owner) fn process_copy_components_inputs(
        &mut self,
        inputs: &[ViewportEvent],
        window: &dyn crate::HeadWindow,
    ) -> Result<bool, String> {
        let mut changed = false;
        let active_doc = self.files.workspace().active_document();
        for event in inputs {
            if matches!(
                event,
                ViewportEvent::Input(ViewportInput::Key {
                    key: ViewportKey::Cancel,
                    pressed: true,
                })
            ) && self.create_features.copy_components.active
            {
                self.create_features.copy_components.reset_active();
                self.command_notice = Some(DesktopCommandNotice::Ready);
                self.part_scenes.invalidate_presentation();
                changed = true;
                continue;
            }
            if let ViewportEvent::Input(ViewportInput::Motion { position, .. }) = event
                && let Some(doc) = active_doc
            {
                if self.create_features.copy_components.active
                    && self.create_features.copy_components.assembly == Some(doc)
                    && self.create_features.copy_components.stage == GuiCopyComponentsStage::Placing
                {
                    if let Ok(line) = window.view_line(*position) {
                        let target = super::owner_copy_components_place::ray_plane_point(line);
                        self.create_features.copy_components.placement_cursor = Some(target);
                        if let Ok(preview) = self.build_copy_placement_preview(doc, target) {
                            self.create_features.copy_components.placement_preview = Some(preview);
                            self.part_scenes.invalidate_presentation();
                            changed = true;
                        }
                    }
                } else if !self.create_features.copy_components.active
                    && self
                        .files
                        .workspace()
                        .session(doc)
                        .ok()
                        .is_some_and(|s| s.snapshot().assembly.is_some())
                    && let Ok(line) = window.view_line(*position)
                    && let Ok(hit) = self
                        .part_scenes
                        .occurrence_on_line(&mut self.files, doc, line)
                {
                    let next = hit.map(|path| (doc, path));
                    if self.create_features.copy_components.hovered_occurrence != next {
                        self.create_features.copy_components.hovered_occurrence = next;
                        self.part_scenes.invalidate_presentation();
                        changed = true;
                    }
                }
            }
        }
        Ok(changed)
    }
}
