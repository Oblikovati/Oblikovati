// SPDX-License-Identifier: GPL-2.0-only
//! Persisted assembly occurrence definitions without resolved component ownership.
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// Supported assembly relationship kinds listed in the model browser.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum AssemblyRelationshipKind {
    Flush,
    Rigid,
}

/// One authored assembly relationship attached to an occurrence.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct AssemblyRelationshipRecipe {
    pub name: String,
    pub kind: AssemblyRelationshipKind,
    pub plane: String,
    pub offset: f64,
}

/// One Go-compatible occurrence recipe; example: `AssemblyOccurrenceRecipe::default()`.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase", deny_unknown_fields)]
pub struct AssemblyOccurrenceRecipe {
    /// Session identity; it is assigned on open and is not stored in Go packages.
    #[serde(skip)]
    pub session_id: u64,
    /// Assembly relationships attached to this occurrence; omitted when empty for Go compatibility.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub relationships: Vec<AssemblyRelationshipRecipe>,
    pub name: String,
    pub component: String,
    pub transform: Vec<f64>,
    pub suppressed: bool,
    /// Display visibility override; omitted when visible for Go package compatibility.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub hidden: bool,
    pub grounded: bool,
    pub adaptive: bool,
    pub flexible: bool,
    pub child_transforms: BTreeMap<String, Vec<f64>>,
    pub substitute: bool,
    pub bom_structure: String,
    #[serde(rename = "virtual")]
    pub virtual_: bool,
    pub virtual_part_number: String,
    pub virtual_description: String,
    pub virtual_structure: String,
}

/// Assign session IDs in saved placement order when an assembly is opened.
/// Example: `assign_open_occurrence_ids(&mut records)?` before creating history.
pub fn assign_open_occurrence_ids(records: &mut [AssemblyOccurrenceRecipe]) -> Result<(), String> {
    if let Some(record) = records.iter().find(|record| record.session_id != 0) {
        return Err(format!(
            "occurrence {:?} session ID {}: expected an unassigned record",
            record.name, record.session_id
        ));
    }
    let count = u64::try_from(records.len()).map_err(|_| {
        format!(
            "occurrence count {}: expected an available session ID",
            records.len()
        )
    })?;
    for (id, record) in (1..=count).zip(records.iter_mut()) {
        record.session_id = id;
    }
    Ok(())
}

impl AssemblyOccurrenceRecipe {
    /// Read the external component reference, if any; example: `occurrence.component_reference()`.
    pub fn component_reference(&self) -> Option<&str> {
        (!self.virtual_ && !self.component.is_empty()).then_some(self.component.as_str())
    }
    /// Validate saved matrices before resolving the component; example: `occurrence.validate()?`.
    pub fn validate(&self) -> Result<(), String> {
        validate_cells(&self.name, "transform", &self.transform, true)?;
        for (child, cells) in &self.child_transforms {
            validate_cells(&self.name, &format!("child {child:?}"), cells, false)?;
        }
        Ok(())
    }
    /// Resolve an omitted transform to identity; example: `let matrix = occurrence.placement()?`.
    pub fn placement(&self) -> Result<oblikovati_api::types::Matrix, String> {
        self.validate()?;
        let cells = if self.transform.is_empty() {
            [
                1., 0., 0., 0., 0., 1., 0., 0., 0., 0., 1., 0., 0., 0., 0., 1.,
            ]
        } else {
            self.transform
                .as_slice()
                .try_into()
                .expect("validated matrix length")
        };
        Ok(oblikovati_api::types::Matrix { cells })
    }
}

/// Return each external component once, in placement order; example: `component_references(&occurrences)`.
pub fn component_references(records: &[AssemblyOccurrenceRecipe]) -> Vec<&str> {
    let mut seen = std::collections::BTreeSet::new();
    records
        .iter()
        .filter_map(AssemblyOccurrenceRecipe::component_reference)
        .filter(|name| seen.insert(*name))
        .collect()
}
fn validate_cells(
    name: &str,
    field: &str,
    cells: &[f64],
    allow_identity: bool,
) -> Result<(), String> {
    if (cells.len() == 16 || allow_identity && cells.is_empty())
        && cells.iter().all(|v| v.is_finite())
    {
        return Ok(());
    }
    Err(format!(
        "occurrence {name:?} {field} {cells:?}: expected {}finite row-major cells",
        if allow_identity { "zero or 16 " } else { "16 " }
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rigid_relationship_attaches_to_occurrence_recipe() {
        let mut occurrence = AssemblyOccurrenceRecipe {
            name: "LayoutComponent:1".into(),
            ..Default::default()
        };
        occurrence.relationships.push(AssemblyRelationshipRecipe {
            name: "Rigid:1".into(),
            kind: AssemblyRelationshipKind::Rigid,
            plane: "LayoutComponent:1 <-> LayoutComponent:2".into(),
            offset: 0.0,
        });
        assert_eq!(occurrence.relationships.len(), 1);
        assert_eq!(
            occurrence.relationships[0].kind,
            AssemblyRelationshipKind::Rigid
        );
        assert_eq!(occurrence.relationships[0].name, "Rigid:1");
    }

    #[test]
    fn hidden_and_relationships_round_trip_and_default_omits_them() {
        let plain = AssemblyOccurrenceRecipe {
            name: "Part:1".into(),
            component: "part.opd".into(),
            ..Default::default()
        };
        let plain_json = serde_json::to_string(&plain).unwrap();
        assert!(!plain_json.contains("hidden"));
        assert!(!plain_json.contains("relationships"));
        let decoded_plain: AssemblyOccurrenceRecipe = serde_json::from_str(&plain_json).unwrap();
        assert!(!decoded_plain.hidden);
        assert!(decoded_plain.relationships.is_empty());

        let mut custom = plain;
        custom.hidden = true;
        custom.relationships.push(AssemblyRelationshipRecipe {
            name: "Rigid:1".into(),
            kind: AssemblyRelationshipKind::Rigid,
            plane: "Part:1 <-> Part:2".into(),
            offset: 0.0,
        });
        let custom_json = serde_json::to_string(&custom).unwrap();
        let decoded: AssemblyOccurrenceRecipe = serde_json::from_str(&custom_json).unwrap();
        assert_eq!(decoded, custom);
    }
}
