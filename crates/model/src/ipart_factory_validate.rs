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
mod tests {
    use super::*;

    #[test]
    fn insert_row_copies_values_and_generates_sequential_names() {
        let mut factory = IpartFactory::new_for_document("Part9.opd");
        assert!(factory.add_parameter_column(3, "d0", "8 mm"));
        assert!(factory.add_suppression_column(2, "Fillet1", false));
        let second = factory.insert_row(Some(1));
        assert_eq!(second, 2);
        assert_eq!(factory.members.len(), 2);
        assert_eq!(factory.members[0].member_name, "Part9-01");
        assert_eq!(factory.members[1].member_name, "Part9-02");
        assert_eq!(
            factory.members[1].values.get("param:3").map(String::as_str),
            Some("8 mm")
        );
        assert_eq!(
            factory.members[1]
                .values
                .get("suppress:2")
                .map(String::as_str),
            Some("Compute")
        );
        factory.members[1]
            .values
            .insert("suppress:2".into(), IPART_SUPPRESS.into());
        assert!(!factory.suppressed(2, false));
        factory.activate(2).unwrap();
        assert!(factory.suppressed(2, false));
        factory.validate().unwrap();
    }

    #[test]
    fn rename_other_column_preserves_existing_row_values() {
        let mut factory = IpartFactory::new_for_document("Part9");
        factory.insert_row(Some(1));
        let col_id = factory.add_other_column();
        assert_eq!(factory.columns[0].header, "New Item0");
        assert_eq!(
            factory.members[0].values.get(&col_id).map(String::as_str),
            Some("New Item0")
        );
        assert!(factory.rename_other_column(&col_id, "CaptureCode"));
        assert_eq!(factory.columns[0].header, "CaptureCode");
        assert_eq!(
            factory.members[0].values.get(&col_id).map(String::as_str),
            Some("New Item0")
        );
        assert_eq!(
            factory.members[1].values.get(&col_id).map(String::as_str),
            Some("New Item0")
        );
    }

    #[test]
    fn edit_scope_defaults_to_factory_and_switches_cleanly() {
        let mut factory = IpartFactory::new_for_document("Part9");
        assert_eq!(factory.edit_scope, IpartEditScope::Factory);
        assert_eq!(factory.edit_scope.label(), "Edit Factory Scope");

        factory.set_edit_scope(IpartEditScope::Member);
        assert_eq!(factory.edit_scope, IpartEditScope::Member);
        assert_eq!(factory.edit_scope.label(), "Edit Member Scope");

        factory.set_edit_scope(IpartEditScope::Factory);
        assert_eq!(factory.edit_scope, IpartEditScope::Factory);
        assert_eq!(factory.edit_scope.label(), "Edit Factory Scope");
        factory.validate().unwrap();
    }
}
