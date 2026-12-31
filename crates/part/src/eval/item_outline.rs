// SPDX-License-Identifier: GPL-2.0-only
//! The lines that show which items a panel has in its selection (#4308).

use super::{
    datum_shapes::UCS_REFERENCE,
    default_part_policy,
    evaluated::{EvaluatedPart, eval_err},
};
use crate::{
    document::PartDocument,
    features::panel_input::{SelectedItem, selected_item},
    kernel::{NamedSolid, face_outline::border_edges, sketch_prism::sketch_region_outline},
    tolerances::DEFAULT_DISPLAY_CHORDAL_TOL_CM as DEFLECTION,
};
use oblikovati_foundation::DomainError;
use oblikovati_sketch::{DocumentSketchId, Sketch2D, SketchKernelService};

type Segments = Vec<[[f64; 3]; 2]>;
type ResolvedSketchFrame<'a> = (
    crate::sketch::SketchPlane,
    &'a crate::document_sketch::PlacedSketch,
);

/// An item that the definition of a feature stores: a point of a curve, or a plane.
fn stored_item_outline(part: &PartDocument, item: &str) -> Result<Option<Segments>, DomainError> {
    let point = part.blend_point_place(item)?;
    let point = point.map(|at| vec![[at, at]]);
    Ok(point.or_else(|| part.stored_plane_outline(item)))
}

/// The outline of an item that needs no evaluated body: a part of a form or of a sketch.
fn outline_without_body(part: &PartDocument, item: &str) -> Result<Option<Segments>, DomainError> {
    if item.starts_with("freeform/") {
        return form_part_outline(part, item).map(Some);
    }
    match spatial_item_outline(part, item)? {
        Some(lines) => Ok(Some(lines)),
        None => stored_item_outline(part, item),
    }
}

fn form_part_outline(part: &PartDocument, item: &str) -> Result<Segments, DomainError> {
    let missing = || eval_err(format!("selected item {item:?}"), "a part of a form");
    part.form_part_lines(item).ok_or_else(missing)
}

impl EvaluatedPart {
    /// The border of a selected item as line segments; a point gives one segment without length.
    /// `item` is a panel reference, such as `edge:<key>`, `body/0`, or `sketch:2/profile/1`, or
    /// `entity:<id>` for a curve of the edited 3D sketch.
    ///
    /// # Example
    /// ```
    /// use oblikovati_foundation::DocumentId;
    /// use oblikovati_part::{PartDocument, PartEvaluationService};
    /// let mut part = PartDocument::new(DocumentId::new(1).unwrap(), "Part1");
    /// let evaluated = PartEvaluationService::new().evaluate(&mut part).unwrap();
    /// assert_eq!(evaluated.item_outline(&part, "origin/plane/xy").unwrap().len(), 4);
    /// assert!(evaluated.item_outline(&part, "edge:00").is_err());
    /// ```
    pub fn item_outline(&self, part: &PartDocument, item: &str) -> Result<Segments, DomainError> {
        if let Some(shape) = self.datum_outline(part, item) {
            return Ok(shape);
        }
        if let Some(axes) = self.coordinate_system_outline(part, item) {
            return Ok(axes);
        }
        if let Some(lines) = outline_without_body(part, item)? {
            return Ok(lines);
        }
        match self.iso_curve_lines(item)? {
            Some(lines) => Ok(lines),
            None => self.selected_item_outline(part, item, selected_item(part, self, item)?),
        }
    }

    fn selected_item_outline(
        &self,
        part: &PartDocument,
        item: &str,
        selected: SelectedItem,
    ) -> Result<Segments, DomainError> {
        match selected {
            SelectedItem::Point(at) => Ok(vec![[at, at]]),
            SelectedItem::Edge(key) => self.first_of_body(item, |b| self.edge_lines(b, &key)),
            SelectedItem::Face(key) => self.first_of_body(item, |b| self.face_lines(b, &key)),
            SelectedItem::Body(key) => self.first_of_body(item, |b| self.body_lines(b, &key)),
            SelectedItem::Sketch(s) => self.sketch_lines(part, s, |it| {
                SketchKernelService::sample_curves(it, DEFLECTION)
            }),
            SelectedItem::Curve(s, c) => self.sketch_lines(part, s, |it| {
                SketchKernelService::sample_entity(it, c, DEFLECTION)
            }),
            SelectedItem::Profile(s, i) => self.profile_lines(part, s, i),
        }
    }

    /// The browser row of a work feature is `feature:7`, and a click in the view gives `axis/7`.
    fn datum_outline(&self, part: &PartDocument, item: &str) -> Option<Segments> {
        let row = item.strip_prefix("feature:");
        let names = row.map(|id| ["plane", "axis", "point"].map(|kind| format!("{kind}/{id}")));
        let is_item = |name: &String| name == item || names.iter().flatten().any(|it| it == name);
        let mut datums = self.datum_shapes(part).into_iter();
        let (_, _, shape) = datums.find(|(reference, _, _)| is_item(reference))?;
        Some(match shape.as_slice() {
            [at] => vec![[*at, *at]],
            [start, end] => vec![[*start, *end]],
            ring => (0..ring.len())
                .map(|i| [ring[i], ring[(i + 1) % ring.len()]])
                .collect(),
        })
    }

    /// The three axes of a coordinate system. Its browser row is a feature that makes no body, and
    /// the search for a body gave an error in the status bar while the row was selected (#4432).
    fn coordinate_system_outline(&self, part: &PartDocument, item: &str) -> Option<Segments> {
        let feature = item.strip_prefix("feature:")?;
        let axes = format!("{UCS_REFERENCE}{feature}/axis/");
        let shapes = self.datum_shapes(part).into_iter();
        let ends = shapes.filter(|(reference, _, _)| reference.starts_with(&axes));
        let lines: Segments = ends
            .filter_map(|(_, _, shape)| shape.try_into().ok())
            .collect();
        (!lines.is_empty()).then_some(lines)
    }

    /// A key does not tell its body, thus each body gets the question.
    fn first_of_body(
        &self,
        item: &str,
        lines: impl Fn(&NamedSolid) -> Result<Segments, String>,
    ) -> Result<Segments, DomainError> {
        let mut bodies = self.evaluation().ordered_bodies();
        let found = bodies.find_map(|body| lines(body).ok());
        found.ok_or_else(|| eval_err(format!("selected item {item:?}"), "an item of this part"))
    }

    fn edge_lines(&self, body: &NamedSolid, key: &[u8]) -> Result<Segments, String> {
        body.edge_display_segments(self.scope(), self.document_guid(), key, DEFLECTION)
    }

    fn face_lines(&self, body: &NamedSolid, key: &[u8]) -> Result<Segments, String> {
        let (scope, guid) = (self.scope(), self.document_guid());
        let border = border_edges(body.native_face(scope, guid, key)?)?;
        let mut edges = body.edge_reference_keys(scope, guid)?;
        edges.retain(|edge| {
            let shape = body.native_edge(scope, guid, edge);
            shape.is_ok_and(|shape| border.iter().any(|own| own.is_same(shape)))
        });
        self.lines_of(body, &edges)
    }

    fn body_lines(&self, body: &NamedSolid, key: &[u8]) -> Result<Segments, String> {
        let (scope, guid) = (self.scope(), self.document_guid());
        if body.body_reference_key(scope, guid)? != key {
            return Err("another body".into());
        }
        self.lines_of(body, &body.edge_reference_keys(scope, guid)?)
    }

    fn lines_of(&self, body: &NamedSolid, edges: &[Vec<u8>]) -> Result<Segments, String> {
        let mut lines = Vec::new();
        for edge in edges {
            lines.extend(self.edge_lines(body, edge)?);
        }
        Ok(lines)
    }

    /// Paths in a sketch as segments in the model.
    fn sketch_lines(
        &self,
        part: &PartDocument,
        sketch: DocumentSketchId,
        paths: impl Fn(&Sketch2D) -> Result<Vec<Vec<[f64; 2]>>, String>,
    ) -> Result<Segments, DomainError> {
        let failed = |cause: String| eval_err(format!("sketch {} curves", sketch.0), cause);
        let snapshot = part.to_eval_snapshot();
        let (plane, placed) = self.resolved_sketch_frame(&snapshot, sketch)?;
        let mut lines = Vec::new();
        for path in paths(placed.geometry()).map_err(failed)? {
            for pair in path.windows(2) {
                let a = plane.to_model(pair[0]).map_err(|e| failed(e.to_string()))?;
                let b = plane.to_model(pair[1]).map_err(|e| failed(e.to_string()))?;
                lines.push([a, b]);
            }
        }
        Ok(lines)
    }

    fn resolved_sketch_frame<'a>(
        &self,
        snapshot: &'a crate::eval_source::PartEvalSnapshot,
        sketch: DocumentSketchId,
    ) -> Result<ResolvedSketchFrame<'a>, DomainError> {
        let failed = |cause: String| eval_err(format!("sketch {} curves", sketch.0), cause);
        let datums = self.evaluation().datum_evaluation();
        let plane = snapshot
            .resolve_sketch_plane_with_replay_datums(sketch, &datums)
            .map_err(|cause| failed(cause.to_string()))?;
        let placed = snapshot
            .sketches
            .get(sketch)
            .map_err(|cause| failed(cause.to_string()))?;
        Ok((plane, placed))
    }

    fn profile_lines(
        &self,
        part: &PartDocument,
        sketch: DocumentSketchId,
        index: usize,
    ) -> Result<Segments, DomainError> {
        let subject = || format!("sketch {} profile {index}", sketch.0);
        let snapshot = part.to_eval_snapshot();
        let datums = self.evaluation().datum_evaluation();
        let solved = snapshot.require_converged_resolved_sketch_with_datums(sketch, &datums);
        let solved = solved.map_err(|cause| eval_err(subject(), cause))?;
        let lines = sketch_region_outline(solved, default_part_policy(), index, DEFLECTION);
        lines.map_err(|cause| eval_err(subject(), cause))
    }
}

/// `None` when `item` is not a 3D sketch.
fn spatial_sketch_lines(part: &PartDocument, item: &str) -> Option<Segments> {
    let id = item.strip_prefix("sketch:")?.parse().ok()?;
    let paths = part.sketches().spatial_sketch_paths(DocumentSketchId(id))?;
    let lines = paths.iter().flat_map(|path| path.array_windows().copied());
    Some(lines.collect())
}

fn spatial_item_outline(part: &PartDocument, item: &str) -> Result<Option<Segments>, DomainError> {
    if let Some(id) = item.strip_prefix("entity:") {
        return spatial_curve_lines(part, id).map(Some);
    }
    if let Some(id) = item.strip_prefix("point:") {
        return spatial_point_cross(part, id).map(Some);
    }
    Ok(spatial_sketch_lines(part, item))
}

fn spatial_curve_lines(part: &PartDocument, id: &str) -> Result<Segments, DomainError> {
    let number = id.parse().ok();
    let path = number.and_then(|id| part.sketches().spatial_curve_path(id));
    let path = path.ok_or_else(|| {
        eval_err(
            format!("item \"entity:{id}\""),
            "a curve of the edited 3D sketch",
        )
    })?;
    Ok(path.array_windows().copied().collect())
}

/// The overlay draws a line without length as a small cross.
fn spatial_point_cross(part: &PartDocument, id: &str) -> Result<Segments, DomainError> {
    let sketches = part.sketches().spatial_sketches().iter();
    let mut points = sketches.flat_map(|sketch| sketch.points());
    let point = points.find(|point| point.id.0.to_string() == id);
    let expected = "a point of a 3D sketch";
    let point = point.ok_or_else(|| eval_err(format!("item \"point:{id}\""), expected))?;
    Ok(vec![[point.position; 2]])
}
