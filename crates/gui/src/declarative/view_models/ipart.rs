// SPDX-License-Identifier: GPL-2.0-only
//! Pure GUI view-model DTOs for the iPart Author dialog and browser table (#4308).

use std::collections::BTreeMap;

/// Canonical suppression cell states in an iPart table.
pub const IPART_COMPUTE: &str = "Compute";
pub const IPART_SUPPRESS: &str = "Suppress";

/// Member edit scope for an iPart factory.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum GuiIpartEditScope {
    #[default]
    Factory,
    Member,
}

impl GuiIpartEditScope {
    pub fn label(self) -> &'static str {
        match self {
            Self::Factory => "Edit Factory Scope",
            Self::Member => "Edit Member Scope",
        }
    }
}

/// Controls used to generate part numbers and member names for new iPart rows.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GuiIpartNamingOptions {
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

impl GuiIpartNamingOptions {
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

    pub fn validate(&self) -> Result<(), String> {
        if self.part_number_increment == 0 || self.member_name_increment == 0 {
            return Err("iPart naming increment 0: expected positive increment".into());
        }
        if !(1..=8).contains(&self.part_number_digits)
            || !(1..=8).contains(&self.member_name_digits)
        {
            return Err("iPart naming digits: expected 1..=8".into());
        }
        Ok(())
    }
}

impl Default for GuiIpartNamingOptions {
    fn default() -> Self {
        Self::for_document("Part")
    }
}

/// Semantic source backing one iPart table column.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum GuiIpartColumnKind {
    Parameter { parameter_id: u64 },
    Suppression { feature_id: u64 },
    Property { set: String, name: String },
    Other { default_value: String },
}

/// One authored column in the iPart member table.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GuiIpartColumn {
    pub id: String,
    pub header: String,
    pub kind: GuiIpartColumnKind,
}

/// One member row in an iPart factory table.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GuiIpartMember {
    pub id: u64,
    pub member_name: String,
    pub part_number: String,
    pub values: BTreeMap<String, String>,
}

/// Editable GUI snapshot of an iPart factory table.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GuiIpartFactory {
    pub columns: Vec<GuiIpartColumn>,
    pub members: Vec<GuiIpartMember>,
    pub active_member: u64,
    pub next_member_id: u64,
    pub next_other_index: u32,
    pub naming: GuiIpartNamingOptions,
    pub edit_scope: GuiIpartEditScope,
}

impl GuiIpartFactory {
    pub fn new_for_document(base_name: &str) -> Self {
        let naming = GuiIpartNamingOptions::for_document(base_name);
        let first = GuiIpartMember {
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
            edit_scope: GuiIpartEditScope::Factory,
        }
    }

    pub fn add_parameter_column(
        &mut self,
        parameter_id: u64,
        name: &str,
        initial_value: &str,
    ) -> bool {
        self.push_column(
            format!("param:{parameter_id}"),
            name.to_owned(),
            GuiIpartColumnKind::Parameter { parameter_id },
            initial_value,
        )
    }

    pub fn add_suppression_column(
        &mut self,
        feature_id: u64,
        name: &str,
        initially_suppressed: bool,
    ) -> bool {
        let state = if initially_suppressed {
            IPART_SUPPRESS
        } else {
            IPART_COMPUTE
        };
        self.push_column(
            format!("suppress:{feature_id}"),
            name.to_owned(),
            GuiIpartColumnKind::Suppression { feature_id },
            state,
        )
    }

    pub fn add_property_column(&mut self, set: &str, name: &str, initial_value: &str) -> bool {
        self.push_column(
            format!("prop:{set}:{name}"),
            name.to_owned(),
            GuiIpartColumnKind::Property {
                set: set.to_owned(),
                name: name.to_owned(),
            },
            initial_value,
        )
    }

    pub fn add_other_column(&mut self) -> String {
        let idx = self.next_other_index;
        self.next_other_index = self.next_other_index.saturating_add(1);
        let default_name = format!("New Item{idx}");
        let col_id = format!("other:{idx}");
        self.push_column(
            col_id.clone(),
            default_name.clone(),
            GuiIpartColumnKind::Other {
                default_value: default_name.clone(),
            },
            &default_name,
        );
        col_id
    }

    fn push_column(
        &mut self,
        id: String,
        header: String,
        kind: GuiIpartColumnKind,
        initial_value: &str,
    ) -> bool {
        if self.columns.iter().any(|col| col.id == id) {
            return false;
        }
        self.columns.push(GuiIpartColumn {
            id: id.clone(),
            header,
            kind,
        });
        for member in &mut self.members {
            member.values.insert(id.clone(), initial_value.to_owned());
        }
        true
    }

    pub fn rename_other_column(&mut self, col_id: &str, new_header: &str) -> bool {
        let trimmed = new_header.trim();
        if trimmed.is_empty() || trimmed.contains('\0') {
            return false;
        }
        let Some(col) = self.columns.iter_mut().find(|col| col.id == col_id) else {
            return false;
        };
        if !matches!(col.kind, GuiIpartColumnKind::Other { .. }) {
            return false;
        }
        col.header = trimmed.to_owned();
        true
    }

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

    pub fn insert_row(&mut self, source_member_id: Option<u64>) -> u64 {
        let copied_values = source_member_id
            .and_then(|id| self.members.iter().find(|member| member.id == id))
            .or_else(|| self.members.last())
            .map(|member| member.values.clone())
            .unwrap_or_default();
        let mut suffix = self.members.len();
        let id = self.next_member_id.max(1);
        self.next_member_id = id.saturating_add(1);
        let mut member_name = self.naming.format_member_name(suffix);
        while self
            .members
            .iter()
            .any(|row| row.member_name == member_name)
        {
            suffix += 1;
            member_name = self.naming.format_member_name(suffix);
        }
        let part_number = self.naming.format_part_number(suffix);
        self.members.push(GuiIpartMember {
            id,
            member_name,
            part_number,
            values: copied_values,
        });
        id
    }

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
