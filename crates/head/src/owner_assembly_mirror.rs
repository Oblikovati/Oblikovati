// SPDX-License-Identifier: GPL-2.0-only
//! DesktopOwner state, browser occurrence routing, and commit execution for Assembly Mirror Components.
use super::*;
use oblikovati_gui::{
    GuiAssemblyMirrorAction, GuiAssemblyMirrorCommitRow, GuiAssemblyMirrorPick,
    GuiAssemblyMirrorRequest,
};
use oblikovati_model::assembly_mirror::{
    AssemblyMirrorPlane, AssemblyMirrorStatus, mirror_transform, next_occurrence_name,
};
use std::path::Path;

#[derive(Default)]
pub(in crate::owner) struct AssemblyMirrorOwnerState {
    pub(in crate::owner) active: bool,
    pub(in crate::owner) plane: Option<AssemblyMirrorPlane>,
    pub(in crate::owner) pick_seq: u64,
    pub(in crate::owner) pick: Option<GuiAssemblyMirrorPick>,
}

impl_desktop_owner! {
    pub(in crate::owner) fn gui_assembly_mirror_pick(
        &self,
        document: u64,
        generation: u64,
    ) -> Option<GuiAssemblyMirrorPick> {
        self.create_features
            .assembly_mirror
            .pick
            .as_ref()
            .filter(|pick| pick.document == document && pick.generation == generation)
            .cloned()
    }

    pub(in crate::owner) fn resolve_assembly_browser_occurrence(
        &self,
        document: u64,
        path: &[(u64, u64, usize)],
    ) -> Result<Option<(u64, String, String)>, String> {
        let Some(&(_, _, index)) = path.first() else {
            return Ok(None);
        };
        let session = self.workspace_session(document)?;
        let Some(row) = session
            .snapshot()
            .assembly
            .as_ref()
            .and_then(|rows| rows.get(index))
        else {
            return Ok(None);
        };
        Ok(Some((
            session.generation(),
            row.name.clone(),
            row.component.clone(),
        )))
    }

    pub(in crate::owner) fn handle_assembly_mirror_browser_occurrence(
        &mut self,
        document: u64,
        path: &[(u64, u64, usize)],
    ) -> Result<bool, String> {
        if !self.create_features.assembly_mirror.active {
            return Ok(false);
        }
        let Some((generation, occurrence_name, component)) =
            self.resolve_assembly_browser_occurrence(document, path)?
        else {
            return Ok(false);
        };
        let state = &mut self.create_features.assembly_mirror;
        state.pick_seq = state.pick_seq.saturating_add(1);
        state.pick = Some(GuiAssemblyMirrorPick {
            document,
            generation,
            seq: state.pick_seq,
            occurrence_path: path.to_vec(),
            occurrence_name,
            component,
        });
        Ok(true)
    }

    pub(in crate::owner) fn assembly_mirror_command(
        &mut self,
        action: GuiAssemblyMirrorAction,
    ) -> Result<bool, String> {
        match action {
            GuiAssemblyMirrorAction::Open => {
                self.create_features.assembly_mirror.active = true;
                self.create_features.assembly_mirror.plane = None;
                Ok(false)
            }
            GuiAssemblyMirrorAction::Clear => {
                self.create_features.assembly_mirror = AssemblyMirrorOwnerState::default();
                self.command_notice = Some(DesktopCommandNotice::Ready);
                Ok(false)
            }
            GuiAssemblyMirrorAction::SelectPlane(plane) => {
                self.create_features.assembly_mirror.plane =
                    plane.map(crate::runtime::gui_dto_bridge::mirror_plane_from_gui);
                Ok(false)
            }
            GuiAssemblyMirrorAction::Commit(request) => self.commit_assembly_mirror(&request),
        }
    }

    fn commit_assembly_mirror(
        &mut self,
        request: &GuiAssemblyMirrorRequest,
    ) -> Result<bool, String> {
        if self.files.workspace().active_document() != Some(request.document) {
            return Err(format!(
                "assembly {}: expected the active assembly for Mirror Components",
                request.document
            ));
        }
        let source_rows = self.workspace_snapshot(request.document)?
            .assembly
            .clone()
            .ok_or_else(|| format!("document {}: expected an assembly", request.document))?;
        let mut existing_names: Vec<String> =
            source_rows.iter().map(|row| row.name.clone()).collect();

        for commit_row in &request.rows {
            if crate::runtime::gui_dto_bridge::mirror_status_from_gui(commit_row.status)
                == AssemblyMirrorStatus::Exclude
            {
                continue;
            }
            self.place_mirrored_row(request, &source_rows, commit_row, &mut existing_names)?;
        }
        self.create_features.assembly_mirror = AssemblyMirrorOwnerState::default();
        self.command_notice = Some(DesktopCommandNotice::Ready);
        Ok(true)
    }

    fn place_mirrored_row(
        &mut self,
        request: &GuiAssemblyMirrorRequest,
        source_rows: &[oblikovati_model::assembly::AssemblyOccurrenceRecipe],
        commit_row: &GuiAssemblyMirrorCommitRow,
        existing_names: &mut Vec<String>,
    ) -> Result<(), String> {
        let source = source_rows
            .iter()
            .find(|row| row.name == commit_row.occurrence_name)
            .ok_or_else(|| {
                format!(
                    "occurrence {:?}: expected an existing root occurrence in assembly {}",
                    commit_row.occurrence_name, request.document
                )
            })?;
        let placement = source.placement()?;
        let reuse = crate::runtime::gui_dto_bridge::mirror_status_from_gui(commit_row.status)
            == AssemblyMirrorStatus::Reuse;
        let plane = crate::runtime::gui_dto_bridge::mirror_plane_from_gui(request.plane);
        let transform = mirror_transform(&placement, plane, reuse);
        let comp_id = self
            .files
            .document_reference(request.document, &source.component)
            .ok_or_else(|| {
                format!(
                    "occurrence {:?} component {:?}: expected a resolved file-backed component",
                    source.name, source.component
                )
            })?;
        let source_path = self
            .files
            .path(comp_id)
            .map_err(|cause| cause.to_string())?
            .to_path_buf();
        let existing_refs: Vec<&str> = existing_names.iter().map(String::as_str).collect();
        let (target_path, new_name) = if reuse {
            let name = next_occurrence_name(&existing_refs, &source.name);
            (source_path, name)
        } else {
            let file_name = commit_row.output_file_name.as_deref().ok_or_else(|| {
                format!(
                    "occurrence {:?}: expected a proposed output file name for mirrored component",
                    source.name
                )
            })?;
            let parent = source_path.parent().ok_or_else(|| {
                format!(
                    "component path {source_path:?}: expected a parent directory for mirrored output"
                )
            })?;
            let out_path = parent.join(file_name);
            std::fs::copy(&source_path, &out_path).map_err(|cause| {
                format!("copy mirrored component {source_path:?} -> {out_path:?}: {cause}")
            })?;
            let stem = Path::new(file_name)
                .file_stem()
                .and_then(|s| s.to_str())
                .filter(|s| !s.is_empty())
                .unwrap_or(file_name);
            let name = next_occurrence_name(&existing_refs, stem);
            (out_path, name)
        };
        self.document_host()
            .place_component_file(&target_path, &new_name, transform)
            .map_err(|cause| cause.to_string())?;
        existing_names.push(new_name);
        Ok(())
    }
}
