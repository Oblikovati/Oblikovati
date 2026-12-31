// SPDX-License-Identifier: GPL-2.0-only
//! The line type, the weight, and the color that the user gave to curves of a 3D sketch (#4430).

use super::{SpatialSketch, SpatialSketchRecipe, delete_entities::curve_points};
use crate::{DocumentSketches, SketchError, sketch::SketchEntityId};
use oblikovati_api::types::SketchEntityFormat;
use std::collections::BTreeSet;

/// The format of one curve. A curve without an entry has the format of the application.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SpatialCurveFormat {
    pub curve: SketchEntityId,
    pub format: SketchEntityFormat,
}

impl SpatialSketch {
    /// The format that the user gave to the curve `id`.
    ///
    /// # Example
    /// ```
    /// use oblikovati_sketch::{DocumentSketchId, Sketch3D, SketchEntityId};
    /// let sketch = Sketch3D::new(DocumentSketchId(1), None, vec![], vec![]).unwrap();
    /// assert_eq!(sketch.curve_format(SketchEntityId(7)), None);
    /// ```
    pub fn curve_format(&self, id: SketchEntityId) -> Option<&SketchEntityFormat> {
        let mut formats = self.curve_formats().iter();
        formats.find(|it| it.curve == id).map(|it| &it.format)
    }

    pub(crate) fn curve_formats(&self) -> &[SpatialCurveFormat] {
        &self.extended.curve_formats
    }
}

impl DocumentSketches {
    /// Change the format of the curves `ids` of the edited 3D sketch. The default format removes
    /// the entry of the curve.
    ///
    /// # Example
    /// ```
    /// use oblikovati_sketch::DocumentSketches;
    /// let mut sketches = DocumentSketches::default();
    /// let refused = sketches.format_spatial_curves(&[7], |format| format.line_weight = 0.5);
    /// assert!(refused.is_err(), "no 3D sketch is open");
    /// ```
    pub fn format_spatial_curves(
        &mut self,
        ids: &[u64],
        change: impl Fn(&mut SketchEntityFormat),
    ) -> Result<(), SketchError> {
        self.change_open_spatial(&format!("curves {ids:?}"), |recipe| {
            let curves = curve_ids(recipe);
            ids.iter().try_for_each(|id| {
                let curve = SketchEntityId(*id);
                if !curves.contains(&curve) {
                    return Err(format!("curve format: expected a curve, got entity {id}"));
                }
                change_format(&mut recipe.curve_formats, curve, &change);
                Ok(())
            })
        })
    }
}

fn change_format(
    formats: &mut Vec<SpatialCurveFormat>,
    curve: SketchEntityId,
    change: &impl Fn(&mut SketchEntityFormat),
) {
    let place = formats.iter().position(|it| it.curve == curve);
    let old = place.map(|place| formats.remove(place).format);
    let mut format = old.unwrap_or_default();
    change(&mut format);
    if format != SketchEntityFormat::default() {
        formats.push(SpatialCurveFormat { curve, format });
        // The order of the edits must not change the saved file.
        formats.sort_by_key(|it| it.curve);
    }
}

fn curve_ids(recipe: &SpatialSketchRecipe) -> BTreeSet<SketchEntityId> {
    curve_points(recipe).into_iter().map(|(id, _)| id).collect()
}

/// The formats of the curves that the sketch has. Trim and Bend remove curves, and the format of
/// such a curve goes with it.
pub(super) fn formats_of_curves(recipe: &SpatialSketchRecipe) -> Vec<SpatialCurveFormat> {
    if recipe.curve_formats.is_empty() {
        return Vec::new();
    }
    let curves = curve_ids(recipe);
    let formats = recipe.curve_formats.iter();
    let formats = formats.filter(|it| curves.contains(&it.curve));
    formats.cloned().collect()
}

#[cfg(test)]
#[path = "spatial_sketch_curve_style_tests.rs"]
mod tests;
