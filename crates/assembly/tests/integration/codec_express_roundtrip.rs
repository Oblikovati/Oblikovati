// SPDX-License-Identifier: GPL-2.0-only
//! Multi-occurrence shared-component Express source validation.

use oblikovati_assembly::{
    AssemblyOccurrenceRecipe, AssemblySourceRecord, ExpressSourceState, SavedAssemblyTriangle,
    SavedAssemblyView, identity_transform,
};
use oblikovati_foundation::RecipeDigest;
use std::collections::BTreeMap;

fn sha(tag: &[u8]) -> String {
    RecipeDigest::of_recipe(tag).to_string()
}

#[test]
fn express_view_accepts_multiple_occurrences_of_same_component_and_rejects_ancestor_cycles() {
    let mut occ1 = AssemblyOccurrenceRecipe {
        name: "Bolt:1".into(),
        component: "bolt.opd".into(),
        transform: identity_transform(),
        ..AssemblyOccurrenceRecipe::default()
    };
    occ1.session_id = 0;
    let mut occ2 = occ1.clone();
    occ2.name = "Bolt:2".into();

    let bolt_path = std::env::temp_dir().join("bolt.opd");
    let bolt_digest = sha(b"bolt-v1");
    let prod = sha(b"prod-v1");
    let cat = sha(b"cat-v1");
    let view = SavedAssemblyView {
        version: SavedAssemblyView::VERSION,
        occurrences: vec![occ1, occ2],
        sources: vec![
            AssemblySourceRecord {
                occurrence_path: vec![0],
                reference: "bolt.opd".into(),
                resolved_path: bolt_path.clone(),
                identity: "bolt-guid".into(),
                digest: bolt_digest.clone(),
            },
            AssemblySourceRecord {
                occurrence_path: vec![1],
                reference: "bolt.opd".into(),
                resolved_path: bolt_path.clone(),
                identity: "bolt-guid".into(),
                digest: bolt_digest.clone(),
            },
        ],
        catalog_digest: cat.clone(),
        producer_digest: prod.clone(),
        chord_error: 0.01,
        angular_error: 0.1,
        triangles: vec![SavedAssemblyTriangle {
            positions: [[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]],
            color: [0.5, 0.5, 0.5, 1.0],
            face_index: Some(0),
        }],
    };
    let mut live = BTreeMap::new();
    live.insert(
        bolt_path.clone(),
        ExpressSourceState {
            resolved_path: bolt_path.clone(),
            identity: "bolt-guid".into(),
            digest: bolt_digest.clone(),
            dirty: false,
        },
    );
    let root = std::env::temp_dir().join("top.opd");
    view.validate_against_sources(&root, &prod, &cat, &live)
        .unwrap();

    // True ancestor cycle: [0] -> sub.opd, [0, 0] -> sub.opd must be rejected.
    let sub_path = std::env::temp_dir().join("sub.opd");
    let sub_digest = sha(b"sub-v1");
    live.insert(
        sub_path.clone(),
        ExpressSourceState {
            resolved_path: sub_path.clone(),
            identity: "sub-guid".into(),
            digest: sub_digest.clone(),
            dirty: false,
        },
    );
    let mut cyclic = view.clone();
    cyclic.sources = vec![
        AssemblySourceRecord {
            occurrence_path: vec![0],
            reference: "sub.opd".into(),
            resolved_path: sub_path.clone(),
            identity: "sub-guid".into(),
            digest: sub_digest.clone(),
        },
        AssemblySourceRecord {
            occurrence_path: vec![1],
            reference: "bolt.opd".into(),
            resolved_path: bolt_path,
            identity: "bolt-guid".into(),
            digest: bolt_digest,
        },
        AssemblySourceRecord {
            occurrence_path: vec![0, 0],
            reference: "sub.opd".into(),
            resolved_path: sub_path,
            identity: "sub-guid".into(),
            digest: sub_digest,
        },
    ];
    assert!(
        cyclic
            .validate_against_sources(&root, &prod, &cat, &live)
            .is_err()
    );
}
