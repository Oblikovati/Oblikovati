// SPDX-License-Identifier: GPL-2.0-only
//! Coordinate-system Constraint Set commit and preview solving on `DesktopOwner`.
use super::super::*;
use super::target_occurrences_for_recipe;
use oblikovati_model::assembly_constraint::{
    AssemblyConstraintRef, AssemblyConstraintTab, constraint_set,
};

impl<
    O: TransactionObserver,
    W: WorkspaceObserver,
    F: DocumentFiles,
    G: GuidSource,
    R: DocumentObserverFactory<Observer = O> + HeadInvalidation,
    S: DispatchWakeup,
> DesktopOwner<O, W, F, G, R, S>
{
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
        if close_on_success {
            self.create_features.assembly_constraint.dialog = None;
            self.command_notice = Some(DesktopCommandNotice::Ready);
        } else if let Some(d) = self.create_features.assembly_constraint.dialog.as_mut() {
            d.first_ref = None;
            d.second_refs.clear();
            d.third_ref = None;
            d.active_selector = 0;
            d.name_text.clear();
        }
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

    #[cfg(all(test, target_os = "linux"))]
    pub(crate) fn assembly_occurrence_transform(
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
}
