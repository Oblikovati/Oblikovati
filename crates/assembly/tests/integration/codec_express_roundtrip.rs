// SPDX-License-Identifier: GPL-2.0-only
//! Integration tests verifying lossless `AssemblyCodec` round-trips for all document
//! collections (patterns, relationships, joints, parameters, sketches, assets) and
//! multi-occurrence shared-component Express source validation.

use oblikovati_api::types::USER_PARAM;
use oblikovati_assembly::{
    AssemblyCodec, AssemblyDocument, AssemblyJointRecipe, AssemblyOccurrenceRecipe,
    AssemblyPatternRecipe, AssemblyRelationshipKind, AssemblyRelationshipRecipe,
    AssemblySourceRecord, ExpressSourceState, SavedAssemblyTriangle, SavedAssemblyView,
    identity_transform,
};
use oblikovati_assets::{AssetCodec, MaterialAsset};
use oblikovati_foundation::{DocumentId, RecipeDigest};
use oblikovati_sketch::{Sketch2D, SketchPlane, SketchPlaneOptions};
use std::{collections::BTreeMap, path::PathBuf};

fn sha(tag: &[u8]) -> String {
    RecipeDigest::of_recipe(tag).to_string()
}

fn empty_sketch() -> Sketch2D {
    let raw = serde_json::json!({
        "version": 5, "points": [], "lines": [], "circles": [], "arcs": [],
        "constraints": [], "entity_order": [], "construction_curves": [],
        "centerlines": [], "dimension_placements": []
    });
    Sketch2D::from_recipe(&serde_json::from_value(raw).unwrap()).unwrap()
}

#[test]
fn assembly_codec_roundtrips_all_six_collections_losslessly() {
    let mut doc = AssemblyDocument::new(DocumentId::new(80).unwrap(), "FullRoundtripAsm");
    let _ = doc
        .place_occurrence("Bolt:1", "bolt.opd", identity_transform())
        .unwrap();
    let _ = doc
        .place_occurrence("Bolt:2", "bolt.opd", identity_transform())
        .unwrap();

    // 1. Patterns
    let pattern: AssemblyPatternRecipe = serde_json::from_value(serde_json::json!({
        "id": 1,
        "name": "Component Pattern 1:1",
        "mode": "Rectangular",
        "seed_occurrence": "Bolt:1",
        "component": "bolt.opd",
        "column_axis": "X",
        "column_count": 2,
        "column_spacing_mm": 25.0,
        "column_reversed": false,
        "row_axis": "Y",
        "row_count": 1,
        "row_spacing_mm": 10.0,
        "row_reversed": false,
        "circular_axis": null,
        "circular_count": 4,
        "circular_angle_deg": 90.0,
        "circular_reversed": false,
        "circular_positioning": "Incremental",
        "circular_orientation": "Rotational",
        "circular_radius_point": null,
        "elements": [{
            "index": 1,
            "occurrence_name": "Bolt:2",
            "suppressed": false,
            "independent": false
        }]
    }))
    .unwrap();
    doc.add_pattern(pattern.clone());

    // 2. Relationships
    let rel = AssemblyRelationshipRecipe {
        id: 1,
        name: "Mate:1".into(),
        kind: AssemblyRelationshipKind::Mate,
        ..AssemblyRelationshipRecipe::default()
    };
    doc.add_relationship(rel.clone());

    // 3. Joints
    let joint = AssemblyJointRecipe {
        locked: true,
        connect_flip: true,
        ..AssemblyJointRecipe::default()
    };
    doc.add_joint(joint.clone());

    // 4. Parameters
    doc.parameters_mut()
        .insert_expression(101, "bolt_pitch", USER_PARAM, "25 mm")
        .unwrap();

    // 5. Sketches (+ next_sketch_id monotonic preservation)
    let plane = SketchPlane::new(
        [0.0, 0.0, 0.0],
        [1.0, 0.0, 0.0],
        [0.0, 1.0, 0.0],
        SketchPlaneOptions::default(),
    )
    .unwrap();
    let sk1 = doc.add_sketch("Layout", plane, empty_sketch()).unwrap();

    // 6. Assets (embed a custom document-scoped material definition)
    let catalog = AssetCodec::load_builtin_catalog().unwrap();
    let mut info = catalog.materials().ordered().next().unwrap().info();
    info.id = "custom-alloy".into();
    info.display_name = "Custom Alloy".into();
    info.source = "document".into();
    let custom_mat = MaterialAsset::from_info(info).unwrap();
    assert!(doc.assets_mut().embed_material(&custom_mat).unwrap());

    let pkg = AssemblyCodec::encode(&doc).unwrap();
    let mut decoded = AssemblyCodec::decode(DocumentId::new(80).unwrap(), &pkg).unwrap();

    assert_eq!(decoded.patterns(), &[pattern]);
    assert_eq!(decoded.relationships(), &[rel]);
    assert_eq!(decoded.joints(), &[joint]);
    assert!(decoded.parameters().get(101).is_some());
    assert_eq!(decoded.sketches().sketches().len(), 1);
    assert_eq!(decoded.sketches().sketches()[0].id(), sk1);
    let sk2 = decoded
        .add_sketch("Layout2", plane, empty_sketch())
        .unwrap();
    assert!(
        sk2.0 > sk1.0,
        "next_sketch_id must stay strictly monotonic after decode"
    );
    assert_eq!(
        decoded.assets().materials().get("custom-alloy"),
        Some(&custom_mat)
    );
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

    let bolt_path = PathBuf::from("/workspace/bolt.opd");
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
    let root = PathBuf::from("/workspace/top.opd");
    view.validate_against_sources(&root, &prod, &cat, &live)
        .unwrap();

    // True ancestor cycle: [0] -> sub.opd, [0, 0] -> sub.opd must be rejected.
    let sub_path = PathBuf::from("/workspace/sub.opd");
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
