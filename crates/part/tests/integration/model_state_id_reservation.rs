// SPDX-License-Identifier: GPL-2.0-only
//! Model-state members share the Part recipe ID namespace: seeded and restored member IDs must be
//! reserved so features, sketches, and new model states never collide with them (#4307).

use crate::support::{part_doc, rect_sketch, xy_at_z};
use oblikovati_part::{PartCodec, PartDocument, PartFeatureDefinition};

fn model_state_ids(doc: &PartDocument) -> Vec<u64> {
    doc.model_states().list().iter().map(|m| m.id).collect()
}

fn add_box(doc: &mut PartDocument, name: &str) -> (u64, u64) {
    let (sketch, sel) = rect_sketch(0.0, 0.0, 1.0, 1.0);
    let sk = doc
        .add_sketch(&format!("{name}Sketch"), xy_at_z(0.0), sketch)
        .unwrap();
    let def = PartFeatureDefinition::extrude_new_body(sk, sel, 1.0, 0.0).unwrap();
    let feature = doc.append_feature(name, def).unwrap();
    (sk.0, feature.0)
}

#[test]
fn fresh_part_reserves_seeded_primary_model_state_id() {
    let mut doc = part_doc(41, "FreshStates");
    assert_eq!(model_state_ids(&doc), vec![1]);
    let state = doc.add_model_state("Variant").unwrap();
    assert_ne!(state, 1, "new model state reused the seeded Primary ID");
    let (sketch, feature) = add_box(&mut doc, "Box");
    for id in [sketch, feature] {
        assert!(!model_state_ids(&doc).contains(&id), "ID {id} collides");
    }
}

#[test]
fn fresh_part_first_sketch_and_feature_skip_primary_model_state_id() {
    let mut doc = part_doc(42, "FreshFeatures");
    let (sketch, feature) = add_box(&mut doc, "Box");
    assert_ne!(sketch, 1, "sketch reused the Primary model-state ID");
    assert_ne!(feature, 1, "feature reused the Primary model-state ID");
    let state = doc.add_model_state("Variant").unwrap();
    assert!(![sketch, feature, 1].contains(&state));
}

#[test]
fn reloaded_part_never_reallocates_existing_model_state_ids() {
    let mut doc = part_doc(43, "RoundTripStates");
    add_box(&mut doc, "Box");
    let first = doc.add_model_state("Large").unwrap();
    let second = doc.add_model_state("Small").unwrap();
    let saved = PartCodec::save_opd(&doc).unwrap();
    let mut reloaded = PartCodec::load_opd(&saved).unwrap();
    let existing = model_state_ids(&reloaded);
    assert!(existing.contains(&first) && existing.contains(&second));
    let (sketch, feature) = add_box(&mut reloaded, "Boss");
    let state = reloaded.add_model_state("Third").unwrap();
    for id in [sketch, feature, state] {
        assert!(
            !existing.contains(&id),
            "ID {id} collides with {existing:?}"
        );
    }
}
