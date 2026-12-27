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
        self.validate_columns()?;
        let seen_ids = self.validate_members()?;
        if !seen_ids.contains(&self.active_member) {
            return Err(format!(
                "active iPart member {}: expected an existing member id",
                self.active_member
            ));
        }
        Ok(())
    }

    fn validate_columns(&self) -> Result<(), String> {
        let mut seen = BTreeSet::new();
        for column in &self.columns {
            require_non_empty("iPart column id", &column.id, "non-empty id")?;
            require_non_empty("iPart column header", &column.header, "non-empty header")?;
            if !seen.insert(column.id.as_str()) {
                return Err(format!(
                    "duplicate iPart column id {:?}: expected unique columns",
                    column.id
                ));
            }
        }
        Ok(())
    }

    fn validate_members(&self) -> Result<BTreeSet<u64>, String> {
        let mut seen_ids = BTreeSet::new();
        let mut seen_names = BTreeSet::new();
        for member in &self.members {
            validate_member_identity(member, &mut seen_ids, &mut seen_names)?;
            self.validate_member_suppression_cells(member)?;
        }
        Ok(seen_ids)
    }

    fn validate_member_suppression_cells(&self, member: &IpartMember) -> Result<(), String> {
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
        Ok(())
    }
}

fn validate_member_identity<'a>(
    member: &'a IpartMember,
    seen_ids: &mut BTreeSet<u64>,
    seen_names: &mut BTreeSet<&'a str>,
) -> Result<(), String> {
    if member.id == 0 || !seen_ids.insert(member.id) {
        return Err(format!(
            "iPart member id {}: expected unique positive id",
            member.id
        ));
    }
    let name = &member.member_name;
    require_non_empty("iPart member name", name, "non-empty name without NUL")?;
    if !seen_names.insert(name.as_str()) {
        return Err(format!(
            "duplicate iPart member name {name:?}: expected unique member names"
        ));
    }
    Ok(())
}

fn require_non_empty(kind: &str, value: &str, expected: &str) -> Result<(), String> {
    if value.trim().is_empty() || value.contains('\0') {
        return Err(format!("{kind} {value:?}: expected {expected}"));
    }
    Ok(())
}

#[cfg(test)]
#[path = "ipart_factory_validate_tests.rs"]
mod tests;
