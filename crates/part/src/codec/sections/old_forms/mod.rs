// SPDX-License-Identifier: GPL-2.0-only
//! Replace the forms of a file from before #4405 by forms with the present shape.
//!
//! The body of such a form was not the smooth surface of its cage, and its faces had other numbers.
//! The file gets the present version of the form here, before a feature reads it. Thus no part of
//! the program knows the old shape, and a saved file has only present forms.
mod body_keys;
mod cage_numbers;
mod face_counts;

use super::{DocumentPackage, PackageCodecError, RawDocumentPackage, Value};
use crate::{
    document::OpenedFileNote,
    feature::{
        FeatureId,
        freeform::{FORM_VERSION, FreeformDefinition, FreeformRecipe, OLD_FORM_VERSION},
        work_plane::{PartFeatureProgramRecipe, WorkPlaneDefinitionRecipe},
    },
};
use cage_numbers::CageNumbers;
use face_counts::raise_face_counts;
use std::collections::BTreeSet;

/// A file that has only present forms, and a note for each old form.
pub(crate) struct PresentForms {
    pub(crate) package: RawDocumentPackage,
    pub(crate) notes: Vec<OpenedFileNote>,
}

struct OldForm {
    id: FeatureId,
    name: String,
    numbers: CageNumbers,
}

/// The file with present forms, or nothing when it has no old form.
///
/// # Example
/// ```ignore
/// let present = present_forms(&package)?;
/// ```
pub(crate) fn present_forms(
    package: &RawDocumentPackage,
) -> Result<Option<PresentForms>, PackageCodecError> {
    if !has_old_form(package) {
        return Ok(None);
    }
    let mut part = DocumentPackage::from_raw(package.clone());
    let mut old = Vec::new();
    part = part.with_changed_program(|program| {
        old = replace_forms(program)?;
        name_references(program, &old);
        Ok(())
    })?;
    let mut package = with_moved_cages(part, &old)?;
    let forms: BTreeSet<u64> = old.iter().map(|form| form.id.0).collect();
    body_keys::rename_bodies(package.root_mut(), &forms);
    let names = old.into_iter().map(|form| form.name);
    let notes = names.map(OpenedFileNote::replaced_form).collect();
    Ok(Some(PresentForms { package, notes }))
}

/// Put the changes of the user at the same places of the present cages.
fn with_moved_cages(
    part: DocumentPackage,
    old: &[OldForm],
) -> Result<RawDocumentPackage, PackageCodecError> {
    let mut cages = part.restore_freeform_cages()?;
    for form in old {
        if let Some(edits) = cages.get_mut(&form.id.0) {
            *edits = form.numbers.moved(edits);
        }
    }
    Ok(part.with_freeform_cages(&cages)?.raw)
}

/// Most files have no old form, thus this does not decode the features.
fn has_old_form(package: &RawDocumentPackage) -> bool {
    let program = package.root().get("model").and_then(|model| {
        let recipe = model.get("workPlanes")?.get("recipe")?;
        recipe.get("features")?.as_sequence()
    });
    program.into_iter().flatten().any(|feature| {
        let definition = feature
            .get("definition")
            .and_then(|it| it.get("definition"));
        matches!(definition, Some(Value::Tagged(form)) if form.tag == "Freeform"
            && form.value.get("version").and_then(Value::as_u64) == Some(OLD_FORM_VERSION.into()))
    })
}

fn replace_forms(program: &mut PartFeatureProgramRecipe) -> Result<Vec<OldForm>, String> {
    let mut old = Vec::new();
    for feature in &mut program.features {
        let WorkPlaneDefinitionRecipe::Freeform(form) = &mut feature.definition.definition else {
            continue;
        };
        if form.version == OLD_FORM_VERSION {
            old.push(OldForm {
                id: feature.id,
                name: feature.name.clone(),
                numbers: replace_form(form)
                    .map_err(|cause| format!("form {:?}: {cause}", feature.name))?,
            });
        }
    }
    Ok(old)
}

fn replace_form(form: &mut FreeformRecipe) -> Result<CageNumbers, String> {
    form.version = FORM_VERSION;
    form.primitives.iter_mut().for_each(raise_face_counts);
    CageNumbers::of(&FreeformDefinition::from_recipe(form.clone())?)
}

fn name_references(program: &mut PartFeatureProgramRecipe, old: &[OldForm]) {
    for feature in &mut program.features {
        let WorkPlaneDefinitionRecipe::Surfacing(reader) = &mut feature.definition.definition
        else {
            continue;
        };
        for form in old {
            reader.name_old_form((form.id, &form.name), form.numbers.has_changed());
        }
    }
}

#[cfg(test)]
#[path = "old_forms_tests.rs"]
mod tests;
