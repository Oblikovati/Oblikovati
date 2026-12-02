// SPDX-License-Identifier: GPL-2.0-only
//! Document-qualified persistent occurrence identity encoding and exact path resolution (#3986).
use super::{DocumentFiles, FileWorkspace, TransactionObserver, WorkspaceObserver};
use oblikovati_model::{
    assembly::AssemblyOccurrenceRecipe,
    identity::{DocumentGuid, OccurrencePath, OccurrenceReference},
};
use std::collections::BTreeSet;

/// One validated leaf occurrence resolved through an exact document-qualified occurrence path.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ResolvedOccurrence {
    pub owner: u64,
    pub owner_guid: DocumentGuid,
    pub ordinal: usize,
    pub occurrence_id: u64,
    pub component_document: Option<u64>,
    pub path: OccurrencePath,
}

impl<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles> FileWorkspace<O, W, F> {
    /// Build a document-qualified persistent identity for a single live occurrence.
    ///
    /// Example: `let occ_ref = files.occurrence_reference(assembly, occ_id)?;`.
    pub fn occurrence_reference(
        &self,
        owner: u64,
        occurrence_id: u64,
    ) -> Result<OccurrenceReference, String> {
        let rows = self.validated_assembly_occurrences(owner)?;
        if !rows.iter().any(|row| row.session_id == occurrence_id) {
            return Err(format!(
                "assembly {owner} occurrence ID {occurrence_id}: expected a live occurrence"
            ));
        }
        let guid = self.document_guid(owner)?;
        OccurrenceReference::new(guid, occurrence_id)
    }

    /// Encode a current-session `(owner, generation, ordinal)` display path into a durable
    /// document-qualified `OccurrencePath`, rejecting stale generations or broken chains.
    ///
    /// Example: `let path = files.encode_occurrence_path(root, &[(root, gen, 0)])?;`.
    pub fn encode_occurrence_path(
        &self,
        root: u64,
        display_path: &[(u64, u64, usize)],
    ) -> Result<OccurrencePath, String> {
        if display_path.is_empty() {
            return Err(format!(
                "occurrence display path []: expected at least one occurrence under root {root}"
            ));
        }
        let mut expected_owner = root;
        let mut segments = Vec::with_capacity(display_path.len());
        let mut visited = BTreeSet::new();
        for (depth, &(owner, generation, ordinal)) in display_path.iter().enumerate() {
            if owner != expected_owner {
                return Err(format!(
                    "occurrence display path step {depth} owner {owner}: expected assembly document {expected_owner}"
                ));
            }
            if !visited.insert(owner) {
                return Err(format!(
                    "occurrence display path cycle at assembly document {owner}"
                ));
            }
            let session = self
                .workspace
                .session(owner)
                .map_err(|cause| cause.to_string())?;
            if session.generation() != generation {
                return Err(format!(
                    "occurrence display path step {depth} generation {generation}: expected current generation {} for document {owner}",
                    session.generation()
                ));
            }
            let rows = self.validated_assembly_occurrences(owner)?;
            let row = rows.get(ordinal).ok_or_else(|| {
                format!(
                    "occurrence display path step {depth} ordinal {ordinal}: expected an occurrence in assembly {owner} (len {})",
                    rows.len()
                )
            })?;
            let guid = self.document_guid(owner)?;
            segments.push(OccurrenceReference::new(guid, row.session_id)?);
            if depth + 1 < display_path.len() {
                expected_owner = self.resolve_child_assembly(owner, row)?;
            }
        }
        OccurrencePath::new(segments)
    }

    /// Resolve a durable document-qualified occurrence path against live workspace documents.
    ///
    /// Rejects empty, malformed, unqualified, wrong-document, missing, stale, and ambiguous paths.
    /// Example: `let resolved = files.resolve_occurrence_path(root, &path_strings)?;`.
    pub fn resolve_occurrence_path(
        &self,
        root: u64,
        raw_path: &[String],
    ) -> Result<ResolvedOccurrence, String> {
        if raw_path.is_empty() {
            return Err(format!(
                "occurrence path []: expected at least one document-qualified occurrence under root {root}"
            ));
        }
        let mut current_owner = root;
        let mut visited = BTreeSet::new();
        let mut parsed_segments = Vec::with_capacity(raw_path.len());
        for (depth, segment) in raw_path.iter().enumerate() {
            if !visited.insert(current_owner) {
                return Err(format!(
                    "occurrence path cycle at assembly document {current_owner}"
                ));
            }
            let owner_guid = self.document_guid(current_owner)?;
            let occ_id = OccurrenceReference::parse_for_document(segment, owner_guid)?;
            let rows = self.validated_assembly_occurrences(current_owner)?;
            let (ordinal, row) = rows
                .iter()
                .enumerate()
                .find(|(_, row)| row.session_id == occ_id)
                .ok_or_else(|| {
                    format!(
                        "occurrence reference {segment:?} in assembly {current_owner}: occurrence ID {occ_id} not found (missing or stale)"
                    )
                })?;
            parsed_segments.push(OccurrenceReference::new(owner_guid, occ_id)?);
            let component_document = row
                .component_reference()
                .and_then(|name| self.document_reference(current_owner, name));
            if depth + 1 == raw_path.len() {
                return Ok(ResolvedOccurrence {
                    owner: current_owner,
                    owner_guid,
                    ordinal,
                    occurrence_id: occ_id,
                    component_document,
                    path: OccurrencePath::new(parsed_segments)?,
                });
            }
            current_owner = self.resolve_child_assembly(current_owner, row)?;
        }
        Err(format!(
            "occurrence path {raw_path:?}: expected a resolvable leaf occurrence"
        ))
    }

    fn document_guid(&self, document: u64) -> Result<DocumentGuid, String> {
        self.workspace
            .identity(document)
            .map(|identity| identity.internal_name)
            .map_err(|cause| cause.to_string())
    }

    fn validated_assembly_occurrences(
        &self,
        owner: u64,
    ) -> Result<&[AssemblyOccurrenceRecipe], String> {
        let rows = self
            .workspace
            .session(owner)
            .map_err(|cause| cause.to_string())?
            .snapshot()
            .assembly
            .as_deref()
            .ok_or_else(|| format!("document {owner}: expected an assembly"))?;
        let mut seen = BTreeSet::new();
        for row in rows {
            if row.session_id == 0 || !seen.insert(row.session_id) {
                return Err(format!(
                    "assembly {owner} occurrence {:?} ID {}: expected unique positive occurrence IDs",
                    row.name, row.session_id
                ));
            }
        }
        Ok(rows)
    }

    fn resolve_child_assembly(
        &self,
        owner: u64,
        row: &AssemblyOccurrenceRecipe,
    ) -> Result<u64, String> {
        let name = row.component_reference().ok_or_else(|| {
            format!(
                "assembly {owner} occurrence {:?} (ID {}): expected a child assembly component",
                row.name, row.session_id
            )
        })?;
        let child = self.document_reference(owner, name).ok_or_else(|| {
            format!(
                "assembly {owner} occurrence {:?} reference {name:?}: expected an open child assembly document",
                row.name
            )
        })?;
        let is_assembly = self
            .workspace
            .session(child)
            .map_err(|cause| cause.to_string())?
            .snapshot()
            .assembly
            .is_some();
        if !is_assembly {
            return Err(format!(
                "assembly {owner} occurrence {:?} child {child}: expected a nested assembly document",
                row.name
            ));
        }
        Ok(child)
    }
}
