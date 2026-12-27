// SPDX-License-Identifier: GPL-2.0-only
//! Optional top-level `shapeGenerator` document package section (#3918).
use super::*;
use crate::shape_generator::ShapeGeneratorStudy;
use oblikovati_api::types::DOCUMENT_PART;

const SECTION: &str = "shapeGenerator";

impl DocumentPackage {
    /// Restore an optional Shape Generator study from a part document package.
    /// Example: `let study = package.restore_shape_generator()?;`
    pub fn restore_shape_generator(
        &self,
    ) -> Result<Option<ShapeGeneratorStudy>, PackageCodecError> {
        let Some(section) = self.root().get(SECTION) else {
            return Ok(None);
        };
        self.require_part_document_for_sg()?;
        if section.is_null() {
            return Ok(None);
        }
        decode_study(section).map(Some)
    }

    /// Store or remove the optional Shape Generator study on a part document package.
    /// Example: `let stored = package.with_shape_generator(Some(&study))?;`
    pub fn with_shape_generator(
        &self,
        study: Option<&ShapeGeneratorStudy>,
    ) -> Result<Self, PackageCodecError> {
        let mut candidate = self.clone();
        let Some(study) = study else {
            candidate.root_mut().remove(SECTION);
            return Ok(candidate);
        };
        self.require_part_document_for_sg()?;
        study.validate().map_err(PackageCodecError)?;
        candidate
            .root_mut()
            .insert(SECTION.into(), encode_study(study)?);
        Ok(candidate)
    }

    fn require_part_document_for_sg(&self) -> Result<(), PackageCodecError> {
        if self.manifest().document_type != DOCUMENT_PART.0 {
            return Err(PackageCodecError(format!(
                "document type {} with {SECTION}: expected a part document",
                self.manifest().document_type
            )));
        }
        Ok(())
    }
}

fn decode_study(section: &serde_yaml_ng::Value) -> Result<ShapeGeneratorStudy, PackageCodecError> {
    let study: ShapeGeneratorStudy = serde_yaml_ng::from_value(section.clone()).map_err(|c| {
        PackageCodecError(format!(
            "{SECTION} {section:?}: expected a shape generator study mapping: {c}"
        ))
    })?;
    study.validate().map_err(PackageCodecError)?;
    Ok(study)
}

fn encode_study(study: &ShapeGeneratorStudy) -> Result<serde_yaml_ng::Value, PackageCodecError> {
    serde_yaml_ng::to_value(study).map_err(|cause| {
        PackageCodecError(format!(
            "{SECTION} {study:?}: expected serializable study: {cause}"
        ))
    })
}

#[cfg(test)]
#[path = "shape_generator_tests.rs"]
mod tests;
