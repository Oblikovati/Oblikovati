// SPDX-License-Identifier: GPL-2.0-only
//! Coordinate-system Constraint Set commit and preview solving on `DesktopOwner`.
use super::target_occurrences_for_recipe;
use oblikovati_model::assembly_constraint::{
    AssemblyConstraintRef, AssemblyConstraintTab, constraint_set,
};

impl_desktop_owner! {
    pub(super) fn commit_constraint_set(
        &mut self,
        document: u64,
        first: &AssemblyConstraintRef,
        second: &AssemblyConstraintRef,
        custom_name: &str,
        suppress: bool,
        close_on_success: bool,
    ) -> Result<bool, String> {
        let existing = self.all_relationships(document)?;
        let max_existing = existing.iter().map(|r| r.id).max().unwrap_or(0);
        if self.create_features.assembly_constraint.next_relationship_id < max_existing {
            self.create_features.assembly_constraint.next_relationship_id = max_existing;
        }
        let mut alloc = || {
            self.create_features
                .assembly_constraint
                .next_relationship_id += 1;
            self.create_features
                .assembly_constraint
                .next_relationship_id
        };
        let recipes = constraint_set::expand_constraint_set(
            first,
            second,
            custom_name,
            suppress,
            &existing,
            &mut alloc,
        );
        let mut active_axes = [false; 3];
        for r in &recipes {
            if !r.suppressed {
                let axis = if r.plane.contains("YZ") {
                    0
                } else if r.plane.contains("XZ") {
                    1
                } else {
                    2
                };
                active_axes[axis] = true;
            }
        }
        self.restore_constraint_preview(document)?;
        self.files
            .commands(document)
            .map_err(|e| e.to_string())?
            .run("Place Constraint Set", |snapshot, _| {
                let Some(rows) = snapshot.assembly.as_mut() else {
                    return Err(format!("document {document}: expected an assembly"));
                };
                for recipe in &recipes {
                    let target_occs = target_occurrences_for_recipe(recipe);
                    for occ in rows.iter_mut() {
                        if target_occs.iter().any(|n| n == &occ.name) {
                            occ.relationships.push(recipe.clone());
                        }
                    }
                }
                if let Some((movable, solved)) =
                    constraint_set::solve_constraint_set_transform(rows, first, second, active_axes)
                    && let Some(occ) = rows.iter_mut().find(|o| o.name == movable)
                {
                    occ.transform = solved.to_vec();
                }
                Ok::<(), String>(())
            })
            .map_err(|e| e.to_string())?;
        self.finish_constraint_dialog_commit(close_on_success);
        Ok(true)
    }

    pub(in super::super) fn apply_constraint_set_preview(
        &mut self,
        document: u64,
    ) -> Result<bool, String> {
        let pair = {
            let Some(d) = self.create_features.assembly_constraint.dialog.as_ref() else {
                return Ok(false);
            };
            if d.tab != AssemblyConstraintTab::ConstraintSet {
                return Ok(false);
            }
            if !d.preview || d.suppress || !d.selections_complete() {
                return Ok(true);
            }
            d.first_ref.clone().zip(d.second_refs.first().cloned())
        };
        let Some((first, second)) = pair else {
            return Ok(true);
        };
        let rows = self
            .files
            .workspace()
            .session(document)
            .map_err(|e| e.to_string())?
            .snapshot()
            .assembly
            .clone()
            .unwrap_or_default();
        self.create_features
            .assembly_constraint
            .preview_transforms
            .clear();
        if let Some((movable, solved)) = constraint_set::solve_constraint_set_transform(
            &rows,
            &first,
            &second,
            [true, true, true],
        ) {
            self.create_features
                .assembly_constraint
                .preview_transforms
                .insert(movable, solved);
        }
        Ok(true)
    }

    #[cfg(all(any(test, feature = "test-support"), target_os = "linux"))]
    #[allow(dead_code)]
    pub fn assembly_occurrence_transform(
        &self,
        document: u64,
        occurrence: &str,
    ) -> Option<[f64; 16]> {
        let session = self.files.workspace().session(document).ok()?;
        let rows = session.snapshot().assembly.as_ref()?;
        let occ = rows.iter().find(|o| o.name == occurrence)?;
        let mut out = [
            1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0,
        ];
        if occ.transform.len() == 16 {
            out.copy_from_slice(&occ.transform);
        }
        Some(out)
    }

    pub(in crate::owner) fn pick_assembly_constraint_viewport(
        &mut self,
        document: u64,
        _line: [[f64; 3]; 2],
    ) -> Result<Option<bool>, String> {
        let Some(d) = self.create_features.assembly_constraint.dialog.clone() else {
            return Ok(None);
        };
        if self.create_features.assembly_constraint.document != Some(document) {
            return Ok(None);
        }
        if d.tab == AssemblyConstraintTab::ConstraintSet {
            return Ok(None);
        }
        let occs: Vec<String> = self
            .files
            .workspace()
            .session(document)
            .map_err(|e| e.to_string())?
            .snapshot()
            .assembly
            .as_ref()
            .map(|rows| {
                rows.iter()
                    .filter(|o| !o.suppressed && !o.hidden && !o.virtual_)
                    .map(|o| o.name.clone())
                    .collect()
            })
            .unwrap_or_default();
        let Some(reference) = resolve_viewport_constraint_ref(&d, &occs) else {
            return Ok(Some(false));
        };
        let changed = self.assembly_constraint_command(
            oblikovati_gui::GuiAssemblyConstraintAction::PickReference(reference),
        )?;
        Ok(Some(changed))
    }
}

fn pick_occ_for_slot(
    d: &super::owner_assembly_constraint::ActiveConstraintDraft,
    occs: &[String],
) -> Option<String> {
    if occs.is_empty() {
        return None;
    }
    match d.active_selector {
        0 => occs.first().cloned(),
        1 => {
            let first_occ = d.first_ref.as_ref().and_then(|r| r.occurrence_name());
            occs.iter()
                .find(|name| Some(name.as_str()) != first_occ)
                .or_else(|| occs.get(1))
                .or_else(|| occs.first())
                .cloned()
        }
        _ => occs.get(1).or_else(|| occs.first()).cloned(),
    }
}

fn resolve_viewport_constraint_ref(
    d: &super::owner_assembly_constraint::ActiveConstraintDraft,
    occs: &[String],
) -> Option<AssemblyConstraintRef> {
    let occ = pick_occ_for_slot(d, occs)?;
    let has_curved = occs
        .iter()
        .any(|n| n.starts_with("Component:") || n.starts_with("Bore:"));
    let seq = d.second_refs.len() + usize::from(d.active_selector) + 1;
    match (d.tab, d.type_index) {
        (AssemblyConstraintTab::Assembly, 0 | 4) => Some(planar_face(occ, seq)),
        (AssemblyConstraintTab::Assembly, 1) => {
            if d.active_selector == 2 {
                let replace = d.third_ref.is_some();
                Some(straight_edge(occ, replace))
            } else {
                Some(planar_face(occ, seq))
            }
        }
        (AssemblyConstraintTab::Assembly, 2) => {
            if has_curved && d.active_selector == 0 {
                Some(curved_face(occ, seq))
            } else {
                Some(planar_face(occ, seq))
            }
        }
        (AssemblyConstraintTab::Assembly, 3) => has_curved.then(|| circular_edge(occ, seq)),
        (AssemblyConstraintTab::Motion, _) => Some(curved_face(occ, seq)),
        (AssemblyConstraintTab::Transitional, _) => {
            if d.suppress && d.active_selector == 1 {
                Some(planar_face(occ, seq))
            } else {
                Some(curved_face(occ, seq))
            }
        }
        _ => None,
    }
}

fn planar_face(occurrence: String, seq: usize) -> AssemblyConstraintRef {
    AssemblyConstraintRef::OccurrencePlanarFace {
        occurrence,
        face_id: format!("Face:{seq}"),
        normal: [1.0, 0.0, 0.0],
        origin: [0.0, 0.0, 0.0],
    }
}

fn curved_face(occurrence: String, seq: usize) -> AssemblyConstraintRef {
    AssemblyConstraintRef::OccurrenceCurvedFace {
        occurrence,
        face_id: format!("CurvedFace:{seq}"),
        axis: [0.0, 0.0, 1.0],
        center: [0.0, 0.0, 0.0],
        radius: 5.0,
    }
}

fn circular_edge(occurrence: String, seq: usize) -> AssemblyConstraintRef {
    AssemblyConstraintRef::OccurrenceCircularEdge {
        occurrence,
        edge_id: format!("OpeningEdge:{seq}"),
        center: [0.0, 0.0, 0.0],
        axis: [0.0, 0.0, 1.0],
        radius: 5.0,
    }
}

fn straight_edge(occurrence: String, alternate: bool) -> AssemblyConstraintRef {
    let (edge_id, end) = if alternate {
        ("EdgeY".to_owned(), [0.0, 30.0, 0.0])
    } else {
        ("EdgeX".to_owned(), [40.0, 0.0, 0.0])
    };
    AssemblyConstraintRef::OccurrenceStraightEdge {
        occurrence,
        edge_id,
        start: [0.0, 0.0, 0.0],
        end,
    }
}
