// SPDX-License-Identifier: GPL-2.0-only
//! Optional top-level `objectPivots` document package section (#4405).
//!
//! It has the pivots of an object for the feature that makes the object, in centimeters. One place
//! is for all of its pivots. In a file without the section, each object has them at the origin.

use super::*;
use crate::document::object_pivots::ObjectPivots;

const SECTION: &str = "objectPivots";

type Pivots = BTreeMap<u64, ObjectPivots>;

impl DocumentPackage {
    /// Restore the pivots; a package without the section has none.
    pub(crate) fn restore_object_pivots(&self) -> Result<Pivots, PackageCodecError> {
        let Some(section) = self.root().get(SECTION).filter(|v| !v.is_null()) else {
            return Ok(Pivots::new());
        };
        let refuse = |cause: String| {
            let expected = "finite places for each feature number";
            PackageCodecError(format!(
                "{SECTION} {section:?}: expected {expected}: {cause}"
            ))
        };
        let pivots: Pivots = serde_yaml_ng::from_value(section.clone())
            .map_err(|cause| refuse(cause.to_string()))?;
        match pivots.values().all(ObjectPivots::is_finite) {
            true => Ok(pivots),
            false => Err(refuse("a coordinate is not finite".into())),
        }
    }

    /// Store the pivots, or remove the section when no object has one.
    pub(crate) fn with_object_pivots(mut self, pivots: &Pivots) -> Result<Self, PackageCodecError> {
        if pivots.is_empty() {
            self.root_mut().remove(SECTION);
            return Ok(self);
        }
        let value = serde_yaml_ng::to_value(pivots)
            .map_err(|cause| PackageCodecError(format!("{SECTION} {pivots:?}: {cause}")))?;
        self.root_mut().insert(SECTION.into(), value);
        Ok(self)
    }
}
