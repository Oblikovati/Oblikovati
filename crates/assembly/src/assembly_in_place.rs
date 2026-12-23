// SPDX-License-Identifier: GPL-2.0-only
//! The BOM structure of an occurrence: its default and its override.
use crate::assembly::AssemblyOccurrenceRecipe;

/// Return the component's default (non-overridden) BOM structure label.
pub fn default_bom_structure(occurrence: &AssemblyOccurrenceRecipe) -> String {
    if occurrence.virtual_ && !occurrence.virtual_structure.trim().is_empty() {
        return occurrence.virtual_structure.trim().to_owned();
    }
    "Normal".to_owned()
}

/// Return true when the occurrence has an explicit BOM structure override (such as Reference).
pub fn is_bom_structure_overridden(occurrence: &AssemblyOccurrenceRecipe) -> bool {
    let trimmed = occurrence.bom_structure.trim();
    !trimmed.is_empty() && !trimmed.eq_ignore_ascii_case("Default")
}

/// Return the effective BOM structure for Model Data and rollup views.
pub fn effective_bom_structure(occurrence: &AssemblyOccurrenceRecipe) -> String {
    if is_bom_structure_overridden(occurrence) {
        occurrence.bom_structure.trim().to_owned()
    } else {
        default_bom_structure(occurrence)
    }
}

#[cfg(test)]
#[path = "assembly_in_place_tests.rs"]
mod tests;
