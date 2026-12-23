// SPDX-License-Identifier: GPL-2.0-only
//! What a click gives to a field of a 3D sketch tool (#4308).

use super::{
    evaluated::{EvaluatedPart, eval_err},
    item_pick::Sight,
};
use crate::document::PartDocument;
use oblikovati_command_core::SelectorKind;
use oblikovati_foundation::DomainError;

/// The reference of an item, and the position where the click found it.
type SpatialItem = (String, [f64; 3]);

impl EvaluatedPart {
    /// The item at the cursor for a 3D sketch tool: `entity:<id>` for a curve of the edited 3D
    /// sketch, else a reference such as `edge:<key>`, `origin/axis/x`, or `point:<id>`. The other
    /// arguments are as in [`Self::pick_item`].
    ///
    /// # Example
    /// ```
    /// use oblikovati_command_core::SelectorKind;
    /// use oblikovati_foundation::DocumentId;
    /// use oblikovati_part::{PartDocument, PartEvaluationService};
    /// let mut part = PartDocument::new(DocumentId::new(1).unwrap(), "Part1");
    /// let evaluated = PartEvaluationService::new().evaluate(&mut part).unwrap();
    /// let line = [[0.0, 0.0, 10.0], [0.0, 0.0, -1.0]];
    /// let all = [([0.0, 100.0], false)];
    /// let kind = SelectorKind::SketchEntity;
    /// let curve = evaluated.pick_spatial_item(&part, kind, line, &all, [0.1, 0.0]);
    /// assert_eq!(curve.unwrap(), None);
    /// ```
    pub fn pick_spatial_item(
        &self,
        part: &PartDocument,
        kind: SelectorKind,
        line: [[f64; 3]; 2],
        spans: &[([f64; 2], bool)],
        aperture: [f64; 2],
    ) -> Result<Option<SpatialItem>, DomainError> {
        let sight = Sight::new(part, line, spans, aperture);
        let sketches = part.sketches();
        let own = match kind {
            SelectorKind::SketchEntity => {
                let curve = sketches.spatial_curve_at(line, |at| sight.near(at));
                return Ok(curve.map(|(id, at)| (format!("entity:{id}"), at)));
            }
            SelectorKind::Vertex => sketches.spatial_point_at(|at| sight.near(at)),
            _ => None,
        };
        if let Some((id, at)) = own {
            return Ok(Some((format!("point:{id}"), at)));
        }
        for kind in model_kinds(kind) {
            if let Some(item) = self.pick_item(part, *kind, line, spans, aperture)? {
                return self.with_position(part, item).map(Some);
            }
        }
        Ok(None)
    }

    /// A 3D sketch takes a straight edge only, because it has no exact copy of a curved one.
    fn with_position(&self, part: &PartDocument, item: String) -> Result<SpatialItem, DomainError> {
        let outline = self.item_outline(part, &item)?;
        if item.starts_with("edge:") && outline.len() != 1 {
            return Err(eval_err("selected edge", "a straight edge"));
        }
        let first = outline.first();
        let at = first.ok_or_else(|| eval_err(format!("item {item:?}"), "a border"))?[0];
        Ok((item, at))
    }
}

/// The kinds of model items that one field takes, the smallest item first.
const fn model_kinds(kind: SelectorKind) -> &'static [SelectorKind] {
    use SelectorKind::{Axis, Edge, Face, Vertex, WorkPlane};
    match kind {
        // An edge can lie in front of an axis, but an axis is drawn also through the model.
        Edge => &[Vertex, Edge, Axis],
        Axis => &[Axis, Edge, WorkPlane],
        WorkPlane => &[WorkPlane, Face],
        Face => &[Face],
        _ => &[Vertex],
    }
}
