// SPDX-License-Identifier: GPL-2.0-only
//! Generation-checked edits to authored assembly occurrences.
use super::*;
use oblikovati_model::assembly::AssemblyOccurrenceRecipe;

impl<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles> FileHost<'_, O, W, F> {
    /// Set suppression on a top-level occurrence of the identified assembly.
    /// Example: `host.set_occurrence_suppressed(root, &path, true)?;`.
    pub fn set_occurrence_suppressed(
        &self,
        root: u64,
        path: &[(u64, u64, usize)],
        suppressed: bool,
    ) -> Result<(), Error> {
        let mut context = self
            .context
            .try_borrow_mut()
            .map_err(|_| busy("set_occurrence_suppressed"))?;
        set_occurrence_flag(
            context.files,
            root,
            path,
            suppression_label(suppressed),
            |row| {
                let changed = row.suppressed != suppressed;
                row.suppressed = suppressed;
                changed
            },
        )
    }

    /// Set display visibility on a top-level occurrence of the identified assembly.
    /// Example: `host.set_occurrence_visible(root, &path, false)?;`.
    pub fn set_occurrence_visible(
        &self,
        root: u64,
        path: &[(u64, u64, usize)],
        visible: bool,
    ) -> Result<(), Error> {
        let mut context = self
            .context
            .try_borrow_mut()
            .map_err(|_| busy("set_occurrence_visible"))?;
        let label = if visible {
            "Show Component"
        } else {
            "Hide Component"
        };
        set_occurrence_flag(context.files, root, path, label, |row| {
            let hidden = !visible;
            let changed = row.hidden != hidden;
            row.hidden = hidden;
            changed
        })
    }

    /// Set enabled state on a top-level occurrence of the identified assembly.
    /// Example: `host.set_occurrence_enabled(root, &path, false)?;`.
    pub fn set_occurrence_enabled(
        &self,
        root: u64,
        path: &[(u64, u64, usize)],
        enabled: bool,
    ) -> Result<(), Error> {
        let mut context = self
            .context
            .try_borrow_mut()
            .map_err(|_| busy("set_occurrence_enabled"))?;
        let label = if enabled {
            "Enable Component"
        } else {
            "Disable Component"
        };
        set_occurrence_flag(context.files, root, path, label, |row| {
            let disabled = !enabled;
            let changed = row.disabled != disabled;
            row.disabled = disabled;
            changed
        })
    }

    /// Set grounded state on a top-level occurrence of the identified assembly.
    /// Example: `host.set_occurrence_grounded(root, &path, true)?;`.
    pub fn set_occurrence_grounded(
        &self,
        root: u64,
        path: &[(u64, u64, usize)],
        grounded: bool,
    ) -> Result<(), Error> {
        let mut context = self
            .context
            .try_borrow_mut()
            .map_err(|_| busy("set_occurrence_grounded"))?;
        let label = if grounded {
            "Ground Component"
        } else {
            "Unground Component"
        };
        set_occurrence_flag(context.files, root, path, label, |row| {
            let changed = row.grounded != grounded;
            row.grounded = grounded;
            changed
        })
    }

    /// Attach a Flush relationship between the assembly and a top-level occurrence origin plane.
    /// Example: `host.add_occurrence_flush_relationship(root, &path, "XY Plane", 0.0)?;`.
    pub fn add_occurrence_flush_relationship(
        &self,
        root: u64,
        path: &[(u64, u64, usize)],
        plane: &str,
        offset: f64,
    ) -> Result<String, Error> {
        let mut context = self
            .context
            .try_borrow_mut()
            .map_err(|_| busy("add_occurrence_flush_relationship"))?;
        add_flush_relationship(context.files, root, path, plane, offset)
    }

    /// Attach a Rigid relationship between two top-level occurrences in the assembly.
    /// Example: `host.add_occurrence_rigid_relationship(root, &first_path, &second_path)?;`.
    pub fn add_occurrence_rigid_relationship(
        &self,
        root: u64,
        first_path: &[(u64, u64, usize)],
        second_path: &[(u64, u64, usize)],
    ) -> Result<String, Error> {
        let mut context = self
            .context
            .try_borrow_mut()
            .map_err(|_| busy("add_occurrence_rigid_relationship"))?;
        add_rigid_relationship(context.files, root, first_path, second_path)
    }
}

fn set_occurrence_flag<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
    files: &mut FileWorkspace<O, W, F>,
    root: u64,
    path: &[(u64, u64, usize)],
    label: &str,
    update: impl FnOnce(&mut AssemblyOccurrenceRecipe) -> bool,
) -> Result<(), Error> {
    let (owner, ordinal, row) = validate_occurrence_path(files, root, path)?;
    let mut candidate = row.clone();
    if !update(&mut candidate) {
        return Ok(());
    }
    commit_occurrence(files, owner, ordinal, candidate, label)
}

fn add_flush_relationship<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
    files: &mut FileWorkspace<O, W, F>,
    root: u64,
    path: &[(u64, u64, usize)],
    plane: &str,
    offset: f64,
) -> Result<String, Error> {
    let (owner, ordinal, row) = validate_occurrence_path(files, root, path)?;
    let existing_count = files
        .workspace()
        .session(owner)
        .map_err(|cause| Error(cause.to_string()))?
        .snapshot()
        .assembly
        .iter()
        .flatten()
        .flat_map(|item| item.relationships.iter())
        .filter(|rel| rel.kind == oblikovati_model::assembly::AssemblyRelationshipKind::Flush)
        .count();
    let name = format!("Flush:{}", existing_count + 1);
    let mut candidate = row.clone();
    candidate
        .relationships
        .push(oblikovati_model::assembly::AssemblyRelationshipRecipe {
            name: name.clone(),
            kind: oblikovati_model::assembly::AssemblyRelationshipKind::Flush,
            plane: plane.into(),
            offset,
            ..Default::default()
        });
    commit_occurrence(files, owner, ordinal, candidate, "Add Flush Constraint")?;
    Ok(name)
}

fn add_rigid_relationship<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
    files: &mut FileWorkspace<O, W, F>,
    root: u64,
    first_path: &[(u64, u64, usize)],
    second_path: &[(u64, u64, usize)],
) -> Result<String, Error> {
    let (owner, first_ord, first_row) = validate_occurrence_path(files, root, first_path)?;
    let (_, second_ord, second_row) = validate_occurrence_path(files, root, second_path)?;
    if first_ord == second_ord {
        return Err(Error(format!(
            "rigid joint occurrences {first_ord} and {second_ord}: expected two distinct occurrences"
        )));
    }
    let existing_names: std::collections::BTreeSet<&str> = files
        .workspace()
        .session(owner)
        .map_err(|cause| Error(cause.to_string()))?
        .snapshot()
        .assembly
        .iter()
        .flatten()
        .flat_map(|item| item.relationships.iter())
        .filter(|rel| rel.kind == oblikovati_model::assembly::AssemblyRelationshipKind::Rigid)
        .map(|rel| rel.name.as_str())
        .collect();
    let name = format!("Rigid:{}", existing_names.len() + 1);
    let recipe = oblikovati_model::assembly::AssemblyRelationshipRecipe {
        name: name.clone(),
        kind: oblikovati_model::assembly::AssemblyRelationshipKind::Rigid,
        plane: format!("{} <-> {}", first_row.name, second_row.name),
        offset: 0.0,
        ..Default::default()
    };
    let (first_id, second_id) = (first_row.session_id, second_row.session_id);
    files
        .commands(owner)
        .map_err(|cause| Error(cause.to_string()))?
        .run("Add Rigid Joint", |snapshot, _| {
            let rows = snapshot
                .assembly
                .as_mut()
                .ok_or_else(|| Error(format!("document {owner}: expected an assembly")))?;
            for (ordinal, expected_id) in [(first_ord, first_id), (second_ord, second_id)] {
                let row = rows
                    .get_mut(ordinal)
                    .filter(|row| row.session_id == expected_id)
                    .ok_or_else(|| {
                        Error(format!(
                            "assembly {owner} index {ordinal}: expected occurrence {expected_id}"
                        ))
                    })?;
                row.relationships.push(recipe.clone());
            }
            Ok::<(), Error>(())
        })
        .map_err(|cause| Error(cause.to_string()))?;
    Ok(name)
}

fn suppression_label(suppressed: bool) -> &'static str {
    if suppressed {
        "Suppress Component"
    } else {
        "Unsuppress Component"
    }
}

pub(super) fn suppress_wire<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
    files: &mut FileWorkspace<O, W, F>,
    args: SuppressOccurrenceArgs,
) -> Result<Vec<u8>, Error> {
    edit_wire(files, args.id, suppression_label(args.suppressed), |row| {
        row.suppressed = args.suppressed;
        Ok(())
    })
}

pub(super) fn ground_wire<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
    files: &mut FileWorkspace<O, W, F>,
    args: GroundOccurrenceArgs,
) -> Result<Vec<u8>, Error> {
    let label = if args.grounded {
        "Ground Component"
    } else {
        "Unground Component"
    };
    edit_wire(files, args.id, label, |row| {
        row.grounded = args.grounded;
        Ok(())
    })
}

pub(super) fn transform_wire<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
    files: &mut FileWorkspace<O, W, F>,
    args: TransformOccurrenceArgs,
) -> Result<Vec<u8>, Error> {
    oblikovati_martensite::validate_occurrence_placement(&args.transform).map_err(Error)?;
    edit_wire(files, args.id, "Transform Component", |row| {
        if row.placement().map_err(Error)? != args.transform {
            row.transform = args.transform.cells.to_vec();
        }
        Ok(())
    })
}

fn edit_wire<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
    files: &mut FileWorkspace<O, W, F>,
    id: u64,
    label: &str,
    update: impl FnOnce(&mut AssemblyOccurrenceRecipe) -> Result<(), Error>,
) -> Result<Vec<u8>, Error> {
    let (owner, ordinal, records) = locate_occurrence(files, id)?;
    let previous = &records[ordinal];
    let mut candidate = previous.clone();
    update(&mut candidate)?;
    let occurrence = crate::file_queries::assembly::occurrence(files, owner, &candidate, 0)?;
    let response = encode(&OccurrenceResult { occurrence })?;
    if candidate != *previous {
        commit_occurrence(files, owner, ordinal, candidate, label)?;
    }
    Ok(response)
}

impl<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles> FileContext<'_, O, W, F> {
    pub(super) fn remove_occurrence(
        &mut self,
        args: RemoveOccurrenceArgs,
    ) -> Result<Vec<u8>, Error> {
        let (owner, ordinal, records) = locate_occurrence(self.files, args.id)?;
        let reply =
            crate::file_queries::assembly::after_removal(self.files, owner, args.id, records)?;
        let encoded = encode(&reply)?;
        let before = self.source_bindings()?;
        remove_occurrence_recipe(self.files, owner, ordinal, args.id)?;
        self.finish_reference_edit(owner, &before, METHOD_ASSEMBLY_REMOVE, encoded)
    }

    pub(super) fn replace_occurrence(
        &mut self,
        args: ReplaceOccurrenceArgs,
    ) -> Result<Vec<u8>, Error> {
        let (owner, _, _) = locate_occurrence(self.files, args.id)?;
        let children = super::assembly_placement::component_children(self.files, args.document)?;
        let before = self.source_bindings()?;
        let encoded = self
            .files
            .replace_occurrence(owner, args.id, args.document, |row| {
                let occurrence = crate::file_queries::assembly::occurrence_info(row, children)
                    .map_err(|cause| cause.to_string())?;
                encode(&OccurrenceResult { occurrence }).map_err(|cause| cause.to_string())
            })
            .map_err(Error)?;
        self.finish_reference_edit(owner, &before, METHOD_ASSEMBLY_REPLACE, encoded)
    }

    fn finish_reference_edit(
        &mut self,
        owner: u64,
        before: &super::lifecycle::SourceBindings,
        method: &str,
        reply: Vec<u8>,
    ) -> Result<Vec<u8>, Error> {
        if !self
            .files
            .workspace()
            .session(owner)
            .map_err(|cause| Error(cause.to_string()))?
            .in_transaction()
        {
            self.files
                .reconcile_document_references(owner)
                .map_err(|cause| Error(cause.to_string()))?;
        }
        let refresh = self.refresh_after_native_file_change(before, method);
        super::lifecycle::combine_lifecycle_result(method, Ok(reply), refresh)
    }
}

fn remove_occurrence_recipe<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
    files: &mut FileWorkspace<O, W, F>,
    owner: u64,
    ordinal: usize,
    id: u64,
) -> Result<(), Error> {
    files
        .commands(owner)
        .map_err(|cause| Error(cause.to_string()))?
        .run("Delete Component", |snapshot, _| {
            let rows = snapshot
                .assembly
                .as_mut()
                .filter(|rows| rows.get(ordinal).is_some_and(|row| row.session_id == id))
                .ok_or_else(|| {
                    Error(format!(
                        "assembly {owner} index {ordinal}: expected occurrence {id}"
                    ))
                })?;
            rows.remove(ordinal);
            Ok::<(), Error>(())
        })
        .map_err(|cause| Error(cause.to_string()))
}

fn locate_occurrence<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
    files: &FileWorkspace<O, W, F>,
    id: u64,
) -> Result<(u64, usize, &[AssemblyOccurrenceRecipe]), Error> {
    let owner = files
        .workspace()
        .active_document()
        .ok_or_else(|| Error("assembly occurrence edit: expected an active assembly".into()))?;
    let session = files
        .workspace()
        .session(owner)
        .map_err(|cause| Error(cause.to_string()))?;
    let records = session
        .snapshot()
        .assembly
        .as_deref()
        .ok_or_else(|| Error(format!("document {owner}: expected an assembly")))?;
    crate::file_queries::assembly::validate_ids(owner, records)?;
    let ordinal = records
        .iter()
        .position(|row| row.session_id == id)
        .ok_or_else(|| {
            Error(format!(
                "assembly {owner} occurrence ID {id}: expected a current top-level occurrence"
            ))
        })?;
    Ok((owner, ordinal, records))
}

fn commit_occurrence<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
    files: &mut FileWorkspace<O, W, F>,
    owner: u64,
    ordinal: usize,
    candidate: AssemblyOccurrenceRecipe,
    label: &str,
) -> Result<(), Error> {
    files
        .commands(owner)
        .map_err(|cause| Error(cause.to_string()))?
        .run(label, |snapshot, _| {
            let row = snapshot
                .assembly
                .as_mut()
                .and_then(|rows| rows.get_mut(ordinal))
                .filter(|row| row.session_id == candidate.session_id)
                .ok_or_else(|| {
                    Error(format!(
                        "assembly {owner} index {ordinal}: expected occurrence {}",
                        candidate.session_id
                    ))
                })?;
            *row = candidate;
            Ok::<(), Error>(())
        })
        .map_err(|cause| Error(cause.to_string()))
}

fn validate_occurrence_path<'a, O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
    files: &'a FileWorkspace<O, W, F>,
    root: u64,
    path: &[(u64, u64, usize)],
) -> Result<(u64, usize, &'a AssemblyOccurrenceRecipe), Error> {
    let [(owner, generation, ordinal)] = path else {
        return Err(Error(format!(
            "occurrence path {path:?}: expected one top-level occurrence in document {root}; open a nested assembly to edit its components"
        )));
    };
    let (owner, generation, ordinal) = (*owner, *generation, *ordinal);
    if owner != root {
        return Err(Error(format!(
            "occurrence path {path:?}: expected the root document {root}"
        )));
    }
    let session = files
        .workspace()
        .session(owner)
        .map_err(|cause| Error(cause.to_string()))?;
    if session.generation() != generation {
        return Err(Error(format!(
            "occurrence path {path:?}: expected current generation {} for document {owner}",
            session.generation()
        )));
    }
    let row = session.snapshot().assembly.as_ref().and_then(|rows| rows.get(ordinal))
        .ok_or_else(|| Error(format!("occurrence path {path:?}: expected an occurrence at index {ordinal} in assembly {owner}")))?;
    Ok((owner, ordinal, row))
}
