// SPDX-License-Identifier: GPL-2.0-only
//! The plane of a selected item, for a view that looks at it (#4308).

use super::evaluated::{EvaluatedPart, eval_err};
use crate::{
    document::PartDocument,
    feature::ucs_member::UcsMember,
    features::panel_input::{SelectedItem, selected_item},
    kernel::NamedSolid,
    sketch::SketchPlane,
};
use oblikovati_foundation::{DatumFeatureId, DomainError};

impl EvaluatedPart {
    /// The origin and the two axes of a planar face, a work plane, or a planar sketch. `item` is
    /// a panel reference, such as `face:<key>`, `plane/4`, `origin/plane/xy`, or `sketch:2`.
    ///
    /// # Example
    /// ```
    /// use oblikovati_foundation::DocumentId;
    /// use oblikovati_part::{PartDocument, PartEvaluationService};
    /// let mut part = PartDocument::new(DocumentId::new(1).unwrap(), "Part1");
    /// let evaluated = PartEvaluationService::new().evaluate(&mut part).unwrap();
    /// let [origin, x_axis, _] = evaluated.item_axes(&part, "origin/plane/xy").unwrap();
    /// assert_eq!((origin, x_axis), ([0.0; 3], [1.0, 0.0, 0.0]));
    /// assert!(evaluated.item_axes(&part, "origin/axis/x").is_err());
    /// ```
    pub fn item_axes(&self, part: &PartDocument, item: &str) -> Result<[[f64; 3]; 3], DomainError> {
        if let Some(plane) = self.datum_frame(item)? {
            return Ok(axes_of(plane));
        }
        match selected_item(part, self, item)? {
            SelectedItem::Sketch(sketch) => self
                .sketch_axes(part, sketch)
                .map_err(|cause| eval_err("item_axes", cause)),
            SelectedItem::Face(key) => self.face_axes(item, &key),
            _ => Err(no_plane(item)),
        }
    }

    fn datum_frame(&self, item: &str) -> Result<Option<SketchPlane>, DomainError> {
        let origin = match item {
            "origin/plane/xy" => Some(SketchPlane::xy()),
            "origin/plane/xz" => Some(SketchPlane::xz()),
            "origin/plane/yz" => Some(SketchPlane::yz()),
            _ => None,
        };
        let number = item.strip_prefix("plane/").and_then(|id| id.parse().ok());
        match (origin, number) {
            (Some(plane), _) => Ok(Some(plane)),
            (None, Some(id)) => self.datum_plane(DatumFeatureId(id)).map(Some),
            (None, None) => self.ucs_frame(item),
        }
    }

    /// The frame of `ucs/7/plane/xy`; `None` when the item is no plane of a coordinate system.
    fn ucs_frame(&self, item: &str) -> Result<Option<SketchPlane>, DomainError> {
        let parts = item.strip_prefix("ucs/").and_then(|it| it.split_once('/'));
        let Some((Ok(id), Some(UcsMember::Plane(plane)))) =
            parts.map(|(id, name)| (id.parse(), UcsMember::parse(name)))
        else {
            return Ok(None);
        };
        let frame = self.datum_ucs(DatumFeatureId(id))?.plane(plane);
        frame
            .map(Some)
            .map_err(|cause| eval_err("item_axes", cause))
    }

    fn face_axes(&self, item: &str, key: &[u8]) -> Result<[[f64; 3]; 3], DomainError> {
        let (scope, guid) = (self.scope(), self.document_guid());
        let plane = |body: &NamedSolid| body.face_plane(scope, guid, key).ok();
        let found = self.evaluation().ordered_bodies().find_map(plane);
        found.map(axes_of).ok_or_else(|| no_plane(item))
    }
}

fn axes_of(plane: SketchPlane) -> [[f64; 3]; 3] {
    let recipe = plane.recipe();
    [recipe.origin, recipe.x_axis, recipe.y_axis]
}

fn no_plane(item: &str) -> DomainError {
    let expected = "expected a flat face, a work plane, or a sketch";
    eval_err("item_axes", format!("item {item:?}: {expected}"))
}
