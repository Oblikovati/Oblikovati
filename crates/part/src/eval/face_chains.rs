// SPDX-License-Identifier: GPL-2.0-only
//! The faces that one click selects when a panel follows the faces beside it (#4432).

use super::evaluated::{EvaluatedPart, eval_err};
use crate::kernel::{FaceChain, FaceGraph, NamedSolid, body_queries::hex_key};
use oblikovati_foundation::DomainError;
use std::collections::BTreeSet;

type Keys = Vec<Vec<u8>>;

impl EvaluatedPart {
    /// The faces, and all faces that continue them smoothly and are planar or curved as they are.
    ///
    /// The list starts with the first face; the faces that are closest to it come next.
    ///
    /// # Example
    /// ```
    /// use oblikovati_foundation::DocumentId;
    /// use oblikovati_part::{PartDocument, PartEvaluationService};
    /// let mut part = PartDocument::new(DocumentId::new(1).unwrap(), "Part1");
    /// let evaluated = PartEvaluationService::new().evaluate(&mut part).unwrap();
    /// assert!(evaluated.tangent_face_chain(&[vec![0]]).is_err(), "the part has no face");
    /// ```
    pub fn tangent_face_chain(&self, faces: &[Vec<u8>]) -> Result<Keys, DomainError> {
        self.face_chain(faces, FaceChain::TangentSameClass)
    }

    /// The faces that a shell removes with these ones: a planar face stays alone, and a curved
    /// face brings all faces that continue it smoothly.
    ///
    /// # Example
    /// ```
    /// use oblikovati_foundation::DocumentId;
    /// use oblikovati_part::{PartDocument, PartEvaluationService};
    /// let mut part = PartDocument::new(DocumentId::new(1).unwrap(), "Part1");
    /// let evaluated = PartEvaluationService::new().evaluate(&mut part).unwrap();
    /// assert!(evaluated.shell_face_chain(&[]).unwrap().is_empty());
    /// ```
    pub fn shell_face_chain(&self, faces: &[Vec<u8>]) -> Result<Keys, DomainError> {
        self.face_chain(faces, FaceChain::ShellTangent)
    }

    /// The faces, and all faces that a path through common edges can reach.
    ///
    /// # Example
    /// ```
    /// use oblikovati_foundation::DocumentId;
    /// use oblikovati_part::{PartDocument, PartEvaluationService};
    /// let mut part = PartDocument::new(DocumentId::new(1).unwrap(), "Part1");
    /// let evaluated = PartEvaluationService::new().evaluate(&mut part).unwrap();
    /// assert!(evaluated.connected_face_chain(&[]).unwrap().is_empty());
    /// ```
    pub fn connected_face_chain(&self, faces: &[Vec<u8>]) -> Result<Keys, DomainError> {
        self.face_chain(faces, FaceChain::Connected)
    }

    fn face_chain(&self, seeds: &[Vec<u8>], rule: FaceChain) -> Result<Keys, DomainError> {
        let found = self.chain_of_all(seeds, rule);
        found.map_err(|cause| eval_err("face_chain", cause))
    }

    fn chain_of_all(&self, seeds: &[Vec<u8>], rule: FaceChain) -> Result<Keys, String> {
        let mut bodies = self.evaluation().ordered_bodies();
        let mut graphs = Vec::new();
        let (mut seen, mut chain) = (BTreeSet::new(), Vec::new());
        for seed in seeds {
            // The chain of a face is also the chain of each face in it.
            if seen.contains(seed) {
                continue;
            }
            let graph = self.graph_with(seed, &mut graphs, &mut bodies)?;
            let next = graphs[graph].chain(seed, rule)?;
            chain.extend(next.into_iter().filter(|key| seen.insert(key.clone())));
        }
        Ok(chain)
    }

    /// The place in `graphs` of the body with this face. A body gets its graph when the search
    /// comes to it.
    fn graph_with<'a>(
        &self,
        face: &[u8],
        graphs: &mut Vec<FaceGraph>,
        bodies: &mut impl Iterator<Item = &'a NamedSolid>,
    ) -> Result<usize, String> {
        loop {
            let owner = graphs.iter().position(|it| it.position(face).is_some());
            if let Some(owner) = owner {
                return Ok(owner);
            }
            let body = bodies.next().ok_or_else(|| {
                let key = hex_key(face);
                format!("face {key}: expected a face of the part now")
            })?;
            graphs.push(FaceGraph::of(body, self.scope(), self.document_guid())?);
        }
    }
}
