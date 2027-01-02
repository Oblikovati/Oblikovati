// SPDX-License-Identifier: GPL-2.0-only
//! Optional top-level `freeformCages` document package section (#4405).

use super::*;
use crate::document::FreeformCageEdits;
use serde::{Deserialize, Serialize};

const SECTION: &str = "freeformCages";

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct FreeformCageEntry {
    #[serde(default, skip_serializing_if = "is_zero")]
    level: i64,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    vertex_offsets: Vec<VertexOffsetEntry>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    edge_creases: Vec<EdgeCreaseEntry>,
}

#[derive(Debug, Serialize, Deserialize)]
struct VertexOffsetEntry {
    vertex: usize,
    offset: [f64; 3],
}

#[derive(Debug, Serialize, Deserialize)]
struct EdgeCreaseEntry {
    edge: [usize; 2],
    sharpness: f64,
}

fn is_zero(value: &i64) -> bool {
    *value == 0
}

impl DocumentPackage {
    /// Restore persisted freeform control-cage edits by feature ID.
    pub(crate) fn restore_freeform_cages(
        &self,
    ) -> Result<BTreeMap<u64, FreeformCageEdits>, PackageCodecError> {
        let Some(section) = self.root().get(SECTION).filter(|v| !v.is_null()) else {
            return Ok(BTreeMap::new());
        };
        let encoded: BTreeMap<u64, FreeformCageEntry> = serde_yaml_ng::from_value(section.clone())
            .map_err(|cause| {
                PackageCodecError(format!(
                    "{SECTION} {section:?}: expected a mapping of feature IDs to cage edits: {cause}"
                ))
            })?;
        encoded
            .into_iter()
            .map(|(feature_id, entry)| Ok((feature_id, decode_entry(feature_id, entry)?)))
            .collect()
    }

    /// Store or remove the `freeformCages` section on a part document package.
    pub(crate) fn with_freeform_cages(
        &self,
        cages: &BTreeMap<u64, FreeformCageEdits>,
    ) -> Result<Self, PackageCodecError> {
        let active = active_cages(cages);
        if self.restore_freeform_cages()? == active {
            return Ok(self.clone());
        }
        let mut candidate = self.clone();
        if active.is_empty() {
            candidate.root_mut().remove(SECTION);
            return Ok(candidate);
        }
        candidate
            .root_mut()
            .insert(SECTION.into(), serialize_cages(&active)?);
        Ok(candidate)
    }
}

fn active_cages(cages: &BTreeMap<u64, FreeformCageEdits>) -> BTreeMap<u64, FreeformCageEdits> {
    cages
        .iter()
        .filter(|(_, edits)| edits.has_edits())
        .map(|(&id, edits)| (id, edits.clone()))
        .collect()
}

fn serialize_cages(active: &BTreeMap<u64, FreeformCageEdits>) -> Result<Value, PackageCodecError> {
    let encoded: BTreeMap<u64, FreeformCageEntry> = active
        .iter()
        .map(|(&id, edits)| (id, encode_entry(edits)))
        .collect();
    serde_yaml_ng::to_value(&encoded).map_err(|cause| {
        PackageCodecError(format!(
            "{SECTION}: failed to serialize freeform cage edits: {cause}"
        ))
    })
}

fn encode_entry(edits: &FreeformCageEdits) -> FreeformCageEntry {
    FreeformCageEntry {
        level: edits.level,
        vertex_offsets: edits
            .vertex_offsets
            .iter()
            .map(|(&vertex, &offset)| VertexOffsetEntry { vertex, offset })
            .collect(),
        edge_creases: edits
            .edge_creases
            .iter()
            .map(|(&edge, &sharpness)| EdgeCreaseEntry { edge, sharpness })
            .collect(),
    }
}

fn decode_entry(
    feature_id: u64,
    entry: FreeformCageEntry,
) -> Result<FreeformCageEdits, PackageCodecError> {
    Ok(FreeformCageEdits {
        level: entry.level,
        vertex_offsets: decode_vertex_offsets(feature_id, entry.vertex_offsets)?,
        edge_creases: decode_edge_creases(feature_id, entry.edge_creases)?,
    })
}

fn decode_vertex_offsets(
    feature_id: u64,
    items: Vec<VertexOffsetEntry>,
) -> Result<BTreeMap<usize, [f64; 3]>, PackageCodecError> {
    let mut out = BTreeMap::new();
    for item in items {
        if !item.offset.iter().all(|c| c.is_finite()) {
            return Err(PackageCodecError(format!(
                "{SECTION}[{feature_id}].vertexOffsets[{}]: non-finite offset {:?}",
                item.vertex, item.offset
            )));
        }
        out.insert(item.vertex, item.offset);
    }
    Ok(out)
}

fn decode_edge_creases(
    feature_id: u64,
    items: Vec<EdgeCreaseEntry>,
) -> Result<BTreeMap<[usize; 2], f64>, PackageCodecError> {
    let mut out = BTreeMap::new();
    for item in items {
        if !item.sharpness.is_finite() || !(0.0..=1.0).contains(&item.sharpness) {
            return Err(PackageCodecError(format!(
                "{SECTION}[{feature_id}].edgeCreases[{:?}]: sharpness {} out of range 0.0..=1.0",
                item.edge, item.sharpness
            )));
        }
        out.insert(item.edge, item.sharpness);
    }
    Ok(out)
}

#[cfg(test)]
#[path = "freeform_cages_tests.rs"]
mod tests;
