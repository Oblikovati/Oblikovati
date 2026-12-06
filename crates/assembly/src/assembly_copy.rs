// SPDX-License-Identifier: GPL-2.0-only
//! Pure naming and status rules for Assembly Copy Components.
use std::collections::BTreeSet;

/// Default File Name rule for new component copies.
pub const DEFAULT_FILE_NAME_RULE: &str = "<File Name>_CPY";
/// Default Display Name rule tracking each row's resolved file base name.
pub const DEFAULT_DISPLAY_NAME_RULE: &str = "<File Name>";

/// Per-occurrence action chosen on the Copy Components Status stage.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum CopyComponentStatus {
    /// Blue: create a new component file and place a copy.
    #[default]
    Copy,
    /// Yellow: reuse the existing component file and place another occurrence.
    Reuse,
    /// Gray: exclude this occurrence from the copy operation.
    Exclude,
}

/// Naming state for one selected occurrence in Copy Components.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CopyComponentNamingRow {
    pub occurrence_name: String,
    pub source_stem: String,
    pub status: CopyComponentStatus,
    pub output_base_name: String,
    pub display_name: String,
}

/// Apply File Name and Display Name rules across selected rows.
/// Returns `true` when the Increment option is enabled (token-based rule),
/// or `false` when a literal rule forces automatic disambiguation.
/// Example: `let inc = apply_naming_rules(&mut rows, "SharedCopy", "<File Name>");`.
pub fn apply_naming_rules(
    rows: &mut [CopyComponentNamingRow],
    file_name_rule: &str,
    display_name_rule: &str,
) -> bool {
    let uses_token = file_name_rule.contains("<File Name>");
    let mut used = BTreeSet::new();
    for row in rows.iter_mut() {
        if row.status != CopyComponentStatus::Copy {
            row.output_base_name.clear();
            row.display_name.clear();
            continue;
        }
        let raw_base = resolve_file_base(&row.source_stem, file_name_rule, uses_token);
        let unique_base = disambiguate_name(&raw_base, &mut used);
        row.display_name = resolve_display_name(&unique_base, display_name_rule);
        row.output_base_name = unique_base;
    }
    uses_token
}

fn resolve_file_base(source_stem: &str, rule: &str, uses_token: bool) -> String {
    if uses_token {
        let replaced = rule.replace("<File Name>", source_stem);
        let trimmed = replaced.trim();
        if trimmed.is_empty() {
            format!("{source_stem}_CPY")
        } else {
            trimmed.to_owned()
        }
    } else {
        let trimmed = rule.trim();
        if trimmed.is_empty() {
            format!("{source_stem}_CPY")
        } else {
            trimmed.to_owned()
        }
    }
}

fn disambiguate_name(candidate: &str, used: &mut BTreeSet<String>) -> String {
    if used.insert(candidate.to_owned()) {
        return candidate.to_owned();
    }
    let mut suffix = 1_u64;
    loop {
        let next = format!("{candidate}{suffix}");
        if used.insert(next.clone()) {
            return next;
        }
        suffix += 1;
    }
}

fn resolve_display_name(output_base: &str, display_rule: &str) -> String {
    let trimmed = display_rule.trim();
    if trimmed.is_empty() || trimmed == "<File Name>" {
        output_base.to_owned()
    } else if trimmed.contains("<File Name>") {
        trimmed.replace("<File Name>", output_base)
    } else {
        trimmed.to_owned()
    }
}

/// Strip a trailing `:N` occurrence ordinal when present.
/// Example: `occurrence_base_name("Component:1") == "Component"`.
pub fn occurrence_base_name(name: &str) -> &str {
    let Some((base, suffix)) = name.rsplit_once(':') else {
        return name;
    };
    if !base.is_empty() && !suffix.is_empty() && suffix.chars().all(|c| c.is_ascii_digit()) {
        base
    } else {
        name
    }
}

/// Choose the next unused `base:N` occurrence name in an assembly.
/// Example: `next_numbered_occurrence_name(&["Component:1", "Component:2"], "Component:1") == "Component:3"`.
pub fn next_numbered_occurrence_name(existing: &[&str], base: &str) -> String {
    let stem = occurrence_base_name(base);
    let mut index = 1_u64;
    loop {
        let candidate = format!("{stem}:{index}");
        if !existing.contains(&candidate.as_str()) {
            return candidate;
        }
        index += 1;
    }
}

/// Propose the new assembly name when Create New Assembly is checked.
/// Example: `proposed_assembly_copy_name("assembly.oad") == "assembly_CPY"`.
pub fn proposed_assembly_copy_name(assembly_name: &str) -> String {
    let stem = assembly_name
        .strip_suffix(".oad")
        .or_else(|| assembly_name.strip_suffix(".OAD"))
        .unwrap_or(assembly_name);
    format!("{stem}_CPY")
}

#[cfg(test)]
#[path = "assembly_copy_tests.rs"]
mod tests;
