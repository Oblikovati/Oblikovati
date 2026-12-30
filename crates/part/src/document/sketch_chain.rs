// SPDX-License-Identifier: GPL-2.0-only
//! The boundary that one click on a sketch curve selects (#4432).

use super::{PartDocument, validation_err};
use crate::kernel::chain_sketch_boundary_loop;
use oblikovati_foundation::DomainError;
use oblikovati_sketch::{DocumentSketchId, SketchEntityId};

impl PartDocument {
    /// The curves that continue `item` to a closed loop, or to the end of an open chain, as panel
    /// text `sketch:<id>/entity/<n>`. The clicked curve is the first one. An item that is not a
    /// sketch curve, and a chord inside a loop, give only themselves.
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

    /// As [`Self::sketch_curve_chain`], for a curve of a known sketch.
    pub(crate) fn curves_in_chain(
        &self,
        sketch: DocumentSketchId,
        curve: SketchEntityId,
    ) -> Result<Vec<SketchEntityId>, DomainError> {
        let placed = self.sketches().get(sketch);
        let placed = placed.map_err(|cause| validation_err("sketch curve chain", cause))?;
        let chain = chain_sketch_boundary_loop(placed.geometry(), curve);
        Ok(match chain.is_empty() {
            true => vec![curve],
            false => chain,
        })
    }
}

fn sketch_curve(item: &str) -> Option<(DocumentSketchId, SketchEntityId)> {
    let (sketch, curve) = item.strip_prefix("sketch:")?.split_once("/entity/")?;
    let (sketch, curve) = (sketch.parse().ok()?, curve.parse().ok()?);
    Some((DocumentSketchId(sketch), SketchEntityId(curve)))
}
