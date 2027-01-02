// SPDX-License-Identifier: GPL-2.0-only
//! The plane of a selected item, for a view that looks at it (#4308).

use super::evaluated::{EvaluatedPart, eval_err};
use crate::{
    document::PartDocument,
    feature::ucs_member::UcsMember,
    features::{
        listed_work_planes,
        panel_input::{SelectedItem, selected_item},
        wire_helpers::wire_err,
    },
    kernel::NamedSolid,
    sketch::SketchPlane,
};
use oblikovati_api::wire::ConstructionPlaneState;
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

    /// The name and the axes of the work plane `reference`, such as `plane/4` or
    /// `origin/plane/xy`. A face and a sketch are refused, because they are no work planes.
    ///
    /// # Example
    /// ```
    /// use oblikovati_foundation::DocumentId;
    /// use oblikovati_part::{PartDocument, PartEvaluationService};
    /// let mut part = PartDocument::new(DocumentId::new(1).unwrap(), "Part1");
    /// let evaluated = PartEvaluationService::new().evaluate(&mut part).unwrap();
    /// let plane = evaluated.work_plane_state(&part, "origin/plane/xy").unwrap();
    /// assert_eq!(plane.x_axis, [1.0, 0.0, 0.0]);
    /// assert!(evaluated.work_plane_state(&part, "sketch:1").is_err());
    /// ```
    pub fn work_plane_state(
        &self,
        part: &PartDocument,
        reference: &str,
    ) -> Result<ConstructionPlaneState, DomainError> {
        let expected = "a work plane, such as \"plane/4\"";
        let refused = || wire_err(format!("work plane {reference:?}"), expected);
        let plane = self.datum_frame(reference)?.ok_or_else(refused)?;
        let [origin, x_axis, y_axis] = axes_of(plane);
        let planes = listed_work_planes(part, self)?.planes.unwrap_or_default();
        let listed = planes.into_iter().find(|it| it.ref_ == reference);
        Ok(ConstructionPlaneState {
            work_plane_ref: reference.to_owned(),
            // The list has no planes of the coordinate systems.
            name: listed.map_or_else(|| reference.to_owned(), |it| it.name),
            origin,
            x_axis,
            y_axis,
        })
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
