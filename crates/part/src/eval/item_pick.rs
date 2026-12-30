// SPDX-License-Identifier: GPL-2.0-only
//! Which item of the part the user clicked, in the text that the feature panels read (#4308).
//!
//! The kind of the selector decides what a click can find. The result is always something that the
//! window draws at the cursor; a click beside the model finds nothing.

use super::{
    default_part_policy,
    evaluated::{EvaluatedPart, eval_err},
    surface_pick::VisibleSpan,
    text_item::text_item,
};
use crate::{
    document::PartDocument,
    eval_source::PartEvalSnapshot,
    feature::work_point::cloud_anchor::cloud_item,
    kernel::{
        NamedSolid, SKETCH_PROJECTION_MIN_NORMAL_COSINE, body_queries::hex_key,
        sketch_prism::pick_sketch_region_index, sketch_projection,
    },
    sketch::SketchPlane,
};
use oblikovati_command_core::SelectorKind;
use oblikovati_foundation::{DomainError, ReferenceEnvelope};
use oblikovati_sketch::{DocumentSketchId, Sketch2D, SketchKernelService};
use std::cell::OnceCell;

/// The kind number of a vertex in a reference key.
const VERTEX_KEY: u32 = 3;

/// The reference of an edge, and a position on it.
type EdgeHit = (String, [f64; 3]);

/// The reference key of a vertex, and its position.
type NamedPoint = (Vec<u8>, [f64; 3]);

/// The view line through the cursor, its visible parts, and the pick radius around it.
pub(super) struct Sight<'a> {
    pub(super) part: &'a PartDocument,
    pub(super) line: [[f64; 3]; 2],
    pub(super) spans: &'a [VisibleSpan],
    aperture: [f64; 2],
    snapshot: OnceCell<PartEvalSnapshot>,
}

impl<'a> Sight<'a> {
    pub(super) const fn new(
        part: &'a PartDocument,
        line: [[f64; 3]; 2],
        spans: &'a [VisibleSpan],
        aperture: [f64; 2],
    ) -> Self {
        Self {
            part,
            line,
            spans,
            aperture,
            snapshot: OnceCell::new(),
        }
    }

    /// A copy of all sketches. The first caller makes it, because most kinds do not use it and
    /// each movement of the cursor is a pick (#4432).
    fn snapshot(&self) -> &PartEvalSnapshot {
        self.snapshot.get_or_init(|| self.part.to_eval_snapshot())
    }

    #[cfg(test)]
    pub(super) fn has_snapshot(&self) -> bool {
        self.snapshot.get().is_some()
    }

    /// The distance of a visible point from the line, when a click there selects the point.
    pub(super) fn near(&self, point: [f64; 3]) -> Option<f64> {
        let (reach, distance) = self.measure(point);
        (distance <= self.radius(reach) && self.shows(reach)).then_some(distance)
    }

    /// How far `point` is along the line, and its distance from the line.
    pub(super) fn measure(&self, point: [f64; 3]) -> (f64, f64) {
        let [origin, direction] = self.line;
        let offset: [f64; 3] = std::array::from_fn(|i| point[i] - origin[i]);
        let reach: f64 = offset.iter().zip(direction).map(|(a, b)| a * b).sum();
        let beside = std::array::from_fn::<f64, 3, _>(|i| offset[i] - direction[i] * reach);
        (reach, beside[0].hypot(beside[1]).hypot(beside[2]))
    }

    /// The pick radius in model units at `reach`; it grows with the distance in a perspective view.
    pub(super) fn radius(&self, reach: f64) -> f64 {
        self.aperture[0] + self.aperture[1] * reach.max(0.0)
    }

    pub(super) fn shows(&self, reach: f64) -> bool {
        let mut spans = self.spans.iter();
        spans.any(|([enter, leave], _)| (*enter..=*leave).contains(&reach))
    }
}

/// A visible sketch with its solved geometry and its plane.
struct SeenSketch<'a> {
    id: DocumentSketchId,
    geometry: &'a Sketch2D,
    plane: SketchPlane,
    /// Where the view line meets the plane, and how far that is along the line.
    at: [f64; 2],
    reach: f64,
}

impl EvaluatedPart {
    /// The item of `kind` under a view line, as panel text such as `face:<key>`, `body/0`,
    /// `sketch:2/profile/1`, or `x,y,z`. `line` and `spans` are as in [`Self::pick_surface`];
    /// `aperture` is the pick radius at the start of the line and its growth per unit of length.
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
    /// let face = evaluated.pick_item(&part, SelectorKind::Face, line, &all, [0.1, 0.0]);
    /// assert_eq!(face.unwrap(), None);
    /// ```
    pub fn pick_item(
        &self,
        part: &PartDocument,
        kind: SelectorKind,
        line: [[f64; 3]; 2],
        spans: &[([f64; 2], bool)],
        aperture: [f64; 2],
    ) -> Result<Option<String>, DomainError> {
        self.item_in_sight(&Sight::new(part, line, spans, aperture), kind)
    }

    pub(super) fn item_in_sight(
        &self,
        sight: &Sight<'_>,
        kind: SelectorKind,
    ) -> Result<Option<String>, DomainError> {
        match kind {
            SelectorKind::Face => self.face_item(sight),
            SelectorKind::WorkPlane => self.plane_item(sight),
            SelectorKind::Body => self.body_item(sight),
            SelectorKind::AnyEntity => self.any_item(sight),
            SelectorKind::Boundary => self.boundary_item(sight),
            SelectorKind::Edge => Ok(self.edge_hit(sight)?.map(|(edge, _)| edge)),
            _ => self.pick_secondary_item(sight, kind),
        }
    }

    fn pick_secondary_item(
        &self,
        sight: &Sight<'_>,
        kind: SelectorKind,
    ) -> Result<Option<String>, DomainError> {
        match kind {
            // Only the panel knows the occurrences of a pattern that is not accepted.
            SelectorKind::Occurrence => Err(eval_err("pick_item occurrence", "a pattern panel")),
            SelectorKind::Vertex => self.point_item(sight),
            SelectorKind::Profile => self.profile_item(sight),
            SelectorKind::SketchEntity => Ok(self.curve_item(sight, false)),
            SelectorKind::Axis => {
                let axis = self.axis_item(sight);
                Ok(axis.or_else(|| self.curve_item(sight, true)))
            }
            _ => Ok(None),
        }
    }

    fn face_item(&self, sight: &Sight<'_>) -> Result<Option<String>, DomainError> {
        let pick = self.nearest_pick(sight.part, sight.line, sight.spans)?;
        Ok(pick.map(|pick| format!("face:{}", hex_key(&pick.hit.face_key))))
    }

    pub(super) fn planar_face_item(
        &self,
        sight: &Sight<'_>,
    ) -> Result<Option<String>, DomainError> {
        let pick = self.nearest_pick(sight.part, sight.line, sight.spans)?;
        let is_plane = |key: &[u8]| {
            let mut bodies = self.evaluation().ordered_bodies();
            bodies.any(|body| {
                body.face_plane(self.scope(), self.document_guid(), key)
                    .is_ok()
            })
        };
        let pick = pick.filter(|pick| is_plane(&pick.hit.face_key));
        Ok(pick.map(|pick| format!("face:{}", hex_key(&pick.hit.face_key))))
    }

    /// The smallest item under the cursor: a sketch curve, then an edge, then a face.
    fn any_item(&self, sight: &Sight<'_>) -> Result<Option<String>, DomainError> {
        if let Some(curve) = self.curve_item(sight, false) {
            return Ok(Some(curve));
        }
        match self.edge_hit(sight)? {
            Some((edge, _)) => Ok(Some(edge)),
            None => self.plane_item(sight),
        }
    }

    /// The smallest boundary under the cursor: a point, then a plane, then a curved face.
    fn boundary_item(&self, sight: &Sight<'_>) -> Result<Option<String>, DomainError> {
        if let Some(point) = self.point_item(sight)? {
            return Ok(Some(point));
        }
        match self.plane_item(sight)? {
            Some(plane) => Ok(Some(plane)),
            None => self.face_item(sight),
        }
    }

    fn body_item(&self, sight: &Sight<'_>) -> Result<Option<String>, DomainError> {
        let Some(pick) = self.nearest_pick(sight.part, sight.line, sight.spans)? else {
            return Ok(None);
        };
        let is_picked = |body: &NamedSolid| {
            let key = body.body_reference_key(self.scope(), self.document_guid());
            key.is_ok_and(|key| key.to_vec() == pick.body_key)
        };
        let index = self.evaluation().ordered_bodies().position(is_picked);
        Ok(index.map(|index| format!("body/{index}")))
    }

    /// The visible edge under a view line as `edge:<key>`, and the exact position on it that is
    /// nearest to the line. The arguments are as in [`Self::pick_item`].
    ///
    /// # Example
    /// ```
    /// use oblikovati_foundation::DocumentId;
    /// use oblikovati_part::{PartDocument, PartEvaluationService};
    /// let mut part = PartDocument::new(DocumentId::new(1).unwrap(), "Part1");
    /// let evaluated = PartEvaluationService::new().evaluate(&mut part).unwrap();
    /// let line = [[0.0, 0.0, 10.0], [0.0, 0.0, -1.0]];
    /// let edge = evaluated.pick_edge_item(&part, line, &[([0.0, 100.0], false)], [0.1, 0.0]);
    /// assert_eq!(edge.unwrap(), None);
    /// ```
    pub fn pick_edge_item(
        &self,
        part: &PartDocument,
        line: [[f64; 3]; 2],
        spans: &[([f64; 2], bool)],
        aperture: [f64; 2],
    ) -> Result<Option<EdgeHit>, DomainError> {
        self.edge_hit(&Sight::new(part, line, spans, aperture))
    }

    fn edge_hit(&self, sight: &Sight<'_>) -> Result<Option<EdgeHit>, DomainError> {
        let widest = self.widest_pick_radius(sight)?;
        let mut nearest: Option<(f64, EdgeHit)> = None;
        let bodies = self.evaluation().ordered_bodies();
        for body in bodies.filter(|body| self.is_shown(sight.part, body)) {
            self.collect_body_edge_hits(body, sight, widest, &mut nearest)?;
        }
        Ok(nearest.map(|(_, item)| item))
    }

    fn widest_pick_radius(&self, sight: &Sight<'_>) -> Result<f64, DomainError> {
        let reaches = self
            .vertices(sight.part)?
            .into_iter()
            .map(|at| sight.measure(at).0);
        Ok(sight.radius(reaches.fold(0.0, f64::max)))
    }

    fn collect_body_edge_hits(
        &self,
        body: &NamedSolid,
        sight: &Sight<'_>,
        widest: f64,
        nearest: &mut Option<(f64, EdgeHit)>,
    ) -> Result<(), DomainError> {
        let hits = body.edge_hits_on_ray(self.scope(), self.document_guid(), sight.line, widest);
        for hit in hits.map_err(|cause| eval_err("pick_edge", cause))? {
            let closer = nearest
                .as_ref()
                .is_none_or(|(best, _)| hit.distance < *best);
            let near = hit.distance <= sight.radius(hit.reach);
            if near && closer && self.is_seen(sight, hit.point)? {
                let edge = format!("edge:{}", hex_key(&hit.key));
                *nearest = Some((hit.distance, (edge, hit.point)));
            }
        }
        Ok(())
    }

    /// True when no surface is in front of `point`. The line goes through the point itself,
    /// because the surface beside an edge can be nearer to the eye than the edge.
    fn is_seen(&self, sight: &Sight<'_>, point: [f64; 3]) -> Result<bool, DomainError> {
        let (reach, _) = sight.measure(point);
        if !sight.shows(reach) {
            return Ok(false);
        }
        let direction = sight.line[1];
        let start = std::array::from_fn(|i| point[i] - direction[i] * reach);
        let surface = self.nearest_pick(sight.part, [start, direction], sight.spans)?;
        Ok(surface.is_none_or(|front| front.hit.distance >= reach - sight.radius(reach)))
    }

    /// A work point, or the coordinates of a vertex of a body or of a point of a visible sketch.
    fn point_item(&self, sight: &Sight<'_>) -> Result<Option<String>, DomainError> {
        if let Some(point) = self.work_point_item(sight) {
            return Ok(Some(point));
        }
        let points = self.candidate_pick_points(sight)?;
        let nearest = self.nearest_seen_point(sight, points)?;
        let point = nearest.map(crate::features::panel_input::point_text);
        // A scan has many points beside each corner of a body, thus the corner is first.
        Ok(point.or_else(|| scan_point_item(sight)))
    }

    fn candidate_pick_points(&self, sight: &Sight<'_>) -> Result<Vec<[f64; 3]>, DomainError> {
        let mut points = self.vertices(sight.part)?;
        for sketch in self.seen_sketches(sight) {
            let radius = sight.radius(sketch.reach);
            let near =
                SketchKernelService::pick_nearest_of(sketch.geometry, sketch.at, radius, false);
            points.extend(near.map(|found| in_space(sketch.plane, found.position)));
        }
        Ok(points)
    }

    fn nearest_seen_point(
        &self,
        sight: &Sight<'_>,
        points: Vec<[f64; 3]>,
    ) -> Result<Option<[f64; 3]>, DomainError> {
        let mut nearest: Option<(f64, [f64; 3])> = None;
        for point in points {
            let (reach, distance) = sight.measure(point);
            let closer = nearest.is_none_or(|(best, _)| distance < best);
            if distance <= sight.radius(reach) && closer && self.is_seen(sight, point)? {
                nearest = Some((distance, point));
            }
        }
        Ok(nearest.map(|(_, point)| point))
    }

    pub(super) fn vertices(&self, part: &PartDocument) -> Result<Vec<[f64; 3]>, DomainError> {
        let named = self.named_vertices(part)?;
        Ok(named.into_iter().map(|(_, at)| at).collect())
    }

    /// Each vertex of the visible bodies with its reference key.
    fn named_vertices(&self, part: &PartDocument) -> Result<Vec<NamedPoint>, DomainError> {
        let (scope, guid) = (self.scope(), self.document_guid());
        let failed = |cause: String| eval_err("pick_vertex", cause);
        let mut points = Vec::new();
        let bodies = self.evaluation().ordered_bodies();
        for body in bodies.filter(|body| self.is_shown(part, body)) {
            for key in body.subentity_reference_keys(scope, guid).map_err(failed)? {
                let envelope = ReferenceEnvelope::decode(&key);
                if envelope.map_err(|cause| failed(cause.to_string()))?.kind == VERTEX_KEY {
                    let at = body.subentity_point(scope, guid, &key).map_err(failed)?;
                    points.push((key.to_vec(), at));
                }
            }
        }
        Ok(points)
    }

    /// The key of the visible vertex of a body that is nearest to a view line, and its position.
    /// The arguments are as in [`Self::pick_item`].
    ///
    /// # Example
    /// ```
    /// use oblikovati_foundation::DocumentId;
    /// use oblikovati_part::{PartDocument, PartEvaluationService};
    /// let mut part = PartDocument::new(DocumentId::new(1).unwrap(), "Part1");
    /// let evaluated = PartEvaluationService::new().evaluate(&mut part).unwrap();
    /// let line = [[0.0, 0.0, 10.0], [0.0, 0.0, -1.0]];
    /// let vertex = evaluated.pick_vertex(&part, line, &[([0.0, 100.0], false)], [0.1, 0.0]);
    /// assert_eq!(vertex.unwrap(), None);
    /// ```
    pub fn pick_vertex(
        &self,
        part: &PartDocument,
        line: [[f64; 3]; 2],
        spans: &[([f64; 2], bool)],
        aperture: [f64; 2],
    ) -> Result<Option<(String, [f64; 3])>, DomainError> {
        let sight = Sight::new(part, line, spans, aperture);
        let mut nearest: Option<(f64, NamedPoint)> = None;
        for (key, at) in self.named_vertices(part)? {
            let Some(distance) = sight.near(at) else {
                continue;
            };
            let closer = nearest.as_ref().is_none_or(|(best, _)| distance < *best);
            if closer && self.is_seen(&sight, at)? {
                nearest = Some((distance, (key, at)));
            }
        }
        Ok(nearest.map(|(_, (key, at))| (hex_key(&key), at)))
    }

    /// The closed profile or the text under the cursor of the sketch that is nearest to the eye.
    fn profile_item(&self, sight: &Sight<'_>) -> Result<Option<String>, DomainError> {
        let datums = self.evaluation().datum_evaluation();
        for sketch in self.seen_sketches(sight) {
            if let Some(hit) = profile_or_text_hit(&datums, sight, &sketch)? {
                return Ok(Some(hit));
            }
        }
        Ok(None)
    }

    fn curve_item(&self, sight: &Sight<'_>, lines_only: bool) -> Option<String> {
        self.seen_sketches(sight).into_iter().find_map(|sketch| {
            let radius = sight.radius(sketch.reach);
            let (geometry, at) = (sketch.geometry, sketch.at);
            let found = SketchKernelService::pick_nearest_of(geometry, at, radius, true)?;
            let usable = !lines_only || geometry.line(found.entity).is_ok();
            usable.then(|| format!("sketch:{}/entity/{}", sketch.id.0, found.entity.0))
        })
    }

    /// The visible planar sketches that the view line meets, the nearest first.
    fn seen_sketches<'a>(&self, sight: &'a Sight<'_>) -> Vec<SeenSketch<'a>> {
        let (snapshot, datums) = (sight.snapshot(), self.evaluation().datum_evaluation());
        let mut seen: Vec<_> = snapshot
            .sketches
            .sketches()
            .iter()
            .filter_map(|sketch| project_seen_sketch(snapshot, &datums, sight, sketch))
            .collect();
        seen.sort_by(|a, b| a.reach.total_cmp(&b.reach).then(a.id.cmp(&b.id)));
        seen
    }
}

fn scan_point_item(sight: &Sight<'_>) -> Option<String> {
    let hit = sight
        .part
        .pick_point_cloud(sight.line, sight.spans, sight.aperture);
    let (event, _) = hit?;
    let index = event.point_indices?.first().copied()?;
    Some(cloud_item(&event.point_cloud, usize::try_from(index).ok()?))
}

fn profile_or_text_hit(
    datums: &crate::feature::work_geometry::WorkGeometryEvaluation,
    sight: &Sight<'_>,
    sketch: &SeenSketch<'_>,
) -> Result<Option<String>, DomainError> {
    let snapshot = sight.snapshot();
    let Ok(solved) = snapshot.require_converged_resolved_sketch_with_datums(sketch.id, datums)
    else {
        return Ok(None);
    };
    if let Some(index) = pick_sketch_region_index(solved, default_part_policy(), sight.line)
        .map_err(|cause| eval_err("pick_profile", cause))?
    {
        return Ok(Some(format!("sketch:{}/profile/{index}", sketch.id.0)));
    }
    Ok(SketchKernelService::text_at(sketch.geometry, sketch.at)
        .map(|text| text_item(sketch.id, text)))
}

fn project_seen_sketch<'a>(
    snapshot: &'a PartEvalSnapshot,
    datums: &crate::feature::work_geometry::WorkGeometryEvaluation,
    sight: &Sight<'_>,
    sketch: &'a oblikovati_sketch::PlacedSketch,
) -> Option<SeenSketch<'a>> {
    let plane = visible_planar_sketch_plane(snapshot, datums, sketch)?;
    let [origin, dir] = sight.line;
    let cos = SKETCH_PROJECTION_MIN_NORMAL_COSINE;
    let at = sketch_projection(plane, origin, dir, cos).ok()??;
    let (reach, _) = sight.measure(in_space(plane, at));
    let (id, geometry) = (sketch.id(), sketch.geometry());
    sight.shows(reach).then_some(SeenSketch {
        id,
        geometry,
        plane,
        at,
        reach,
    })
}

fn visible_planar_sketch_plane(
    snapshot: &PartEvalSnapshot,
    datums: &crate::feature::work_geometry::WorkGeometryEvaluation,
    sketch: &oblikovati_sketch::PlacedSketch,
) -> Option<SketchPlane> {
    let planar = sketch.visible() && !sketch.is_wrapped_cylinder();
    planar
        .then(|| snapshot.resolve_sketch_plane_with_replay_datums(sketch.id(), datums))?
        .ok()
}

fn in_space(plane: SketchPlane, [x, y]: [f64; 2]) -> [f64; 3] {
    let frame = plane.recipe();
    std::array::from_fn(|i| frame.origin[i] + frame.x_axis[i] * x + frame.y_axis[i] * y)
}
