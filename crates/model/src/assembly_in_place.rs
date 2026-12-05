// SPDX-License-Identifier: GPL-2.0-only
//! Pure domain rules for Assembly Create In-Place Component, virtual occurrences, BOM overrides,
//! and nested in-place edit Return stacks.
#[path = "assembly_in_place_return.rs"]
mod return_stack;
use crate::assembly::{
    AssemblyOccurrenceRecipe, AssemblyRelationshipKind, AssemblyRelationshipRecipe,
};
pub use return_stack::{
    InPlaceEditHistory, InPlaceEditLevel, InPlaceReturnAvailability, InPlaceReturnTarget,
    InPlaceTransitionEntry,
};

/// Canonical error message shown when the component name field is empty.
pub const EMPTY_COMPONENT_NAME_MESSAGE: &str = "The new file name cannot be empty.";

/// Status bar prompt shown while waiting for the user to pick a base-feature sketch plane.
pub const SELECT_BASE_PLANE_PROMPT: &str = "Select sketch plane for base feature";

/// Supported Default BOM Structure values offered by Create In-Place Component.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum BomStructure {
    #[default]
    Normal,
    Inseparable,
    Purchased,
    Phantom,
    Reference,
}

impl BomStructure {
    /// Ordered choices displayed in the Default BOM Structure selector.
    pub const ALL: [Self; 5] = [
        Self::Normal,
        Self::Inseparable,
        Self::Purchased,
        Self::Phantom,
        Self::Reference,
    ];

    /// Canonical UI label for this BOM structure.
    pub fn label(self) -> &'static str {
        match self {
            Self::Normal => "Normal",
            Self::Inseparable => "Inseparable",
            Self::Purchased => "Purchased",
            Self::Phantom => "Phantom",
            Self::Reference => "Reference",
        }
    }

    /// Parse a BOM structure label (case-insensitive), returning `None` if unknown.
    pub fn from_label(label: &str) -> Option<Self> {
        let trimmed = label.trim();
        Self::ALL
            .into_iter()
            .find(|item| item.label().eq_ignore_ascii_case(trimmed))
    }
}

/// Kind of native template selected for in-place component creation.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum InPlaceComponentKind {
    #[default]
    Part,
    SheetMetal,
    Assembly,
}

impl InPlaceComponentKind {
    /// Native file extension for components created from this template kind.
    pub fn extension(self) -> &'static str {
        match self {
            Self::Part | Self::SheetMetal => "opd",
            Self::Assembly => "oad",
        }
    }

    /// Default generated name prefix for this template kind.
    pub fn name_prefix(self) -> &'static str {
        match self {
            Self::Part | Self::SheetMetal => "Part",
            Self::Assembly => "Assembly",
        }
    }

    /// Whether the "Constrain sketch plane to selected face or plane" option applies.
    pub fn supports_plane_constraint(self) -> bool {
        matches!(self, Self::Part | Self::SheetMetal)
    }
}

/// Validate a component name, rejecting empty or whitespace-only input.
pub fn validate_component_name(name: &str) -> Result<&str, &'static str> {
    let trimmed = name.trim();
    if trimmed.is_empty() {
        Err(EMPTY_COMPONENT_NAME_MESSAGE)
    } else {
        Ok(trimmed)
    }
}

/// Generate the next unused name with `prefix` (e.g. `Part1`, `Component1`, `Assembly1`).
pub fn next_generated_name(prefix: &str, existing_occurrences: &[&str]) -> String {
    let mut index = 1u64;
    loop {
        let candidate = format!("{prefix}{index}");
        let used = existing_occurrences.iter().any(|existing| {
            let stem = existing
                .rsplit_once(':')
                .map_or(*existing, |(left, _)| left);
            stem.eq_ignore_ascii_case(&candidate)
        });
        if !used {
            return candidate;
        }
        index = index.saturating_add(1);
    }
}

/// Compute the next numbered occurrence name (`<stem>:1`, `<stem>:2`, ...).
pub fn next_occurrence_name(stem: &str, existing_occurrences: &[&str]) -> String {
    let mut ordinal = 1u64;
    loop {
        let candidate = format!("{stem}:{ordinal}");
        if !existing_occurrences
            .iter()
            .any(|existing| existing.eq_ignore_ascii_case(&candidate))
        {
            return candidate;
        }
        ordinal = ordinal.saturating_add(1);
    }
}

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

/// Format the BOM structure label shown in Occurrence Properties (e.g. `Default (Purchased)`).
pub fn occurrence_bom_display(occurrence: &AssemblyOccurrenceRecipe) -> String {
    if is_bom_structure_overridden(occurrence) {
        occurrence.bom_structure.trim().to_owned()
    } else {
        format!("Default ({})", default_bom_structure(occurrence))
    }
}

/// Build a new virtual component occurrence recipe.
pub fn build_virtual_occurrence(
    name: &str,
    default_bom: BomStructure,
    existing_occurrences: &[&str],
    session_id: u64,
) -> Result<AssemblyOccurrenceRecipe, &'static str> {
    let clean = validate_component_name(name)?;
    let occ_name = next_occurrence_name(clean, existing_occurrences);
    Ok(AssemblyOccurrenceRecipe {
        session_id,
        name: occ_name,
        virtual_: true,
        virtual_part_number: clean.to_owned(),
        virtual_structure: default_bom.label().to_owned(),
        bom_structure: String::new(),
        ..Default::default()
    })
}

/// Build a new file-backed component occurrence recipe, optionally adding a Flush plane constraint.
pub fn build_file_backed_occurrence(
    name: &str,
    component_path: &str,
    default_bom: BomStructure,
    plane_constraint: Option<&str>,
    existing_occurrences: &[&str],
    session_id: u64,
) -> Result<AssemblyOccurrenceRecipe, &'static str> {
    let clean = validate_component_name(name)?;
    let occ_name = next_occurrence_name(clean, existing_occurrences);
    let mut relationships = Vec::new();
    if let Some(plane) = plane_constraint {
        relationships.push(AssemblyRelationshipRecipe {
            id: 1,
            name: "Flush:1".to_owned(),
            kind: AssemblyRelationshipKind::Flush,
            plane: plane.to_owned(),
            offset: 0.0,
            ..Default::default()
        });
    }
    let bom_structure = if default_bom == BomStructure::Normal {
        String::new()
    } else {
        default_bom.label().to_owned()
    };
    Ok(AssemblyOccurrenceRecipe {
        session_id,
        name: occ_name,
        component: component_path.to_owned(),
        relationships,
        bom_structure,
        ..Default::default()
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bom_structure_lists_all_five_canonical_options() {
        let labels: Vec<&str> = BomStructure::ALL.iter().map(|b| b.label()).collect();
        assert_eq!(
            labels,
            vec!["Normal", "Inseparable", "Purchased", "Phantom", "Reference"]
        );
        assert_eq!(
            BomStructure::from_label("purchased"),
            Some(BomStructure::Purchased)
        );
    }

    #[test]
    fn empty_name_is_rejected_and_generated_names_skip_existing() {
        assert_eq!(
            validate_component_name("   "),
            Err(EMPTY_COMPONENT_NAME_MESSAGE)
        );
        assert_eq!(
            next_generated_name("Part", &["Part1:1", "Part2:1"]),
            "Part3"
        );
        assert_eq!(
            next_generated_name("Component", &["Component1:1"]),
            "Component2"
        );
        assert_eq!(next_generated_name("Assembly", &[]), "Assembly1");
    }

    #[test]
    fn virtual_occurrence_tracks_default_and_reference_override() {
        let mut occ =
            build_virtual_occurrence("Component2", BomStructure::Purchased, &[], 1).unwrap();
        assert_eq!(occ.name, "Component2:1");
        assert!(occ.virtual_);
        assert_eq!(occ.virtual_part_number, "Component2");
        assert_eq!(effective_bom_structure(&occ), "Purchased");
        assert_eq!(occurrence_bom_display(&occ), "Default (Purchased)");
        assert!(!is_bom_structure_overridden(&occ));

        occ.bom_structure = "Reference".to_owned();
        assert!(is_bom_structure_overridden(&occ));
        assert_eq!(effective_bom_structure(&occ), "Reference");
        assert_eq!(occurrence_bom_display(&occ), "Reference");

        occ.bom_structure.clear();
        assert!(!is_bom_structure_overridden(&occ));
        assert_eq!(effective_bom_structure(&occ), "Purchased");
        assert_eq!(occurrence_bom_display(&occ), "Default (Purchased)");
    }

    #[test]
    fn file_backed_occurrence_attaches_flush_only_when_constrained() {
        let constrained = build_file_backed_occurrence(
            "Bracket",
            "/tmp/Bracket.opd",
            BomStructure::Normal,
            Some("XY Plane"),
            &[],
            1,
        )
        .unwrap();
        assert_eq!(constrained.name, "Bracket:1");
        assert_eq!(constrained.relationships.len(), 1);
        assert_eq!(constrained.relationships[0].name, "Flush:1");
        assert_eq!(
            constrained.relationships[0].kind,
            AssemblyRelationshipKind::Flush
        );

        let unconstrained = build_file_backed_occurrence(
            "Bracket",
            "/tmp/Bracket.opd",
            BomStructure::Normal,
            None,
            &["Bracket:1"],
            2,
        )
        .unwrap();
        assert_eq!(unconstrained.name, "Bracket:2");
        assert!(unconstrained.relationships.is_empty());
    }
}
