// SPDX-License-Identifier: GPL-2.0-only
//! Part member recipes are retained independently from assembly representation tuples.
use super::*;
use crate::model_state::ModelStateMembers;
use oblikovati_api::types::DOCUMENT_PART;
const SECTION: &str = "partModelStates";
impl DocumentPackage {
    /// Restore validated part members, supplying Primary for older part files.
    /// Example: `package.restore_model_states()?` before history construction.
    pub fn restore_model_states(&self) -> Result<Option<ModelStateMembers>, PackageCodecError> {
        if self.manifest().document_type != DOCUMENT_PART.0 {
            return self.reject_nonpart_model_states();
        }
        let Some(section) = self.root().get(SECTION) else {
            return Ok(Some(ModelStateMembers::default()));
        };
        decode_model_states(section).map(Some)
    }

    fn reject_nonpart_model_states(&self) -> Result<Option<ModelStateMembers>, PackageCodecError> {
        if self.root().contains_key(SECTION) {
            return Err(PackageCodecError(format!(
                "document type {} with {SECTION}: expected a part document",
                self.manifest().document_type
            )));
        }
        Ok(None)
    }

    /// Capture part members without changing unrelated sections.
    /// Example: `package.with_model_states(snapshot.model_states.as_ref())?` during save.
    pub fn with_model_states(
        &self,
        members: Option<&ModelStateMembers>,
    ) -> Result<Self, PackageCodecError> {
        if self.manifest().document_type != DOCUMENT_PART.0 && members.is_some() {
            return Err(PackageCodecError(format!(
                "document type {}, members present true: expected model-state members only for part documents",
                self.manifest().document_type
            )));
        }
        let Some(members) = members else {
            return self.with_absent_model_states();
        };
        members.validate().map_err(PackageCodecError)?;
        let encoded = encode_model_states(members)?;
        let mut candidate = self.clone();
        candidate.root_mut().insert(SECTION.into(), encoded);
        Ok(candidate)
    }

    fn with_absent_model_states(&self) -> Result<Self, PackageCodecError> {
        if self.root().contains_key(SECTION) {
            return Err(PackageCodecError(format!(
                "{SECTION} content None: expected retained owned part members"
            )));
        }
        Ok(self.clone())
    }
}

fn decode_model_states(
    section: &serde_yaml_ng::Value,
) -> Result<ModelStateMembers, PackageCodecError> {
    let members: ModelStateMembers = serde_yaml_ng::from_value(section.clone()).map_err(|c| {
        PackageCodecError(format!(
            "{SECTION} {section:?}: expected a model-state member recipe: {c}"
        ))
    })?;
    members.validate().map_err(PackageCodecError)?;
    Ok(members)
}

fn encode_model_states(
    members: &ModelStateMembers,
) -> Result<serde_yaml_ng::Value, PackageCodecError> {
    serde_yaml_ng::to_value(members).map_err(|cause| {
        PackageCodecError(format!(
            "members {members:?}: expected serializable native content: {cause}"
        ))
    })
}
#[cfg(test)]
#[path = "model_states_tests.rs"]
mod tests;
