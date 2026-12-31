// SPDX-License-Identifier: GPL-2.0-only
//! A flat curve keeps its place when the plane that it uses goes away (#4405).
use super::{
    CurveEditRecipe, SurfacingFeatureDefinition, SurfacingFeatureRecipe, SurfacingGeometryRef,
    resolve_work_plane_ref,
};
use crate::{
    eval_source::PartEvalSource,
    feature::{FeatureId, FeatureReadKey},
};
use std::sync::Arc;

impl SurfacingFeatureDefinition {
    /// The same flat curve with the current place of `plane` in its recipe, and without the
    /// reference to it. `None` for a feature that needs `plane` for something else.
    ///
    /// # Example
    /// `let kept = definition.with_stored_plane(&snapshot, plane)?;`
    pub(crate) fn with_stored_plane<S: PartEvalSource + ?Sized>(
        &self,
        snapshot: &S,
        plane: FeatureId,
    ) -> Result<Option<Self>, String> {
        let mut recipe = self.recipe();
        if !store_plane(snapshot, &mut recipe, plane)? {
            return Ok(None);
        }
        let kept = Self {
            recipe: Arc::new(recipe),
        };
        let still_reads = kept
            .reads()
            .keys()
            .contains(&FeatureReadKey::Feature(plane));
        Ok((!still_reads).then_some(kept))
    }
}

fn place_of(plane: FeatureId, faces: &[SurfacingGeometryRef]) -> Option<usize> {
    let mut faces = faces.iter();
    faces.position(|face| face.bound_feature_id() == Some(plane))
}

/// Replace the reference to `plane` with its place. `false` when the recipe has no such plane.
fn store_plane<S: PartEvalSource + ?Sized>(
    snapshot: &S,
    recipe: &mut SurfacingFeatureRecipe,
    plane: FeatureId,
) -> Result<bool, String> {
    let Some(at) = place_of(plane, &recipe.input_refs.face_refs) else {
        return Ok(false);
    };
    let Some(CurveEditRecipe::Planarize {
        plane_origin,
        plane_normal,
        ..
    }) = &mut recipe.curve_edit_recipe
    else {
        return Ok(false);
    };
    let place = resolve_work_plane_ref(snapshot, &recipe.input_refs.face_refs.remove(at))?;
    (*plane_origin, *plane_normal) = (Some(place.0), Some(place.1));
    Ok(true)
}
