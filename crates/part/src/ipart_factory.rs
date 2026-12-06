// SPDX-License-Identifier: GPL-2.0-only
//! Document-owned iPart factory table: columns, member rows, naming options, and activation.
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[path = "ipart_factory_validate.rs"]
mod validate;

/// Canonical suppression cell states in an iPart table.
pub const IPART_COMPUTE: &str = "Compute";
pub const IPART_SUPPRESS: &str = "Suppress";

/// Member edit scope for an iPart factory.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum IpartEditScope {
    #[default]
    Factory,
    Member,
}

impl IpartEditScope {
    /// Canonical ribbon and menu label for this edit scope.
    /// Example: `IpartEditScope::Factory.label()` -> `"Edit Factory Scope"`.
    pub fn label(self) -> &'static str {
        match self {
            Self::Factory => "Edit Factory Scope",
            Self::Member => "Edit Member Scope",
        }
    }
}

/// Controls used to generate part numbers and member names for new iPart rows.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct IpartNamingOptions {
    pub part_number_prefix: String,
    pub part_number_separator: String,
    pub part_number_start: u32,
    pub part_number_increment: u32,
    pub part_number_digits: u8,
    pub member_name_prefix: String,
    pub member_name_separator: String,
    pub member_name_start: u32,
    pub member_name_increment: u32,
    pub member_name_digits: u8,
}

impl IpartNamingOptions {
    /// Build default naming options derived from the document stem.
    /// Example: `IpartNamingOptions::for_document("Part9")`.
    pub fn for_document(base_name: &str) -> Self {
        let stem = sanitize_stem(base_name);
        Self {
            part_number_prefix: stem.clone(),
            part_number_separator: "-".into(),
            part_number_start: 1,
            part_number_increment: 1,
            part_number_digits: 2,
            member_name_prefix: stem,
            member_name_separator: "-".into(),
            member_name_start: 1,
            member_name_increment: 1,
            member_name_digits: 2,
        }
    }

    /// Format the part number for zero-based `row_index`.
    /// Example: `options.format_part_number(0)` -> `"Part9-01"`.
    pub fn format_part_number(&self, row_index: usize) -> String {
        format_generated_name(
            &self.part_number_prefix,
            &self.part_number_separator,
            self.part_number_start,
            self.part_number_increment,
            self.part_number_digits,
            row_index,
        )
    }

    /// Format the member name for zero-based `row_index`.
    /// Example: `options.format_member_name(1)` -> `"Part9-02"`.
    pub fn format_member_name(&self, row_index: usize) -> String {
        format_generated_name(
            &self.member_name_prefix,
            &self.member_name_separator,
            self.member_name_start,
            self.member_name_increment,
            self.member_name_digits,
            row_index,
        )
    }

    /// Validate naming configuration before persisting or committing.
    /// Example: `options.validate()?`.
    pub fn validate(&self) -> Result<(), String> {
        if self.part_number_increment == 0 {
            return Err("part_number_increment 0: expected positive increment".into());
        }
        if self.member_name_increment == 0 {
            return Err("member_name_increment 0: expected positive increment".into());
        }
        if self.part_number_digits == 0 || self.part_number_digits > 8 {
            return Err(format!(
                "part_number_digits {}: expected 1..=8",
                self.part_number_digits
            ));
        }
        if self.member_name_digits == 0 || self.member_name_digits > 8 {
            return Err(format!(
                "member_name_digits {}: expected 1..=8",
                self.member_name_digits
            ));
        }
        Ok(())
    }
}

impl Default for IpartNamingOptions {
    fn default() -> Self {
        Self::for_document("Part")
    }
}

/// Semantic source backing one iPart table column.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum IpartColumnKind {
    Parameter { parameter_id: u64 },
    Suppression { feature_id: u64 },
    Property { set: String, name: String },
    Other { default_value: String },
}

/// One authored column in the iPart member table.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct IpartColumn {
    pub id: String,
    pub header: String,
    pub kind: IpartColumnKind,
}

/// One member row in an iPart factory table.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct IpartMember {
    pub id: u64,
    pub member_name: String,
    pub part_number: String,
    #[serde(default)]
    pub values: BTreeMap<String, String>,
}

/// Document-owned iPart factory table persisted alongside part geometry.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct IpartFactory {
    #[serde(default)]
    pub columns: Vec<IpartColumn>,
    pub members: Vec<IpartMember>,
    pub active_member: u64,
    pub next_member_id: u64,
    #[serde(default)]
    pub next_other_index: u32,
    #[serde(default)]
    pub naming: IpartNamingOptions,
    #[serde(default)]
    pub edit_scope: IpartEditScope,
}

impl IpartFactory {
    /// Initialize a single-member iPart factory using the document's base name.
    /// Example: `IpartFactory::new_for_document("extrusion-d0")`.
    pub fn new_for_document(base_name: &str) -> Self {
        let naming = IpartNamingOptions::for_document(base_name);
        let first = IpartMember {
            id: 1,
            member_name: naming.format_member_name(0),
            part_number: naming.format_part_number(0),
            values: BTreeMap::new(),
        };
        Self {
            columns: Vec::new(),
            members: vec![first],
            active_member: 1,
            next_member_id: 2,
            next_other_index: 0,
            naming,
            edit_scope: IpartEditScope::Factory,
        }
    }

    /// Update the factory's member edit scope.
    /// Example: `factory.set_edit_scope(IpartEditScope::Member)`.
    pub fn set_edit_scope(&mut self, scope: IpartEditScope) {
        self.edit_scope = scope;
    }

    /// Return the currently active member row, if present.
    /// Example: `factory.active()`.
    pub fn active(&self) -> Option<&IpartMember> {
        self.members
            .iter()
            .find(|member| member.id == self.active_member)
    }

    /// Switch the active member to `member_id`.
    /// Example: `factory.activate(2)?`.
    pub fn activate(&mut self, member_id: u64) -> Result<(), String> {
        if !self.members.iter().any(|member| member.id == member_id) {
            return Err(format!(
                "iPart member id {member_id}: expected an existing member"
            ));
        }
        self.active_member = member_id;
        Ok(())
    }

    /// Add a parameter column if not already present and seed every row with `initial_value`.
    /// Example: `factory.add_parameter_column(3, "d0", "8 mm")`.
    pub fn add_parameter_column(
        &mut self,
        parameter_id: u64,
        name: &str,
        initial_value: &str,
    ) -> bool {
        let col_id = format!("param:{parameter_id}");
        if self.columns.iter().any(|col| col.id == col_id) {
            return false;
        }
        self.columns.push(IpartColumn {
            id: col_id.clone(),
            header: name.to_owned(),
            kind: IpartColumnKind::Parameter { parameter_id },
        });
        for member in &mut self.members {
            member
                .values
                .insert(col_id.clone(), initial_value.to_owned());
        }
        true
    }

    /// Add a feature suppression column if not already present.
    /// Example: `factory.add_suppression_column(2, "Fillet1", false)`.
    pub fn add_suppression_column(
        &mut self,
        feature_id: u64,
        name: &str,
        initially_suppressed: bool,
    ) -> bool {
        let col_id = format!("suppress:{feature_id}");
        if self.columns.iter().any(|col| col.id == col_id) {
            return false;
        }
        let state = if initially_suppressed {
            IPART_SUPPRESS
        } else {
            IPART_COMPUTE
        };
        self.columns.push(IpartColumn {
            id: col_id.clone(),
            header: name.to_owned(),
            kind: IpartColumnKind::Suppression { feature_id },
        });
        for member in &mut self.members {
            member.values.insert(col_id.clone(), state.to_owned());
        }
        true
    }

    /// Add a document property column if not already present.
    /// Example: `factory.add_property_column("Summary Information", "Category", "")`.
    pub fn add_property_column(&mut self, set: &str, name: &str, initial_value: &str) -> bool {
        let col_id = format!("prop:{set}:{name}");
        if self.columns.iter().any(|col| col.id == col_id) {
            return false;
        }
        self.columns.push(IpartColumn {
            id: col_id.clone(),
            header: name.to_owned(),
            kind: IpartColumnKind::Property {
                set: set.to_owned(),
                name: name.to_owned(),
            },
        });
        for member in &mut self.members {
            member
                .values
                .insert(col_id.clone(), initial_value.to_owned());
        }
        true
    }

    /// Add a new custom "Other" column (`New Item0`, `New Item1`, ...) and populate rows with its default value.
    /// Example: `let col_id = factory.add_other_column();`.
    pub fn add_other_column(&mut self) -> String {
        let idx = self.next_other_index;
        self.next_other_index = self.next_other_index.saturating_add(1);
        let default_name = format!("New Item{idx}");
        let col_id = format!("other:{idx}");
        self.columns.push(IpartColumn {
            id: col_id.clone(),
            header: default_name.clone(),
            kind: IpartColumnKind::Other {
                default_value: default_name.clone(),
            },
        });
        for member in &mut self.members {
            member.values.insert(col_id.clone(), default_name.clone());
        }
        col_id
    }

    /// Rename an `Other` column header while preserving existing member cell values.
    /// Example: `factory.rename_other_column("other:0", "CaptureCode")`.
    pub fn rename_other_column(&mut self, col_id: &str, new_header: &str) -> bool {
        let trimmed = new_header.trim();
        if trimmed.is_empty() || trimmed.contains('\0') {
            return false;
        }
        let Some(column) = self.columns.iter_mut().find(|col| col.id == col_id) else {
            return false;
        };
        if !matches!(column.kind, IpartColumnKind::Other { .. }) {
            return false;
        }
        column.header = trimmed.to_owned();
        true
    }

    /// Remove a column by its stable id and strip its cell values from every row.
    /// Example: `factory.remove_column("param:3")`.
    pub fn remove_column(&mut self, col_id: &str) -> bool {
        let before = self.columns.len();
        self.columns.retain(|col| col.id != col_id);
        if self.columns.len() == before {
            return false;
        }
        for member in &mut self.members {
            member.values.remove(col_id);
        }
        true
    }

    /// Insert a new member row copying cell values from `source_member_id` (or the last member).
    /// Example: `let id = factory.insert_row(Some(1));`.
    pub fn insert_row(&mut self, source_member_id: Option<u64>) -> u64 {
        let copied_values = source_member_id
            .and_then(|id| self.members.iter().find(|member| member.id == id))
            .or_else(|| self.members.last())
            .map(|member| member.values.clone())
            .unwrap_or_default();
        let row_index = self.members.len();
        let id = self.next_member_id.max(1);
        self.next_member_id = id.saturating_add(1);
        let mut member_name = self.naming.format_member_name(row_index);
        let mut suffix = row_index;
        while self
            .members
            .iter()
            .any(|row| row.member_name == member_name)
        {
            suffix += 1;
            member_name = self.naming.format_member_name(suffix);
        }
        let part_number = self.naming.format_part_number(suffix);
        self.members.push(IpartMember {
            id,
            member_name,
            part_number,
            values: copied_values,
        });
        id
    }

    /// Delete a member row when more than one member exists.
    /// Example: `factory.delete_row(2)`.
    pub fn delete_row(&mut self, member_id: u64) -> bool {
        if self.members.len() <= 1 {
            return false;
        }
        let before = self.members.len();
        self.members.retain(|member| member.id != member_id);
        if self.members.len() == before {
            return false;
        }
        if self.active_member == member_id
            && let Some(first) = self.members.first()
        {
            self.active_member = first.id;
        }
        true
    }

    /// Resolve effective suppression for `feature_id` under the active member.
    /// Example: `factory.suppressed(2, false)`.
    pub fn suppressed(&self, feature_id: u64, authored: bool) -> bool {
        let Some(column) = self.columns.iter().find(|col| {
            matches!(
                col.kind,
                IpartColumnKind::Suppression { feature_id: id } if id == feature_id
            )
        }) else {
            return authored;
        };
        let Some(active) = self.active() else {
            return authored;
        };
        match active.values.get(&column.id).map(String::as_str) {
            Some(IPART_SUPPRESS) => true,
            Some(IPART_COMPUTE) => false,
            _ => authored,
        }
    }
}

fn sanitize_stem(base_name: &str) -> String {
    let trimmed = base_name.trim();
    let stem = trimmed
        .strip_suffix(".opd")
        .or_else(|| trimmed.strip_suffix(".OPD"))
        .unwrap_or(trimmed);
    if stem.is_empty() {
        "Part".into()
    } else {
        stem.to_owned()
    }
}

fn format_generated_name(
    prefix: &str,
    separator: &str,
    start: u32,
    increment: u32,
    digits: u8,
    row_index: usize,
) -> String {
    let number = start.saturating_add((row_index as u32).saturating_mul(increment.max(1)));
    let width = usize::from(digits.clamp(1, 8));
    if prefix.is_empty() {
        format!("{number:0width$}")
    } else {
        format!("{prefix}{separator}{number:0width$}")
    }
}
