// SPDX-License-Identifier: GPL-2.0-only
//! The names of the parts of a freeform body (#4405).
//!
//! The body of a form was not always the smooth surface of its cage. A face with the same number
//! was then at another place. Thus the two bodies have different names, and a reference to the old
//! body finds nothing.
use super::{
    CurveEditRecipe, SurfacingFeatureDefinition, SurfacingFeatureRecipe, SurfacingGeometryRef,
    inputs_face_key::producer_of_key, inputs_resolve::feature_prefix_slice, side_outputs::has_tag,
};
use crate::{
    feature::{AuthoredFeature, FeatureId, work_geometry::WorkGeometryDefinition},
    history::DocumentSnapshot,
    kernel::body_queries::hex_key,
};

/// The name of a freeform body in reference keys. Saved files contain it, thus it must not change.
/// A body with other numbers of its faces needs another name.
pub(crate) const FORM_TAG: &str = "freeform-limit";

/// The key of a reference that had only the number of a part of the old body.
pub(crate) const REPLACED_NAME: &str = "replaced-freeform";

type Record = AuthoredFeature<WorkGeometryDefinition>;

impl SurfacingGeometryRef {
    /// The key of the edge, the face, or the body.
    pub(super) fn model_key(&self) -> Option<&str> {
        match self {
            Self::ModelEdge { reference_key, .. } | Self::SurfaceBody { reference_key, .. } => {
                reference_key.as_deref()
            }
            Self::SketchCurve { .. } | Self::WorkPlane { .. } => None,
        }
    }

    fn set_model_key(&mut self, key: &str) {
        if let Self::ModelEdge { reference_key, .. } | Self::SurfaceBody { reference_key, .. } =
            self
        {
            *reference_key = Some(key.into());
        }
    }

    /// Whether this is an edge, a face, or a body of the feature.
    fn is_source(&self, (id, name): (FeatureId, &str)) -> bool {
        let Some(source) = self.body_feature_name() else {
            return false;
        };
        self.bound_feature_id()
            .map_or(source == name, |bound| bound == id)
    }

    /// Whether `record` is a form, and this reference has a name of its old body.
    fn has_old_name(&self, record: &Record) -> bool {
        let is_form = matches!(record.definition(), WorkGeometryDefinition::Freeform(_));
        let is_source = is_form && self.is_source((record.id(), record.name()));
        let Some(key) = self.model_key().filter(|_| is_source) else {
            return false;
        };
        // A later edit of the form can own the key.
        let is_of_edit = producer_of_key(key).is_some_and(|made_by| made_by != record.id());
        !is_of_edit && !has_tag(key, FORM_TAG)
    }

    /// Refuse a reference whose number has no meaning in the present cage of the form.
    pub(super) fn require_present_cage(&self) -> Result<(), String> {
        match self.model_key() {
            Some(REPLACED_NAME) => {
                let form = self.body_feature_name().unwrap_or_default();
                Err(old_form_cause(&format!("{form:?}"), REPLACED_NAME))
            }
            _ => Ok(()),
        }
    }
}

impl SurfacingFeatureDefinition {
    /// Refuse a feature that reads the old body of a form. A feature that reads only the cage of
    /// the form can have the key of the old body, because the cage keeps its numbers.
    ///
    /// # Example
    /// ```ignore
    /// definition.require_present_forms(&snapshot, feature)?;
    /// ```
    pub(crate) fn require_present_forms(
        &self,
        snapshot: &DocumentSnapshot,
        before: FeatureId,
    ) -> Result<(), String> {
        let reads_cage = self
            .curve_edit_recipe()
            .is_some_and(|recipe| recipe.reads_cage());
        for reference in self.references() {
            reference.require_present_cage()?;
            let mut earlier = feature_prefix_slice(snapshot, Some(before)).iter();
            let form = earlier.find(|record| !reads_cage && reference.has_old_name(record));
            if let Some(form) = form {
                let key = reference.model_key().unwrap_or_default();
                return Err(old_form_cause(&format!("{:?}", form.name()), key));
            }
        }
        Ok(())
    }
}

impl SurfacingFeatureRecipe {
    /// Give an old name to the references to the form that have only a number. A feature that reads
    /// the cage uses its numbers, thus it gets the name when `has_other_numbers`.
    ///
    /// # Example
    /// ```ignore
    /// recipe.name_old_form((form.id, &form.name), true);
    /// ```
    pub(crate) fn name_old_form(&mut self, form: (FeatureId, &str), has_other_numbers: bool) {
        let recipe = self.curve_edit_recipe.as_ref();
        let reads_cage = recipe.is_some_and(CurveEditRecipe::reads_cage);
        for reference in self.references_mut() {
            let has_number = match reads_cage {
                true => has_other_numbers,
                false => reference.model_key().is_none(),
            };
            if has_number && reference.is_source(form) {
                reference.set_model_key(REPLACED_NAME);
            }
        }
    }

    fn references_mut(&mut self) -> impl Iterator<Item = &mut SurfacingGeometryRef> {
        let refs = &mut self.input_refs;
        let boundary = self.boundary_options.iter_mut();
        let boundary = boundary.flat_map(|options| {
            let masters = options.constraints.iter_mut();
            let masters = masters.filter_map(|side| side.master_ref.as_mut());
            let sides = options.side_curve_refs.iter_mut();
            let sides = sides.map(|side| &mut side.curve_ref);
            masters.chain(&mut options.guide_rail_refs).chain(sides)
        });
        let inputs = refs.sketch_curve_refs.iter_mut().chain(&mut refs.body_refs);
        inputs.chain(&mut refs.face_refs).chain(boundary)
    }
}

/// Why a reference to the old shape of `form` finds nothing.
///
/// # Example
/// `let cause = old_form_cause("Form1", key);`
pub(crate) fn old_form_cause(form: &str, key: &str) -> String {
    format!(
        "{form} has a new shape, and {key:?} is a name from its old shape: expected a face, an \
         edge, or a body of the new shape"
    )
}

/// Whether `present` is the key of a freeform body, and `key` is a name of its old shape.
///
/// # Example
/// `let is_old = is_old_form_name(&body_key, face_key);`
pub(crate) fn is_old_form_name(present: &[u8], key: &[u8]) -> bool {
    let [present, key] = [present, key].map(hex_key);
    has_tag(&present, FORM_TAG)
        && !has_tag(&key, FORM_TAG)
        && producer_of_key(&present) == producer_of_key(&key)
}

#[cfg(test)]
#[path = "form_names_tests.rs"]
mod tests;
