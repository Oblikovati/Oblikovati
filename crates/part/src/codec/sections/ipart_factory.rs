// SPDX-License-Identifier: GPL-2.0-only
//! Persist document-owned iPart factory tables in their own schema-2 YAML section.
use super::*;
use crate::ipart_factory::IpartFactory;
use oblikovati_api::types::DOCUMENT_PART;

const SECTION: &str = "partIpartFactory";

impl DocumentPackage {
    /// Restore a validated part iPart factory if present.
    /// Example: `package.restore_ipart_factory()?` before history construction.
    pub fn restore_ipart_factory(&self) -> Result<Option<IpartFactory>, PackageCodecError> {
        let Some(section) = self.root().get(SECTION) else {
            return Ok(None);
        };
        if self.manifest().document_type != DOCUMENT_PART.0 {
            return Err(PackageCodecError(format!(
                "document type {} with {SECTION}: expected a part document",
                self.manifest().document_type
            )));
        }
        if section.is_null() {
            return Ok(None);
        }
        decode_ipart_factory(section).map(Some)
    }

    /// Store or remove the part iPart factory without disturbing unrelated sections.
    /// Example: `package.with_ipart_factory(snapshot.ipart_factory.as_ref())?` during save.
    pub fn with_ipart_factory(
        &self,
        factory: Option<&IpartFactory>,
    ) -> Result<Self, PackageCodecError> {
        let mut candidate = self.clone();
        let Some(factory) = factory else {
            candidate.root_mut().remove(SECTION);
            return Ok(candidate);
        };
        if self.manifest().document_type != DOCUMENT_PART.0 {
            return Err(PackageCodecError(format!(
                "document type {}, iPart factory present true: expected part document",
                self.manifest().document_type
            )));
        }
        factory.validate().map_err(PackageCodecError)?;
        let encoded = encode_ipart_factory(factory)?;
        candidate.root_mut().insert(SECTION.into(), encoded);
        Ok(candidate)
    }
}

fn decode_ipart_factory(section: &serde_yaml_ng::Value) -> Result<IpartFactory, PackageCodecError> {
    let factory: IpartFactory = serde_yaml_ng::from_value(section.clone()).map_err(|cause| {
        PackageCodecError(format!(
            "{SECTION} {section:?}: expected an iPart factory recipe: {cause}"
        ))
    })?;
    factory.validate().map_err(PackageCodecError)?;
    Ok(factory)
}

fn encode_ipart_factory(factory: &IpartFactory) -> Result<serde_yaml_ng::Value, PackageCodecError> {
    serde_yaml_ng::to_value(factory).map_err(|cause| {
        PackageCodecError(format!(
            "iPart factory {factory:?}: expected serializable native content: {cause}"
        ))
    })
}

#[cfg(test)]
#[path = "ipart_factory_tests.rs"]
mod tests;
