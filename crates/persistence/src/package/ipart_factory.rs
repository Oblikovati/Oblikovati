// SPDX-License-Identifier: GPL-2.0-only
//! Persist document-owned iPart factory tables in their own schema-2 YAML section.
use super::*;
use oblikovati_api::types::DOCUMENT_PART;
use oblikovati_model::ipart_factory::IpartFactory;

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
        let factory: IpartFactory =
            serde_yaml_ng::from_value(section.clone()).map_err(|cause| {
                PackageCodecError(format!(
                    "{SECTION} {section:?}: expected an iPart factory recipe: {cause}"
                ))
            })?;
        factory.validate().map_err(PackageCodecError)?;
        Ok(Some(factory))
    }

    /// Store or remove the part iPart factory without disturbing unrelated sections.
    /// Example: `package.with_ipart_factory(snapshot.ipart_factory.as_ref())?` during save.
    pub fn with_ipart_factory(
        &self,
        factory: Option<&IpartFactory>,
    ) -> Result<Self, PackageCodecError> {
        if self.manifest().document_type != DOCUMENT_PART.0 && factory.is_some() {
            return Err(PackageCodecError(format!(
                "document type {}, iPart factory present true: expected part document",
                self.manifest().document_type
            )));
        }
        let mut candidate = self.clone();
        let Some(factory) = factory else {
            candidate.root_mut().remove(SECTION);
            return Ok(candidate);
        };
        factory.validate().map_err(PackageCodecError)?;
        let encoded = serde_yaml_ng::to_value(factory).map_err(|cause| {
            PackageCodecError(format!(
                "iPart factory {factory:?}: expected serializable native content: {cause}"
            ))
        })?;
        candidate.root_mut().insert(SECTION.into(), encoded);
        Ok(candidate)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use oblikovati_api::types::DOCUMENT_DRAWING;
    use oblikovati_model::ipart_factory::IPART_SUPPRESS;

    #[test]
    fn ipart_factory_round_trips_through_native_yaml() {
        let package = DocumentPackage::empty(DOCUMENT_PART, "Part9");
        assert!(package.restore_ipart_factory().unwrap().is_none());

        let mut factory = IpartFactory::new_for_document("Part9");
        factory.add_parameter_column(3, "d0", "8 mm");
        factory.add_suppression_column(2, "Fillet1", false);
        factory.add_property_column("Summary Information", "Category", "");
        let other_id = factory.add_other_column();
        factory.rename_other_column(&other_id, "CaptureCode");
        factory.insert_row(Some(1));
        factory.members[1]
            .values
            .insert("suppress:2".into(), IPART_SUPPRESS.into());
        factory.activate(2).unwrap();
        factory.set_edit_scope(oblikovati_model::ipart_factory::IpartEditScope::Member);

        let encoded = package
            .with_ipart_factory(Some(&factory))
            .unwrap()
            .encode()
            .unwrap();
        let decoded = DocumentPackage::decode(&encoded).unwrap();
        let restored = decoded.restore_ipart_factory().unwrap().unwrap();
        assert_eq!(restored, factory);
        assert_eq!(
            restored.edit_scope,
            oblikovati_model::ipart_factory::IpartEditScope::Member
        );
        super::super::validation::validate_root(decoded.root()).unwrap();
    }

    #[test]
    fn non_part_document_refuses_ipart_factory() {
        let drawing = DocumentPackage::empty(DOCUMENT_DRAWING, "Drawing");
        let factory = IpartFactory::new_for_document("Drawing");
        assert!(drawing.with_ipart_factory(Some(&factory)).is_err());
    }
}
