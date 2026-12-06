// SPDX-License-Identifier: GPL-2.0-only
//! Validation invariants and unit tests for document-owned iPart factories.
use super::*;
use std::collections::BTreeSet;

impl IpartFactory {
    /// Validate invariants before adopting or persisting the factory.
    /// Example: `factory.validate()?`.
    pub fn validate(&self) -> Result<(), String> {
        self.naming.validate()?;
        if self.members.is_empty() {
            return Err("iPart members []: expected at least one member".into());
        }
        let mut seen_columns = BTreeSet::new();
        for column in &self.columns {
            if column.id.trim().is_empty() || column.id.contains('\0') {
                return Err(format!(
                    "iPart column id {:?}: expected non-empty id",
                    column.id
                ));
            }
            if column.header.trim().is_empty() || column.header.contains('\0') {
                return Err(format!(
                    "iPart column header {:?}: expected non-empty header",
                    column.header
                ));
            }
            if !seen_columns.insert(column.id.as_str()) {
                return Err(format!(
                    "duplicate iPart column id {:?}: expected unique columns",
                    column.id
                ));
            }
        }
        let mut seen_ids = BTreeSet::new();
        let mut seen_names = BTreeSet::new();
        for member in &self.members {
            if member.id == 0 || !seen_ids.insert(member.id) {
                return Err(format!(
                    "iPart member id {}: expected unique positive id",
                    member.id
                ));
            }
            if member.member_name.trim().is_empty() || member.member_name.contains('\0') {
                return Err(format!(
                    "iPart member name {:?}: expected non-empty name without NUL",
                    member.member_name
                ));
            }
            if !seen_names.insert(member.member_name.as_str()) {
                return Err(format!(
                    "duplicate iPart member name {:?}: expected unique member names",
                    member.member_name
                ));
            }
            for column in &self.columns {
                if matches!(column.kind, IpartColumnKind::Suppression { .. })
                    && let Some(value) = member.values.get(&column.id)
                    && value != IPART_COMPUTE
                    && value != IPART_SUPPRESS
                {
                    return Err(format!(
                        "iPart suppression cell {:?}: expected Compute or Suppress",
                        value
                    ));
                }
            }
        }
        if !seen_ids.contains(&self.active_member) {
            return Err(format!(
                "active iPart member {}: expected an existing member id",
                self.active_member
            ));
        }
        Ok(())
    }
}

#[cfg(test)]
#[path = "ipart_factory_validate_tests.rs"]
mod tests;
