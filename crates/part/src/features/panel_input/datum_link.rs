// SPDX-License-Identifier: GPL-2.0-only
//! The selections that a work plane, a work axis, or a work point follows (#4425).
//!
//! A datum keeps its reference (`plane/4`, `origin/axis/x`), and an entity of a body becomes
//! `face:`, `edge:`, or `vertex:` with its key.
use super::PanelInput;
use crate::{
    features::datum_refs::{edge_key_link, surface_link, vertex_key_link},
    identity::ReferenceEnvelope,
    kernel::{body_queries::hex_key, prism::AnalyticEdgeAxisKind},
    tolerances::GEOMETRIC_COINCIDENCE_TOL,
    vec3,
};
use oblikovati_command_core::{GeometryKind, ModelItem, WorkFeatureKind};
use oblikovati_foundation::DomainError;

const VERTEX_KEY: u32 = 3;
const POINT: &str = "a work point, or a vertex of a body";

fn is_datum(item: &str, kind: WorkFeatureKind) -> bool {
    ModelItem::of(item).datum_kind() == Some(kind)
}

pub(super) fn is_geometry(item: &str, kind: GeometryKind) -> bool {
    matches!(ModelItem::of(item), ModelItem::Geometry(it) if it.kind == kind)
}

/// What a panel uses as a reference point.
pub(crate) enum VertexOrPoint {
    /// The reference key of a vertex, thus the point follows the body.
    Vertex(String),
    Point([f64; 3]),
}

impl PanelInput<'_> {
    pub(crate) fn plane_links(&mut self, id: &'static str) -> Result<Vec<String>, DomainError> {
        let items = self.picks(id)?;
        let link = |item: &String| match is_datum(item, WorkFeatureKind::Plane)
            || item.starts_with("go-prism-")
        {
            true => Ok(item.clone()),
            false => self.entity_link(id, item, "face"),
        };
        items.iter().map(link).collect()
    }

    pub(crate) fn face_links(&mut self, id: &'static str) -> Result<Vec<String>, DomainError> {
        let items = self.picks(id)?;
        let link = |item: &String| self.entity_link(id, item, "face");
        items.iter().map(link).collect()
    }

    pub(crate) fn edge_links(&mut self, id: &'static str) -> Result<Vec<String>, DomainError> {
        let items = self.picks(id)?;
        let link = |item: &String| self.entity_link(id, item, "edge");
        items.iter().map(link).collect()
    }

    pub(crate) fn axis_links(&mut self, id: &'static str) -> Result<Vec<String>, DomainError> {
        let items = self.picks(id)?;
        match items
            .iter()
            .all(|item| is_datum(item, WorkFeatureKind::Axis))
        {
            true => Ok(items),
            false => Err(self.refuse(id, "work axes")),
        }
    }

    pub(crate) fn point_links(&mut self, id: &'static str) -> Result<Vec<String>, DomainError> {
        let items = self.picks(id)?;
        items.iter().map(|item| self.point_link(id, item)).collect()
    }

    /// True for a straight edge, and false for a circle or an ellipse.
    pub(crate) fn is_straight(&self, id: &str, edge: &str) -> Result<bool, DomainError> {
        match self.edge_axis_kind(id, edge)? {
            Some(kind) => Ok(kind == AnalyticEdgeAxisKind::Straight),
            None => Err(self.refuse(id, "a straight or a round edge")),
        }
    }

    /// True for a circle or an ellipse, which has a center.
    pub(crate) fn is_round(&self, id: &str, edge: &str) -> Result<bool, DomainError> {
        let kind = self.edge_axis_kind(id, edge)?;
        Ok(kind == Some(AnalyticEdgeAxisKind::CircularOrElliptical))
    }

    /// `None` for a free-form edge.
    fn edge_axis_kind(
        &self,
        id: &str,
        edge: &str,
    ) -> Result<Option<AnalyticEdgeAxisKind>, DomainError> {
        let key = edge_key_link(edge)?;
        let (scope, guid) = (self.part.scope(), self.part.document_guid());
        let bodies = self.part.evaluation().ordered_bodies();
        let mut kinds = bodies.filter_map(|body| body.edge_axis(scope, guid, key.key()).ok());
        let found = kinds.next().map(|axis| axis.map(|axis| axis.kind));
        found.ok_or_else(|| self.refuse(id, "an edge that the part has now"))
    }

    /// True for a sphere or a torus.
    pub(crate) fn has_center(&self, id: &str, face: &str) -> Result<bool, DomainError> {
        let face = surface_link(face)?.face;
        let (scope, guid) = (self.part.scope(), self.part.document_guid());
        let mut bodies = self.part.evaluation().ordered_bodies();
        let found = bodies.find_map(|body| body.has_center(scope, guid, face.key()).ok());
        found.ok_or_else(|| self.refuse(id, "a face that the part has now"))
    }

    /// An optional point: a vertex keeps its name, and other points give their coordinates.
    pub(crate) fn vertex_or_point(
        &mut self,
        id: &'static str,
    ) -> Result<Option<VertexOrPoint>, DomainError> {
        let Some(item) = self.optional_pick(id)? else {
            return Ok(None);
        };
        if is_geometry(&item, GeometryKind::Vertex) {
            let key = self.entity_key(id, &item, "vertex")?;
            return Ok(Some(VertexOrPoint::Vertex(key)));
        }
        self.point_or_nearest_vertex(id, &item).map(Some)
    }

    fn point_or_nearest_vertex(
        &mut self,
        id: &'static str,
        item: &str,
    ) -> Result<VertexOrPoint, DomainError> {
        let at = self.point(id, item)?;
        let vertex = if is_datum(item, WorkFeatureKind::Point) {
            None
        } else {
            self.vertex_at(id, at)?
        };
        Ok(vertex.map_or(VertexOrPoint::Point(at), |k| {
            VertexOrPoint::Vertex(hex_key(&k))
        }))
    }

    /// A click on a vertex gives its coordinates, and a datum needs the name of the vertex.
    fn point_link(&self, id: &str, item: &str) -> Result<String, DomainError> {
        if is_datum(item, WorkFeatureKind::Point) {
            return Ok(item.to_owned());
        }
        if is_geometry(item, GeometryKind::Vertex) {
            return self.entity_link(id, item, "vertex");
        }
        if is_geometry(item, GeometryKind::Edge) || item.contains("/edge/") {
            return self.entity_link(id, item, "edge");
        }
        let at = self.point(id, item)?;
        let vertex = self.vertex_at(id, at)?;
        let vertex = vertex.ok_or_else(|| self.refuse(id, POINT))?;
        Ok(format!("vertex:{}", hex_key(&vertex)))
    }

    fn entity_link(&self, id: &str, item: &str, kind: &str) -> Result<String, DomainError> {
        let key = self.entity_key(id, item, kind)?;
        Ok(format!("{kind}:{key}"))
    }

    /// The current place of a vertex that a field holds by its name.
    pub(super) fn vertex_place(&self, id: &str, item: &str) -> Result<[f64; 3], DomainError> {
        let key = vertex_key_link(&self.entity_link(id, item, "vertex")?)?;
        let (scope, guid) = (self.part.scope(), self.part.document_guid());
        let mut bodies = self.part.evaluation().ordered_bodies();
        let place = bodies.find_map(|body| body.subentity_point(scope, guid, key.key()).ok());
        place.ok_or_else(|| self.refuse(id, "a vertex that the part has now"))
    }

    fn vertex_at(&self, id: &str, at: [f64; 3]) -> Result<Option<Vec<u8>>, DomainError> {
        let (scope, guid) = (self.part.scope(), self.part.document_guid());
        let refuse = |cause: String| self.refuse(id, cause);
        for body in self.part.evaluation().ordered_bodies() {
            for key in body.subentity_reference_keys(scope, guid).map_err(refuse)? {
                let envelope = ReferenceEnvelope::decode(&key);
                if envelope.map_err(|cause| refuse(cause.to_string()))?.kind != VERTEX_KEY {
                    continue;
                }
                let point = body.subentity_point(scope, guid, &key).map_err(refuse)?;
                if vec3::norm(vec3::sub(point, at)) <= GEOMETRIC_COINCIDENCE_TOL {
                    return Ok(Some(key));
                }
            }
        }
        Ok(None)
    }
}
