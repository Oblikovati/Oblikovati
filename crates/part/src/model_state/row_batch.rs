// SPDX-License-Identifier: GPL-2.0-only
//! Apply model-state row changes on a private candidate.
use super::{ModelStateMember, ModelStateMembers};
use std::collections::BTreeSet;

/// One resolved row edit, with an optional source for a newly reserved identity.
/// Example: `ModelStateRowEdit { id: 1, name: "Primary".into(), source: None }`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ModelStateRowEdit {
    pub id: u64,
    pub name: String,
    pub source: Option<u64>,
}
impl ModelStateMembers {
    /// Replace rows atomically after the caller reserves every new identity.
    /// Example: `members.replace_rows(&rows)?` keeps existing IDs through a rename.
    pub fn replace_rows(&mut self, rows: &[ModelStateRowEdit]) -> Result<(), String> {
        self.validate_row_edits(rows)?;
        let mut candidate = self.clone();
        for row in rows {
            if let Some(source) = row.source {
                candidate.copy_row_data(source, row);
            }
        }
        candidate.retain_rows(rows);
        candidate.validate()?;
        *self = candidate;
        Ok(())
    }
    fn validate_row_edits(&self, rows: &[ModelStateRowEdit]) -> Result<(), String> {
        if !rows
            .first()
            .is_some_and(|r| r.id == 1 && r.name == "Primary" && r.source.is_none())
        {
            return Err(format!(
                "model-state rows {rows:?}: expected Primary unchanged and first"
            ));
        }
        let mut ids = BTreeSet::new();
        let mut names = BTreeSet::new();
        for row in rows {
            validate_row_identity(row, &mut ids, &mut names)?;
            self.validate_row_source(row, &ids)?;
        }
        Ok(())
    }

    fn validate_row_source(
        &self,
        row: &ModelStateRowEdit,
        ids: &BTreeSet<u64>,
    ) -> Result<(), String> {
        let existing = self.members.iter().any(|member| member.id == row.id);
        let bad_source = row.source.is_some_and(|source| {
            source == row.id
                || (!self.members.iter().any(|m| m.id == source) && !ids.contains(&source))
        });
        if existing != row.source.is_none() || bad_source {
            return Err(format!(
                "model-state row {row:?}: expected an existing member or a new ID with an earlier source"
            ));
        }
        Ok(())
    }
    fn copy_row_data(&mut self, source: u64, row: &ModelStateRowEdit) {
        if let Some(overrides) = self.suppression.get(&source).cloned() {
            self.suppression.insert(row.id, overrides);
        }
        self.property_table.clone_member(source, row.id);
        self.parameter_table.clone_member(source, row.id);
        self.members.push(ModelStateMember {
            id: row.id,
            name: row.name.clone(),
        });
    }
    fn retain_rows(&mut self, rows: &[ModelStateRowEdit]) {
        let ids: BTreeSet<_> = rows.iter().map(|row| row.id).collect();
        self.suppression.retain(|id, _| ids.contains(id));
        self.forget_removed_members(&ids);
        self.members = rows
            .iter()
            .map(|row| ModelStateMember {
                id: row.id,
                name: row.name.clone(),
            })
            .collect();
        if !ids.contains(&self.active) {
            self.active = 1;
        }
    }

    fn forget_removed_members(&mut self, kept: &BTreeSet<u64>) {
        let removed: Vec<_> = self
            .members
            .iter()
            .map(|member| member.id)
            .filter(|id| !kept.contains(id))
            .collect();
        for id in removed {
            self.property_table.forget_member(id);
            self.parameter_table.forget_member(id);
        }
    }
}

fn validate_row_identity<'a>(
    row: &'a ModelStateRowEdit,
    ids: &mut BTreeSet<u64>,
    names: &mut BTreeSet<&'a str>,
) -> Result<(), String> {
    let invalid = row.id == 0
        || row.name.trim().is_empty()
        || row.name.contains('\0')
        || !ids.insert(row.id)
        || !names.insert(row.name.as_str());
    if invalid {
        return Err(format!(
            "model-state row {row:?}: expected a unique nonzero ID and unique nonempty name without NUL"
        ));
    }
    Ok(())
}
