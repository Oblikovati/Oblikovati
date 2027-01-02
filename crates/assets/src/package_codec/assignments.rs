// SPDX-License-Identifier: GPL-2.0-only
use super::records::null_record;
use crate::assets::{AssetAssignments, AssignmentReference};
use serde::{Deserialize, Serialize};
use serde_yaml_ng::{Mapping, Value};
use std::collections::BTreeSet;
#[derive(Default, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub(super) struct AssignmentRecipe {
    #[serde(deserialize_with = "null_record")]
    pub part_material: String,
    #[serde(deserialize_with = "null_record")]
    pub part_appearance: String,
    #[serde(deserialize_with = "null_record")]
    pub body_material: Mapping,
    #[serde(deserialize_with = "null_record")]
    pub body_appearance: Mapping,
    #[serde(deserialize_with = "null_record")]
    pub face_appearance: Mapping,
}
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
struct OccurrenceReference {
    reference_key: String,
    occurrence_path: Vec<String>,
}
impl AssignmentRecipe {
    /// Restore validated asset assignments from this serialized recipe.
    pub fn restore(&self, schema: u32) -> Result<AssetAssignments, String> {
        let mut out = AssetAssignments::default();
        out.set_part_material(&self.part_material)?;
        out.set_part_appearance(&self.part_appearance)?;
        type Setter = fn(&mut AssetAssignments, &AssignmentReference, &str) -> Result<(), String>;
        let groups: [(&Mapping, Setter); 3] = [
            (&self.body_material, AssetAssignments::set_body_material),
            (&self.body_appearance, AssetAssignments::set_body_appearance),
            (&self.face_appearance, AssetAssignments::set_face_appearance),
        ];
        for (entries, apply) in groups {
            restore_overrides(entries, schema, &mut out, apply)?;
        }
        Ok(out)
    }

    /// Capture document asset assignments into a serializable recipe.
    pub fn capture(assignments: &AssetAssignments) -> Result<Self, String> {
        Ok(Self {
            part_material: assignments.part_material_id().unwrap_or_default().into(),
            part_appearance: assignments.part_appearance_id().unwrap_or_default().into(),
            body_material: capture_overrides(assignments.body_materials())?,
            body_appearance: capture_overrides(assignments.body_appearances())?,
            face_appearance: capture_overrides(assignments.face_appearances())?,
        })
    }

    /// Return whether any override uses an assembly occurrence reference.
    pub fn has_occurrences(&self) -> bool {
        [
            &self.body_material,
            &self.body_appearance,
            &self.face_appearance,
        ]
        .iter()
        .any(|entries| entries.keys().any(Value::is_mapping))
    }
}

fn restore_overrides(
    entries: &Mapping,
    schema: u32,
    assignments: &mut AssetAssignments,
    apply: fn(&mut AssetAssignments, &AssignmentReference, &str) -> Result<(), String>,
) -> Result<(), String> {
    let mut seen = BTreeSet::new();
    for (key, value) in entries {
        let target = restore_reference(key, schema)?;
        require_unique_target(&mut seen, &target)?;
        let id = value
            .as_str()
            .ok_or_else(|| format!("assignment asset {value:?}: expected an asset ID string"))?;
        apply(assignments, &target, id)?;
    }
    Ok(())
}

fn require_unique_target(
    seen: &mut BTreeSet<AssignmentReference>,
    target: &AssignmentReference,
) -> Result<(), String> {
    if !seen.insert(target.clone()) {
        return Err(format!(
            "assignment target {target:?}: expected a unique reference in its assignment family"
        ));
    }
    Ok(())
}
fn restore_reference(key: &Value, schema: u32) -> Result<AssignmentReference, String> {
    if let Some(key) = key.as_str() {
        return AssignmentReference::new(key, vec![]);
    }
    if schema < 3 {
        return Err(format!(
            "assignment reference {key:?}, schema {schema}: expected schema 3 for an occurrence reference"
        ));
    }
    let record: OccurrenceReference = serde_yaml_ng::from_value(key.clone()).map_err(|cause| {
        format!("assignment reference {key:?}: expected referenceKey and occurrencePath: {cause}")
    })?;
    AssignmentReference::new(&record.reference_key, record.occurrence_path)
}
fn capture_overrides<'a>(
    entries: impl Iterator<Item = (&'a AssignmentReference, &'a str)>,
) -> Result<Mapping, String> {
    let mut encoded = Mapping::new();
    for (target, id) in entries {
        encoded.insert(capture_reference(target)?, Value::String(id.into()));
    }
    Ok(encoded)
}
fn capture_reference(target: &AssignmentReference) -> Result<Value, String> {
    if target.occurrence_path().is_empty() {
        return Ok(Value::String(target.reference_key().into()));
    }
    serde_yaml_ng::to_value(OccurrenceReference {
        reference_key: target.reference_key().into(),
        occurrence_path: target.occurrence_path().to_vec(),
    })
    .map_err(|cause| cause.to_string())
}
