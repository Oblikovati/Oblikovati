// SPDX-License-Identifier: GPL-2.0-only
//! The faces that one click selects on a block with rounded edges (#4432).
use super::{EvaluatedPart, PartEvaluationService, evaluated_tests::face_keys_of_all_bodies};
use crate::{PartFeatureSlice, document::PartDocument, kernel::body_queries::hex_key};
use oblikovati_api::wire::{METHOD_BREP_CREATE_PRIMITIVE, METHOD_FEATURES_ADD};
use oblikovati_foundation::DocumentId;
use serde_json::{Value, json};

/// A block with a side of 2 cm, the edges of which get a radius of 5 mm.
struct Block(PartDocument, PartEvaluationService);

impl Block {
    fn new() -> Self {
        let part = PartDocument::new(DocumentId::new(1).unwrap(), "Block");
        let mut block = Self(part, PartEvaluationService::new());
        let shape = json!({ "kind": "block", "min": [0, 0, 0], "max": [2, 2, 2] });
        let handle = block.send(METHOD_BREP_CREATE_PRIMITIVE, &shape)["handle"].take();
        block.add("nonParametricBaseFeature", json!({ "bodyHandle": handle }));
        block
    }

    fn send(&mut self, method: &str, request: &Value) -> Value {
        let request = request.to_string();
        let reply = PartFeatureSlice::dispatch_wire(&mut self.0, &mut self.1, method, &request);
        serde_json::from_str(&reply.unwrap()).unwrap()
    }

    fn add(&mut self, kind: &str, args: Value) {
        self.send(METHOD_FEATURES_ADD, &json!({ "kind": kind, "args": args }));
    }

    fn part(&mut self) -> EvaluatedPart {
        self.1.evaluate(&mut self.0).unwrap()
    }

    fn round(&mut self, edges: &[String]) {
        let edges = edges.iter().map(|edge| edge.trim_start_matches("edge:"));
        let edges: Vec<_> = edges.collect();
        self.add("fillet", json!({ "edgeRefs": edges, "radius": "5 mm" }));
    }
}

/// The faces of the part that are planar, or not.
fn faces(part: &EvaluatedPart, planar: bool) -> Vec<Vec<u8>> {
    let mut keys = face_keys_of_all_bodies(part);
    keys.retain(|key| part.planar_face_frame(key).is_some() == planar);
    keys
}

/// The block with one rounded edge.
fn rounded() -> Block {
    let mut block = Block::new();
    let edge = block.part().numbered_edge(0).unwrap().unwrap();
    block.round(&[hex_key(&edge)]);
    block
}

#[test]
fn a_shell_takes_a_rounded_edge_with_the_two_planes_beside_it() {
    let part = rounded().part();
    let round = faces(&part, false);
    assert_eq!(round.len(), 1);
    let chain = part.shell_face_chain(&round).unwrap();
    assert_eq!((chain.len(), &chain[0]), (3, &round[0]));
    for plane in faces(&part, true) {
        let alone = part.shell_face_chain(std::slice::from_ref(&plane));
        assert_eq!(alone.unwrap(), [plane]);
    }
}

#[test]
fn a_curved_face_brings_the_curved_faces_that_continue_it() {
    let mut block = rounded();
    let part = block.part();
    let round = faces(&part, false);
    assert_eq!(part.tangent_face_chain(&round).unwrap(), round);
    // The arc at one end of the rounded edge, and the straight edges that continue it.
    let face = format!("face:{}", hex_key(&round[0]));
    let mut arcs = part.edge_group(&[face], "Loop", [0.0; 3]).unwrap();
    arcs.retain(|edge| part.edge_length(edge).unwrap() < 1.0);
    let border = part.edge_group(&arcs[..1], "Chain", [0.0; 3]).unwrap();
    block.round(&border);
    let part = block.part();
    let curved = faces(&part, false);
    assert!(curved.len() >= 4, "{} curved faces", curved.len());
    for seed in &curved {
        let mut chain = part.tangent_face_chain(std::slice::from_ref(seed)).unwrap();
        assert_eq!(&chain[0], seed);
        chain.sort();
        let mut all = curved.clone();
        all.sort();
        assert_eq!(chain, all);
    }
}

#[test]
fn connected_faces_are_all_faces_of_the_solid_one_time_each() {
    let part = rounded().part();
    let mut all = face_keys_of_all_bodies(&part);
    let mut chain = part.connected_face_chain(&all).unwrap();
    assert_eq!((chain.len(), &chain[0]), (7, &all[0]));
    chain.sort();
    all.sort();
    assert_eq!(chain, all);
}

#[test]
fn an_unknown_face_is_refused_by_its_key() {
    let refused = Block::new().part().connected_face_chain(&[vec![0, 255]]);
    let reason = refused.unwrap_err().to_string();
    assert!(reason.contains("face 00ff: expected a face"), "{reason}");
}
