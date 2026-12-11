// SPDX-License-Identifier: GPL-2.0-only
//! Nested in-place assembly edit stack resolution, Return transitions, and undo/redo (#3960).
use super::*;
use oblikovati_gui::{GuiInPlaceEditState, GuiOccurrencePath};
use oblikovati_model::assembly_in_place::{
    InPlaceComponentKind, InPlaceEditLevel, InPlaceReturnTarget,
};

impl_desktop_owner! {
    pub(super) fn project_edit_stack(&self, doc: u64) -> Vec<GuiInPlaceEditState> {
        let Some(history) = self
            .create_features
            .assembly_in_place
            .edit_stacks
            .get(&doc)
        else {
            return Vec::new();
        };
        let mut projected = Vec::with_capacity(history.levels().len());
        let mut prefix = Vec::with_capacity(history.levels().len());
        for level in history.levels() {
            let Ok(session) = self.files.workspace().session(level.owner_document) else {
                break;
            };
            let Some(records) = session.snapshot().assembly.as_ref() else {
                break;
            };
            let Some((resolved_index, rec)) = resolve_level_record(records, level) else {
                break;
            };
            prefix.push((level.owner_document, session.generation(), resolved_index));
            let target_document = self
                .files
                .document_reference(level.owner_document, &rec.component)
                .or(level.target_document);
            projected.push(GuiInPlaceEditState {
                path: prefix.clone(),
                occurrence_name: rec.name.clone(),
                kind: crate::runtime::gui_dto_bridge::in_place_kind_to_gui(level.kind),
                target_document,
            });
        }
        projected
    }

    pub(super) fn enter_in_place_edit(&mut self, path: &GuiOccurrencePath) -> Result<bool, String> {
        let assembly = self.active_assembly_document()?;
        let Some(levels) = self.resolve_edit_stack(assembly, path)? else {
            return Ok(false);
        };
        let doc_labels = self.document_undo_labels(assembly)?;
        let changed = self
            .create_features
            .assembly_in_place
            .edit_stacks
            .entry(assembly)
            .or_default()
            .enter(levels, &doc_labels);
        Ok(changed)
    }

    pub(super) fn return_in_place(&mut self, target: InPlaceReturnTarget) -> Result<bool, String> {
        let assembly = self.active_assembly_document()?;
        let doc_labels = self.document_undo_labels(assembly)?;
        let changed = self
            .create_features
            .assembly_in_place
            .edit_stacks
            .get_mut(&assembly)
            .is_some_and(|history| history.return_to(target, &doc_labels));
        if changed {
            self.command_notice = Some(DesktopCommandNotice::Ready);
        }
        Ok(changed)
    }

    pub(super) fn record_created_in_place_level(
        &mut self,
        assembly: u64,
        occ_index: usize,
        occ_name: String,
        target_document: u64,
        kind: InPlaceComponentKind,
    ) -> Result<(), String> {
        let session_id = self
            .workspace_session(assembly)?
            .snapshot()
            .assembly
            .as_ref()
            .and_then(|records| records.get(occ_index))
            .map(|rec| rec.session_id)
            .unwrap_or(0);
        let doc_labels = self.document_undo_labels(assembly)?;
        let level = InPlaceEditLevel {
            owner_document: assembly,
            occurrence_session_id: session_id,
            occurrence_index: occ_index,
            occurrence_name: occ_name,
            target_document: Some(target_document),
            kind,
        };
        self.create_features
            .assembly_in_place
            .edit_stacks
            .entry(assembly)
            .or_default()
            .enter(vec![level], &doc_labels);
        Ok(())
    }

    pub(in crate::owner) fn gui_history_labels(
        &self,
        document: u64,
        session: &oblikovati_session::DocumentSession<O>,
    ) -> (Option<String>, Option<String>, Vec<String>) {
        let mut undo_labels: Vec<String> = session
            .undo_labels()
            .iter()
            .map(|&label| label.to_owned())
            .collect();
        let undo_label = self
            .in_place_undo_label(document, &undo_labels)
            .or_else(|| session.undo_label().map(str::to_owned));
        let redo_label = self
            .in_place_redo_label(document, &undo_labels)
            .or_else(|| session.redo_label().map(str::to_owned));
        undo_labels.extend(self.in_place_undo_labels(document, &undo_labels));
        (undo_label, redo_label, undo_labels)
    }

    pub(in crate::owner) fn in_place_undo_labels(
        &self,
        document: u64,
        doc_labels: &[String],
    ) -> Vec<String> {
        self.create_features
            .assembly_in_place
            .edit_stacks
            .get(&document)
            .map(|history| history.undo_labels_at(doc_labels))
            .unwrap_or_default()
    }

    pub(in crate::owner) fn in_place_undo_label(
        &self,
        document: u64,
        doc_labels: &[String],
    ) -> Option<String> {
        self.create_features
            .assembly_in_place
            .edit_stacks
            .get(&document)
            .and_then(|history| history.undo_label_at(doc_labels))
            .map(str::to_owned)
    }

    pub(in crate::owner) fn in_place_redo_label(
        &self,
        document: u64,
        doc_labels: &[String],
    ) -> Option<String> {
        self.create_features
            .assembly_in_place
            .edit_stacks
            .get(&document)
            .and_then(|history| history.redo_label_at(doc_labels))
            .map(str::to_owned)
    }

    pub(in crate::owner) fn try_undo_in_place_transition(
        &mut self,
        document: u64,
    ) -> Result<bool, String> {
        let doc_labels = self.document_undo_labels(document)?;
        let Some(history) = self
            .create_features
            .assembly_in_place
            .edit_stacks
            .get_mut(&document)
        else {
            return Ok(false);
        };
        Ok(history.undo_at(&doc_labels).is_some())
    }

    pub(in crate::owner) fn try_redo_in_place_transition(
        &mut self,
        document: u64,
    ) -> Result<bool, String> {
        let doc_labels = self.document_undo_labels(document)?;
        let Some(history) = self
            .create_features
            .assembly_in_place
            .edit_stacks
            .get_mut(&document)
        else {
            return Ok(false);
        };
        Ok(history.redo_at(&doc_labels).is_some())
    }

    fn document_undo_labels(&self, document: u64) -> Result<Vec<String>, String> {
        let session = self.workspace_session(document)?;
        Ok(session
            .undo_labels()
            .iter()
            .map(|label| (*label).to_owned())
            .collect())
    }

    fn resolve_edit_stack(
        &self,
        top_assembly: u64,
        path: &GuiOccurrencePath,
    ) -> Result<Option<Vec<InPlaceEditLevel>>, String> {
        if path.is_empty() {
            return Ok(None);
        }
        let mut expected_owner = top_assembly;
        let mut levels = Vec::with_capacity(path.len());
        for (step_idx, &(step_owner, _step_gen, occ_index)) in path.iter().enumerate() {
            if step_owner != expected_owner {
                return Ok(None);
            }
            let session = self.workspace_session(step_owner)?;
            let Some(records) = session.snapshot().assembly.as_ref() else {
                return Ok(None);
            };
            let Some(rec) = records.get(occ_index) else {
                return Ok(None);
            };
            if rec.virtual_ {
                return Ok(None);
            }
            let target_document = self.files.document_reference(step_owner, &rec.component);
            let kind = resolve_occurrence_kind(&self.files, step_owner, rec);
            levels.push(InPlaceEditLevel {
                owner_document: step_owner,
                occurrence_session_id: rec.session_id,
                occurrence_index: occ_index,
                occurrence_name: rec.name.clone(),
                target_document,
                kind,
            });
            if step_idx + 1 < path.len() {
                let Some(next_owner) = target_document else {
                    return Ok(None);
                };
                if kind != InPlaceComponentKind::Assembly {
                    return Ok(None);
                }
                expected_owner = next_owner;
            }
        }
        Ok(Some(levels))
    }
}

fn resolve_level_record<'a>(
    records: &'a [AssemblyOccurrenceRecipe],
    level: &InPlaceEditLevel,
) -> Option<(usize, &'a AssemblyOccurrenceRecipe)> {
    if level.occurrence_session_id != 0
        && let Some((index, rec)) = records
            .iter()
            .enumerate()
            .find(|(_, rec)| rec.session_id == level.occurrence_session_id)
    {
        return Some((index, rec));
    }
    records
        .get(level.occurrence_index)
        .map(|rec| (level.occurrence_index, rec))
}
