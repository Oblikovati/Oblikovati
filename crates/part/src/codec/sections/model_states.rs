// SPDX-License-Identifier: GPL-2.0-only
//! Part member recipes are retained independently from assembly representation tuples.
use super::*;
use oblikovati_api::types::DOCUMENT_PART;
use crate::model_state::ModelStateMembers;
const SECTION: &str = "partModelStates";
impl DocumentPackage {
    /// Restore validated part members, supplying Primary for older part files.
    /// Example: `package.restore_model_states()?` before history construction.
    pub fn restore_model_states(&self) -> Result<Option<ModelStateMembers>, PackageCodecError> {
        if self.manifest().document_type != DOCUMENT_PART.0 {
            if self.root().contains_key(SECTION) {
                return Err(PackageCodecError(format!(
                    "document type {} with {SECTION}: expected a part document",
                    self.manifest().document_type
                )));
            }
            return Ok(None);
        }
        let Some(section) = self.root().get(SECTION) else {
            return Ok(Some(ModelStateMembers::default()));
        };
        let members: ModelStateMembers =
            serde_yaml_ng::from_value(section.clone()).map_err(|cause| {
                PackageCodecError(format!(
                    "{SECTION} {section:?}: expected a model-state member recipe: {cause}"
                ))
            })?;
        members.validate().map_err(PackageCodecError)?;
        Ok(Some(members))
    }
    /// Capture part members without changing unrelated sections.
    /// Example: `package.with_model_states(snapshot.model_states.as_ref())?` during save.
    pub fn with_model_states(
        &self,
        members: Option<&ModelStateMembers>,
    ) -> Result<Self, PackageCodecError> {
        if self.manifest().document_type != DOCUMENT_PART.0 && members.is_some() {
            return Err(PackageCodecError(format!(
                "document type {}, members present {}: expected model-state members only for part documents",
                self.manifest().document_type,
                members.is_some()
            )));
        }
        let Some(members) = members else {
            if self.root().contains_key(SECTION) {
                return Err(PackageCodecError(format!(
                    "{SECTION} content None: expected retained owned part members"
                )));
            }
            return Ok(self.clone());
        };
        members.validate().map_err(PackageCodecError)?;
        let encoded = serde_yaml_ng::to_value(members).map_err(|cause| {
            PackageCodecError(format!(
                "members {members:?}: expected serializable native content: {cause}"
            ))
        })?;
        let mut candidate = self.clone();
        candidate.root_mut().insert(SECTION.into(), encoded);
        Ok(candidate)
    }
}
#[cfg(test)]
#[path = "model_states_tests.rs"]
mod tests;
