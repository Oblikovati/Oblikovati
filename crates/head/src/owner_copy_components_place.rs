// SPDX-License-Identifier: GPL-2.0-only
//! Dark shaded placement preview and file-backed commit for Assembly Copy Components.
use super::*;
use oblikovati_api::types::Matrix;
use oblikovati_gui::GuiCopyComponentsStage;
use oblikovati_model::assembly_copy::{CopyComponentStatus, next_numbered_occurrence_name};
use oblikovati_viewport::ViewportScene;
use std::path::{Path, PathBuf};

const DARK_PREVIEW_COLOR: [f32; 4] = [0.20, 0.22, 0.25, 1.0];

pub(in crate::owner) fn ray_plane_point(line: [[f64; 3]; 2]) -> [f64; 3] {
    let origin = line[0];
    let dir = line[1];
    if dir[2].abs() > 1e-6 {
        let t = -origin[2] / dir[2];
        if t.is_finite() {
            return [origin[0] + dir[0] * t, origin[1] + dir[1] * t, 0.0];
        }
    }
    [origin[0], origin[1], 0.0]
}

fn translation_matrix(offset: [f64; 3]) -> Matrix {
    Matrix {
        cells: [
            1.0, 0.0, 0.0, offset[0], 0.0, 1.0, 0.0, offset[1], 0.0, 0.0, 1.0, offset[2], 0.0, 0.0,
            0.0, 1.0,
        ],
    }
}

fn occurrence_translation(cells: &[f64]) -> [f64; 3] {
    if cells.len() == 16 {
        [cells[3], cells[7], cells[11]]
    } else {
        [0.0, 0.0, 0.0]
    }
}

struct PendingPlacement {
    component_doc: u64,
    source_path: PathBuf,
    status: CopyComponentStatus,
    occurrence_name: String,
    output_base_name: String,
    display_name: String,
    source_translation: [f64; 3],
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
    pub(in crate::owner) fn build_copy_placement_preview(
        &mut self,
        document: u64,
        target: [f64; 3],
    ) -> Result<ViewportScene, String> {
        let items = self.collect_pending_placements(document)?;
        let anchor = anchor_translation(&items);
        let mut combined = self.part_scenes.empty().scene;
        for item in &items {
            let offset = [
                target[0] + (item.source_translation[0] - anchor[0]),
                target[1] + (item.source_translation[1] - anchor[1]),
                target[2] + (item.source_translation[2] - anchor[2]),
            ];
            let placement = translation_matrix(offset);
            let scene = self.part_scenes.component_preview_tinted(
                &mut self.files,
                item.component_doc,
                &placement,
                DARK_PREVIEW_COLOR,
            )?;
            combined.append_triangles(scene);
        }
        Ok(combined)
    }

    pub(in crate::owner) fn commit_copy_components_placement(
        &mut self,
        document: u64,
        line: [[f64; 3]; 2],
    ) -> Result<Option<bool>, String> {
        if !self.create_features.copy_components.active
            || self.create_features.copy_components.assembly != Some(document)
            || self.create_features.copy_components.stage != GuiCopyComponentsStage::Placing
        {
            return Ok(None);
        }
        let target = ray_plane_point(line);
        let ground_new = self.create_features.copy_components.ground_new_components;
        let items = self.collect_pending_placements(document)?;
        let anchor = anchor_translation(&items);
        let mut placed_count = 0_usize;
        for item in &items {
            let offset = [
                target[0] + (item.source_translation[0] - anchor[0]),
                target[1] + (item.source_translation[1] - anchor[1]),
                target[2] + (item.source_translation[2] - anchor[2]),
            ];
            let placement = translation_matrix(offset);
            let existing_names = self.existing_occurrence_names(document)?;
            let existing_refs: Vec<&str> = existing_names.iter().map(String::as_str).collect();
            match item.status {
                CopyComponentStatus::Copy => {
                    let dest_path = copy_component_file_to_source_path(
                        &item.source_path,
                        &item.output_base_name,
                    )?;
                    let occ_name =
                        next_numbered_occurrence_name(&existing_refs, &item.display_name);
                    self.document_host()
                        .place_component_file_with_grounded(
                            &dest_path,
                            &occ_name,
                            placement,
                            Some(ground_new),
                        )
                        .map_err(|cause| cause.to_string())?;
                    placed_count += 1;
                }
                CopyComponentStatus::Reuse => {
                    let occ_name =
                        next_numbered_occurrence_name(&existing_refs, &item.occurrence_name);
                    self.document_host()
                        .place_reused_component_with_grounded(
                            item.component_doc,
                            &occ_name,
                            placement,
                            ground_new,
                        )
                        .map_err(|cause| cause.to_string())?;
                    placed_count += 1;
                }
                CopyComponentStatus::Exclude => {}
            }
        }
        self.create_features
            .copy_components
            .session_ground_new_components = ground_new;
        self.create_features.copy_components.reset_active();
        self.selected_occurrence = None;
        self.command_notice = Some(DesktopCommandNotice::Ready);
        if placed_count > 0
            && let Ok(session) = self.files.workspace().session(document)
            && let Some(rows) = &session.snapshot().assembly
            && let Some(last_ordinal) = rows.len().checked_sub(1)
        {
            self.create_features.copy_components.hovered_occurrence = Some((
                document,
                vec![(document, session.generation(), last_ordinal)],
            ));
        }
        self.part_scenes.invalidate_presentation();
        Ok(Some(true))
    }

    fn existing_occurrence_names(&self, document: u64) -> Result<Vec<String>, String> {
        let session = self
            .files
            .workspace()
            .session(document)
            .map_err(|cause| cause.to_string())?;
        Ok(session
            .snapshot()
            .assembly
            .iter()
            .flatten()
            .map(|row| row.name.clone())
            .collect())
    }

    fn collect_pending_placements(&self, document: u64) -> Result<Vec<PendingPlacement>, String> {
        let session = self
            .files
            .workspace()
            .session(document)
            .map_err(|cause| cause.to_string())?;
        let occurrences = session
            .snapshot()
            .assembly
            .as_ref()
            .ok_or_else(|| format!("document {document}: expected an assembly"))?;
        let mut items = Vec::new();
        for row in &self.create_features.copy_components.rows {
            if row.status == CopyComponentStatus::Exclude {
                continue;
            }
            let Some(&(_, _, ordinal)) = row.path.first() else {
                continue;
            };
            let Some(record) = occurrences.get(ordinal) else {
                continue;
            };
            let component_doc = self
                .files
                .document_reference(document, &record.component)
                .ok_or_else(|| {
                    format!(
                        "occurrence {:?} component {:?}: expected a resolved component",
                        record.name, record.component
                    )
                })?;
            let source_path = self
                .files
                .path(component_doc)
                .map_err(|cause| cause.to_string())?
                .to_path_buf();
            items.push(PendingPlacement {
                component_doc,
                source_path,
                status: row.status,
                occurrence_name: row.occurrence_name.clone(),
                output_base_name: row.output_base_name.clone(),
                display_name: row.display_name.clone(),
                source_translation: occurrence_translation(&record.transform),
            });
        }
        Ok(items)
    }
}

fn anchor_translation(items: &[PendingPlacement]) -> [f64; 3] {
    items
        .first()
        .map_or([0.0, 0.0, 0.0], |first| first.source_translation)
}

fn copy_component_file_to_source_path(source: &Path, output_base: &str) -> Result<PathBuf, String> {
    let parent = source
        .parent()
        .ok_or_else(|| format!("source path {source:?}: expected a parent directory"))?;
    let extension = source
        .extension()
        .and_then(|ext| ext.to_str())
        .unwrap_or("opd");
    let destination = parent.join(format!("{output_base}.{extension}"));
    std::fs::copy(source, &destination)
        .map_err(|cause| format!("copy component file {source:?} -> {destination:?}: {cause}"))?;
    Ok(destination)
}
