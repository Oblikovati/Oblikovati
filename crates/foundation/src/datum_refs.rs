// SPDX-License-Identifier: GPL-2.0-only
//! Shared datum reference identities, feature read footprints, and cloneable error causes.

use crate::identity::{ReferenceEnvelope, topology_reference_document};
use serde::{Deserialize, Serialize};
use std::{collections::BTreeSet, error::Error, fmt, sync::Arc};

/// Permanent document-local feature identity used by authored datum and sketch recipes.
#[derive(Clone, Copy, Eq, Ord, PartialEq, PartialOrd, Serialize, Deserialize)]
pub struct DatumFeatureId(pub u64);

/// Saved sketch identity, in a namespace distinct from entity and constraint IDs.
#[derive(Clone, Copy, Debug, Default, Eq, Ord, PartialEq, PartialOrd, Serialize, Deserialize)]
pub struct DocumentSketchId(pub u64);

/// Persistent local sketch entity identity supplied by the owning document, never by solver order.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub struct SketchLocalEntityId(pub u64);

impl fmt::Debug for SketchLocalEntityId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_tuple("SketchEntityId").field(&self.0).finish()
    }
}

/// Stable sketch constraint identity, separate from the point/curve identity namespace.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub struct SketchConstraintId(pub u64);

/// Origin construction frames, independent of collection positions or wire strings.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub enum WorkPlaneOrigin {
    XY,
    XZ,
    YZ,
}

impl fmt::Debug for DatumFeatureId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_tuple("FeatureId").field(&self.0).finish()
    }
}

/// Document-local read identities, separate namespaces even when numbers match.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd, Serialize, Deserialize)]
pub enum FeatureReadKey {
    Feature(DatumFeatureId),
    Parameter(u64),
    Sketch(u64),
}

/// Explicit reads and conservative attribution status; empty is not unknown.
#[derive(Clone, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FeatureReadFootprint {
    pub keys: BTreeSet<FeatureReadKey>,
    unattributed: bool,
}

impl FeatureReadFootprint {
    /// Deduplicate owned reads.
    pub fn new(keys: impl IntoIterator<Item = FeatureReadKey>, unattributed: bool) -> Self {
        Self {
            keys: keys.into_iter().collect(),
            unattributed,
        }
    }

    /// Inspect deterministic attributed keys.
    pub fn keys(&self) -> &BTreeSet<FeatureReadKey> {
        &self.keys
    }

    /// Inspect conservative read status.
    pub fn has_unattributed_reads(&self) -> bool {
        self.unattributed
    }

    /// Extract all feature IDs read by this footprint.
    pub fn feature_drivers(&self) -> Vec<DatumFeatureId> {
        self.keys
            .iter()
            .filter_map(|key| match key {
                FeatureReadKey::Feature(id) => Some(*id),
                _ => None,
            })
            .collect()
    }

    /// Report whether any changed key affects this footprint.
    pub fn affected_by(&self, changed: &BTreeSet<FeatureReadKey>) -> bool {
        !changed.is_empty() && (self.unattributed || !self.keys.is_disjoint(changed))
    }
}

/// A complete face name; binding to a current body occurs during replay.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(try_from = "Vec<u8>", into = "Vec<u8>")]
pub struct WorkPlaneFaceReference {
    key: Vec<u8>,
    source: DatumFeatureId,
}

impl WorkPlaneFaceReference {
    /// Validate the semantic face name; example: `WorkPlaneFaceReference::new(key)?`.
    pub fn new(key: Vec<u8>) -> Result<Self, String> {
        topology_reference_document(&key)?;
        let envelope = ReferenceEnvelope::decode(&key).map_err(|cause| cause.to_string())?;
        if envelope.kind != 1 {
            return Err(format!(
                "face key {key:?} kind {}: expected face kind 1",
                envelope.kind
            ));
        }
        Ok(Self {
            source: DatumFeatureId(envelope.context),
            key,
        })
    }

    /// Borrow the full name.
    pub fn key(&self) -> &[u8] {
        &self.key
    }

    /// Identify the producer feature.
    pub fn source(&self) -> DatumFeatureId {
        self.source
    }
}

impl TryFrom<Vec<u8>> for WorkPlaneFaceReference {
    type Error = String;
    fn try_from(key: Vec<u8>) -> Result<Self, Self::Error> {
        Self::new(key)
    }
}

impl From<WorkPlaneFaceReference> for Vec<u8> {
    fn from(reference: WorkPlaneFaceReference) -> Self {
        reference.key
    }
}

/// One stable axis reference shared by datums and sketch orientation.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum WorkAxisReference {
    OriginX,
    OriginY,
    OriginZ,
    Feature(DatumFeatureId),
}

/// A current datum point identified independently of collection order.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum WorkPointReference {
    Origin,
    Feature(DatumFeatureId),
}

/// Stable plane reference resolved by feature or face identity, never by nearest geometry.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub enum WorkPlaneReference {
    Origin(WorkPlaneOrigin),
    Feature(DatumFeatureId),
    Face(WorkPlaneFaceReference),
    /// A migrated Go prism face using the Go surface frame convention (#3882).
    GoPrismFace(WorkPlaneFaceReference),
}

/// Cloneable, `PartialEq`-compatible error wrapper preserving concrete `.source()` downcasting.
#[derive(Clone)]
pub struct SharedCause {
    message: String,
    inner: Arc<dyn Error + Send + Sync + 'static>,
}

impl SharedCause {
    /// Wrap any concrete error while preserving its type for `Error::source()` downcasting.
    pub fn new<E: Error + Send + Sync + 'static>(error: E) -> Self {
        let message = error.to_string();
        Self {
            message,
            inner: Arc::new(error),
        }
    }

    /// Borrow the wrapped concrete error as a trait object.
    pub fn as_error(&self) -> &(dyn Error + 'static) {
        self.inner.as_ref()
    }
}

impl PartialEq for SharedCause {
    fn eq(&self, other: &Self) -> bool {
        self.message == other.message
    }
}

impl fmt::Debug for SharedCause {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Debug::fmt(&self.inner, f)
    }
}

impl fmt::Display for SharedCause {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(&self.inner, f)
    }
}
