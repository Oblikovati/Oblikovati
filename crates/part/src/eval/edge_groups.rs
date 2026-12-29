// SPDX-License-Identifier: GPL-2.0-only
//! The edges that one click selects for a fillet or a chamfer: a loop of a face, the edges of a
//! feature, all edges of a solid, or the chain of edges that continue smoothly (#4432).

use super::evaluated::{EvaluatedPart, eval_err};
use crate::{
    feature::fillet::reference_identity,
    features::wire_helpers::dto::decode_wire_ref,
    kernel::{NamedSolid, body_queries::hex_key},
};
use oblikovati_foundation::DomainError;
use std::collections::BTreeSet;

/// The kind number of a face in a reference key.
const FACE_KEY: u32 = 1;
/// The size of a chord that is exact enough to find the loop beside a click.
const LOOP_DEFLECTION_CM: f64 = 0.01; // tol:display distance from a click to a loop

type Keys = Vec<Vec<u8>>;

impl EvaluatedPart {
    /// The edges that `rule` selects from `items`, as panel text `edge:<key>`.
    ///
    /// "Chain" takes edges and adds the edges that continue them smoothly. "Loop", "Feature", and
    /// "Solid" take faces; "Loop" gives the loop that is nearest to `at`.
    ///
    /// # Example
    /// ```
    /// use oblikovati_foundation::DocumentId;
    /// use oblikovati_part::{PartDocument, PartEvaluationService};
    /// let mut part = PartDocument::new(DocumentId::new(1).unwrap(), "Part1");
    /// let evaluated = PartEvaluationService::new().evaluate(&mut part).unwrap();
    /// let group = evaluated.edge_group(&["face:00".into()], "Solid", [0.0; 3]);
    /// assert!(group.is_err(), "the part has no face");
    /// ```
    pub fn edge_group(
        &self,
        items: &[String],
        rule: &str,
        at: [f64; 3],
    ) -> Result<Vec<String>, DomainError> {
        let mut unique = BTreeSet::new();
        for item in items {
            let (_, text) = item.split_once(':').unwrap_or(("", item));
            let key = decode_wire_ref(text, "edge group")?;
            // The chain of an edge is also the chain of each edge in it.
            if rule != "Chain" || !unique.contains(&key) {
                let keys = self.group_keys(&key, rule, at);
                unique.extend(keys.map_err(|cause| eval_err("edge_group", cause))?);
            }
        }
        let edges = unique.iter().map(|key| format!("edge:{}", hex_key(key)));
        Ok(edges.collect())
    }

    /// The length (cm) of an edge, from its panel text.
    ///
    /// # Example
    /// ```
    /// use oblikovati_foundation::DocumentId;
    /// use oblikovati_part::{PartDocument, PartEvaluationService};
    /// let mut part = PartDocument::new(DocumentId::new(1).unwrap(), "Part1");
    /// let evaluated = PartEvaluationService::new().evaluate(&mut part).unwrap();
    /// assert!(evaluated.edge_length("edge:00").is_err(), "the part has no edge");
    /// ```
    pub fn edge_length(&self, item: &str) -> Result<f64, DomainError> {
        let (_, text) = item.split_once(':').unwrap_or(("", item));
        let key = decode_wire_ref(text, "edge length")?;
        let body = self.body_with(&key);
        let length =
            body.and_then(|body| body.edge_length(self.scope(), self.document_guid(), &key));
        length.map_err(|cause| eval_err("edge_length", cause))
    }

    fn group_keys(&self, key: &[u8], rule: &str, at: [f64; 3]) -> Result<Keys, String> {
        let (scope, guid) = (self.scope(), self.document_guid());
        let body = self.body_with(key)?;
        match rule {
            "Chain" if body.is_surface() => body.boundary_edge_chain(scope, guid, key),
            "Chain" => body.tangent_edge_chain(scope, guid, key),
            "Loop" => self.nearest_loop(body, key, at),
            "Solid" => self.edges_of(body, body.face_reference_keys(scope, guid)?),
            "Feature" => self.edges_of(body, self.faces_beside(body, key)?),
            _ => Err(format!(
                "edge selection {rule:?}: expected Chain, Loop, Feature, or Solid"
            )),
        }
    }

    fn body_with(&self, key: &[u8]) -> Result<&NamedSolid, String> {
        let (scope, guid) = (self.scope(), self.document_guid());
        for body in self.evaluation().ordered_bodies() {
            let mut own = body.face_reference_keys(scope, guid)?;
            own.extend(body.subentity_reference_keys(scope, guid)?);
            if own.iter().any(|one| one == key) {
                return Ok(body);
            }
        }
        Err(format!(
            "reference {}: expected a face or an edge of the part now",
            hex_key(key)
        ))
    }

    fn edges_of(&self, body: &NamedSolid, faces: Keys) -> Result<Keys, String> {
        let (scope, guid) = (self.scope(), self.document_guid());
        let mut edges = Vec::new();
        for face in faces {
            edges.extend(body.face_boundary_edges(scope, guid, &face)?);
        }
        Ok(edges)
    }

    /// The faces that the same feature made.
    fn faces_beside(&self, body: &NamedSolid, face: &[u8]) -> Result<Keys, String> {
        let maker = |key: &[u8]| reference_identity(key, FACE_KEY, "edge group").map(|it| it.1);
        let wanted = maker(face)?;
        let mut faces = body.face_reference_keys(self.scope(), self.document_guid())?;
        faces.retain(|key| maker(key).is_ok_and(|feature| feature == wanted));
        Ok(faces)
    }

    fn nearest_loop(&self, body: &NamedSolid, face: &[u8], at: [f64; 3]) -> Result<Keys, String> {
        let (scope, guid) = (self.scope(), self.document_guid());
        let mut nearest: Option<(f64, Keys)> = None;
        for edges in body.face_loops(scope, guid, face)? {
            let mut distance = f64::INFINITY;
            for edge in &edges {
                let chords = body.edge_display_segments(scope, guid, edge, LOOP_DEFLECTION_CM)?;
                let near = chords.iter().map(|chord| distance_to(*chord, at));
                distance = near.fold(distance, f64::min);
            }
            if nearest.as_ref().is_none_or(|(best, _)| distance < *best) {
                nearest = Some((distance, edges));
            }
        }
        let expected = || format!("face {}: expected a face with edges", hex_key(face));
        nearest.map(|(_, edges)| edges).ok_or_else(expected)
    }
}

fn distance_to([start, end]: [[f64; 3]; 2], at: [f64; 3]) -> f64 {
    use crate::vec3::{dot, norm, sub};
    let (along, offset) = (sub(end, start), sub(at, start));
    let square = dot(along, along);
    let position = match square > 0.0 {
        true => (dot(offset, along) / square).clamp(0.0, 1.0),
        false => 0.0,
    };
    norm(std::array::from_fn(|i| offset[i] - along[i] * position))
}
