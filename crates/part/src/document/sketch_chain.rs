// SPDX-License-Identifier: GPL-2.0-only
//! The boundary that one click on a sketch curve selects (#4432).

use super::{PartDocument, validation_err};
use crate::{
    feature::{surfacing_feature::sketch2d_curves, work_point::SketchCurveRef},
    surfacing::NurbsCurve3D,
    tolerances::SPATIAL_CLOSURE_TOL_CM,
    vec3,
};
use oblikovati_foundation::DomainError;
use oblikovati_sketch::{
    DocumentSketchId, Sketch2D, SketchEntityId, SketchKernelService, SketchPlane,
};

impl PartDocument {
    /// The curves that continue `item` from end to end, as panel text
    /// `sketch:<id>/entity/<n>`. The clicked curve is the first one. An item that is not a sketch
    /// curve gives only itself. The rule is the one of `Sketch2D::connected_curves`.
    ///
    /// # Example
    /// ```
    /// use oblikovati_foundation::DocumentId;
    /// use oblikovati_part::PartDocument;
    /// let part = PartDocument::new(DocumentId::new(1).unwrap(), "Part1");
    /// assert_eq!(part.sketch_curve_chain("edge:00").unwrap(), ["edge:00"]);
    /// ```
    pub fn sketch_curve_chain(&self, item: &str) -> Result<Vec<String>, DomainError> {
        let Some((sketch, curve)) = sketch_curve(item) else {
            return Ok(vec![item.to_owned()]);
        };
        let chain = self.curves_in_chain(sketch, curve)?;
        let text = |curve: &SketchEntityId| format!("sketch:{}/entity/{}", sketch.0, curve.0);
        Ok(chain.iter().map(text).collect())
    }

    /// The index of the sketch and the number of the curve that the API gives to `item`, a text
    /// `sketch:<id>/entity/<n>`. Gives nothing for another item.
    ///
    /// # Example
    /// ```
    /// use oblikovati_foundation::DocumentId;
    /// use oblikovati_part::PartDocument;
    /// let part = PartDocument::new(DocumentId::new(1).unwrap(), "Part1");
    /// assert_eq!(part.sketch_curve_number("edge:00"), None);
    /// ```
    pub fn sketch_curve_number(&self, item: &str) -> Option<(i64, u64)> {
        let (sketch, curve) = sketch_curve(item)?;
        let number = SketchCurveRef { sketch, curve }.number(self.sketches())?;
        let index = self.sketches().path_index(sketch).ok()?;
        Some((index, u64::try_from(number).ok()?))
    }

    /// As [`Self::sketch_curve_chain`], for a curve of a known sketch.
    pub(crate) fn curves_in_chain(
        &self,
        sketch: DocumentSketchId,
        curve: SketchEntityId,
    ) -> Result<Vec<SketchEntityId>, DomainError> {
        let placed = self.sketches().get(sketch);
        let placed = placed.map_err(|cause| validation_err("sketch curve chain", cause))?;
        Ok(placed.geometry().connected_curves(curve))
    }

    /// Whether `item` is a sketch curve that goes from one place of a boundary to another through
    /// its area, for example the diagonal of a rectangle. Such a curve is not part of the boundary.
    ///
    /// # Example
    /// ```
    /// use oblikovati_foundation::DocumentId;
    /// use oblikovati_part::PartDocument;
    /// let part = PartDocument::new(DocumentId::new(1).unwrap(), "Part1");
    /// assert!(!part.crosses_a_boundary("edge:00"), "an edge of a body is no sketch curve");
    /// ```
    pub fn crosses_a_boundary(&self, item: &str) -> bool {
        let curve = sketch_curve(item);
        let placed = curve.and_then(|(sketch, _)| self.sketches().get(sketch).ok());
        let Some((placed, (_, curve))) = placed.zip(curve) else {
            return false;
        };
        is_chord(placed.geometry(), curve).unwrap_or(false)
    }
}

/// Two or more other curves meet each end of a chord, and its middle is in the area that stays
/// when the chord is not there. The side of an inner loop has only one curve at each end.
fn is_chord(sketch: &Sketch2D, curve: SketchEntityId) -> Option<bool> {
    let curves = sketch2d_curves(sketch, SketchPlane::xy()).ok()?;
    let (_, chord) = curves.iter().find(|(id, _)| *id == curve)?;
    let (from, to) = chord.domain();
    let others = || curves.iter().filter(|(id, _)| *id != curve);
    let meets = |end: [f64; 3]| others().filter(|(_, other)| ends_at(other, end)).count() >= 2;
    if ![from, to].iter().all(|t| meets(chord.eval(*t))) {
        return Some(false);
    }
    let [x, y, _] = chord.eval(0.5 * (from + to));
    let mut rest = sketch.clone();
    rest.set_curve_construction(&[curve], true).ok()?;
    let area = SketchKernelService::pick_profile_at(&rest, [x, y], 0.0).ok()?;
    Some(area.is_some())
}

fn ends_at(curve: &NurbsCurve3D, place: [f64; 3]) -> bool {
    let (from, to) = curve.domain();
    let near = |t: f64| vec3::dist(curve.eval(t), place) <= SPATIAL_CLOSURE_TOL_CM;
    near(from) || near(to)
}

fn sketch_curve(item: &str) -> Option<(DocumentSketchId, SketchEntityId)> {
    let (sketch, curve) = item.strip_prefix("sketch:")?.split_once("/entity/")?;
    let (sketch, curve) = (sketch.parse().ok()?, curve.parse().ok()?);
    Some((DocumentSketchId(sketch), SketchEntityId(curve)))
}

#[cfg(test)]
#[path = "sketch_chain_tests.rs"]
mod tests;
