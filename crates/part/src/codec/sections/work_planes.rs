// SPDX-License-Identifier: GPL-2.0-only
use super::{DocumentPackage, PackageCodecError, Value};
use crate::{
    feature::{
        FeatureSequence,
        work_plane::{PartFeatureProgramRecipe, WorkPlaneDefinition},
    },
    identity::RecipeIdAllocator,
};
use serde::{Deserialize, Serialize};

/// Authored datums and their permanent document-local allocation owner.
#[derive(Debug)]
pub struct RestoredWorkGeometry {
    pub program: FeatureSequence<WorkPlaneDefinition>,
    pub ids: RecipeIdAllocator,
}
#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
struct StoredWorkPlanes {
    recipe: PartFeatureProgramRecipe,
    feature_high_water: u64,
}
impl DocumentPackage {
    /// Restore validated recipes without cached frames; example: `package.restore_work_geometry()?`.
    pub fn restore_work_geometry(&self) -> Result<RestoredWorkGeometry, PackageCodecError> {
        require_legacy_features(self)?;
        // Keep this versioned key: old readers must reject mixed recipes, not silently drop axes (#3739).
        let section = self
            .root()
            .get("model")
            .and_then(|model| model.get("workPlanes"));
        let Some(section) = section else {
            return restore_program(FeatureSequence::default(), 0);
        };
        self.decode_work_planes(section)
    }
    fn decode_work_planes(
        &self,
        section: &Value,
    ) -> Result<RestoredWorkGeometry, PackageCodecError> {
        if self.manifest().schema_version != 3 {
            return Err(work_plane_codec_error(format!(
                "schema {}: expected schema 3",
                self.manifest().schema_version
            )));
        }
        let stored = stored_program(section)?;
        let program = FeatureSequence::from_work_plane_recipe(&stored.recipe)
            .map_err(work_plane_codec_error)?;
        restore_program(program, stored.feature_high_water)
    }
    /// Preserve complete authored programs and deleted ID reservations; example: `package.with_work_geometry(&datums, mark)?`.
    pub fn with_work_geometry(
        &self,
        program: &FeatureSequence<WorkPlaneDefinition>,
        mark: u64,
    ) -> Result<Self, PackageCodecError> {
        let previous = self.restore_work_geometry()?;
        let retained = previous.ids.high_water();
        super::sketches::require_monotonic_mark("feature", mark, retained)?;
        restore_program(program.clone(), mark)?;
        if mark == retained && previous.program.same_work_plane_recipe(program) {
            return Ok(self.clone());
        }
        let recipe = program
            .work_plane_recipe()
            .map_err(work_plane_codec_error)?;
        self.capture_work_planes(StoredWorkPlanes {
            recipe,
            feature_high_water: mark,
        })
    }
    /// Change the stored features of a file before they are restored. A file without features stays
    /// as it is.
    ///
    /// # Example
    /// ```ignore
    /// let package = package.with_changed_program(|program| replace(program))?;
    /// ```
    pub(super) fn with_changed_program(
        &self,
        change: impl FnOnce(&mut PartFeatureProgramRecipe) -> Result<(), String>,
    ) -> Result<Self, PackageCodecError> {
        let model = self.root().get("model");
        let Some(section) = model.and_then(|model| model.get("workPlanes")) else {
            return Ok(self.clone());
        };
        let mut stored = stored_program(section)?;
        change(&mut stored.recipe).map_err(work_plane_codec_error)?;
        self.capture_work_planes(stored)
    }
    fn capture_work_planes(&self, stored: StoredWorkPlanes) -> Result<Self, PackageCodecError> {
        let encoded = serde_yaml_ng::to_value(stored).map_err(work_plane_codec_error)?;
        let candidate = self.with_model_section("workPlanes", encoded);
        candidate.restore_work_geometry()?;
        Ok(candidate)
    }
    pub(super) fn with_model_section(&self, name: &str, contents: Value) -> Self {
        let mut candidate = self.clone();
        let mut model = self
            .root()
            .get("model")
            .and_then(Value::as_mapping)
            .cloned()
            .unwrap_or_default();
        model.insert(name.into(), contents);
        candidate
            .root_mut()
            .insert("model".into(), Value::Mapping(model));
        candidate
            .root_mut()
            .insert("schemaVersion".into(), 3u32.into());
        candidate.manifest_mut().schema_version = 3;
        candidate
    }
}
fn stored_program(section: &Value) -> Result<StoredWorkPlanes, PackageCodecError> {
    serde_yaml_ng::from_value(section.clone()).map_err(work_plane_codec_error)
}
fn restore_program(
    program: FeatureSequence<WorkPlaneDefinition>,
    mark: u64,
) -> Result<RestoredWorkGeometry, PackageCodecError> {
    let live: Vec<u64> = program
        .features()
        .iter()
        .map(|feature| feature.id().0)
        .collect();
    let ids = RecipeIdAllocator::restore(Some(mark), &live).map_err(work_plane_codec_error)?;
    Ok(RestoredWorkGeometry { program, ids })
}
fn require_legacy_features(package: &DocumentPackage) -> Result<(), PackageCodecError> {
    let Some(legacy) = package
        .root()
        .get("model")
        .and_then(|model| model.get("features"))
    else {
        return Ok(());
    };
    if legacy.is_null() || legacy.as_sequence().is_some_and(Vec::is_empty) {
        return Ok(());
    }
    // #3729: legacy feature payloads include domains not yet represented by Rust recipes.
    Err(PackageCodecError(format!(
        "legacy model.features {legacy:?}: expected explicit legacy feature import before Rust work-plane restore or replacement"
    )))
}
fn work_plane_codec_error(error: impl std::fmt::Display) -> PackageCodecError {
    PackageCodecError(format!(
        "model.workPlanes: expected a valid program and feature reservation mark: {error}"
    ))
}
