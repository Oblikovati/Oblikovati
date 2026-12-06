// SPDX-License-Identifier: GPL-2.0-only
//! Unit tests for the Assembly Bounded Context aggregate root, Express cache validation,
//! and backward-compatible `.opd` codec error handling.

use crate::{
    AssemblyCodec, AssemblyDocument, AssemblyJointRecipe, AssemblyOccurrenceRecipe,
    AssemblyRelationshipKind, AssemblyRelationshipRecipe, AssemblySourceRecord, ExpressSourceState,
    OccurrenceAssetOverride, SavedAssemblyTriangle, SavedAssemblyView,
    assembly_pattern::{
        AssemblyCircularOrientation, AssemblyCircularPositioning, AssemblyPatternMode,
        AssemblyPatternRecipe,
    },
    identity_transform,
};
use oblikovati_foundation::{
    Document, DocumentId, DocumentKind, ParameterId, RecipeDigest, UnitsOfMeasure,
};
use oblikovati_sketch::{Sketch2D, SketchPlane, SketchPlaneOptions};
use oblikovati_storage::RawDocumentPackage;
use serde_yaml_ng::{Mapping, Value};
use std::{collections::BTreeMap, path::PathBuf};

pub(crate) fn sha(tag: &[u8]) -> String {
    RecipeDigest::of_recipe(tag).to_string()
}

pub(crate) fn shift_x(dx: f64) -> Vec<f64> {
    vec![
        1.0, 0.0, 0.0, dx, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0,
    ]
}

pub(crate) fn sample_view(occ: AssemblyOccurrenceRecipe) -> SavedAssemblyView {
    SavedAssemblyView {
        version: SavedAssemblyView::VERSION,
        occurrences: vec![occ],
        sources: vec![AssemblySourceRecord {
            occurrence_path: vec![0],
            reference: "cube.opd".into(),
            resolved_path: PathBuf::from("/abs/cube.opd"),
            identity: "guid-cube".into(),
            digest: sha(b"cube-src"),
        }],
        catalog_digest: sha(b"cat"),
        producer_digest: sha(b"prod"),
        chord_error: 0.02,
        angular_error: 0.2,
        triangles: vec![SavedAssemblyTriangle {
            positions: [[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]],
            color: [0.2, 0.3, 0.4, 1.0],
            face_index: None,
        }],
    }
}

#[test]
fn document_mutations_sketches_collections_and_error_guards() {
    let mut doc = AssemblyDocument::with_units(
        DocumentId::new(7).unwrap(),
        "UnitAsm",
        UnitsOfMeasure::default(),
    );
    assert_eq!(doc.kind(), DocumentKind::Assembly);
    assert_eq!(doc.generation(), 1);
    assert!(doc.guid().as_bytes().starts_with(b"ASM"));
    let _ = doc.parameters();
    assert!(doc.sketches().sketches().is_empty());
    assert!(doc.assets().is_empty());
    assert!(!doc.base_mut().is_dirty());

    doc.set_ground_first_component(false);
    assert!(!doc.ground_first_component());
    let id1 = doc.place_occurrence("P:1", "cube.opd", Vec::new()).unwrap();
    assert!(!doc.find_occurrence(id1).unwrap().grounded);
    let id2 = doc.place_by_definition(id1, "P:2", shift_x(4.0)).unwrap();
    assert!(doc.place_by_definition(999, "Bad", Vec::new()).is_err());

    doc.replace_occurrence(id2, "other.opd").unwrap();
    assert!(doc.replace_occurrence(id2, "").is_err());
    doc.set_occurrence_suppressed(id2, true).unwrap();
    doc.set_occurrence_grounded(id2, true).unwrap();
    doc.set_occurrence_transform(id2, shift_x(6.0)).unwrap();
    assert!(doc.set_occurrence_transform(id2, vec![1.0, 2.0]).is_err());

    doc.set_occurrence_asset_override(
        id1,
        OccurrenceAssetOverride {
            material_id: Some("iron".into()),
            appearance_id: None,
        },
    )
    .unwrap();
    assert!(doc.occurrence_asset_override(id1).is_some());
    doc.set_occurrence_asset_override(id1, OccurrenceAssetOverride::default())
        .unwrap();
    assert!(doc.occurrence_asset_override(id1).is_none());
    assert!(
        doc.set_occurrence_asset_override(999, OccurrenceAssetOverride::default())
            .is_err()
    );

    let plane = SketchPlane::new(
        [0.0, 0.0, 0.0],
        [1.0, 0.0, 0.0],
        [0.0, 1.0, 0.0],
        SketchPlaneOptions::default(),
    )
    .unwrap();
    let empty_sk = Sketch2D::from_recipe(
        &serde_json::from_value(serde_json::json!({
            "version": 5, "points": [], "lines": [], "circles": [], "arcs": [],
            "constraints": [], "entity_order": [], "construction_curves": [],
            "centerlines": [], "dimension_placements": []
        }))
        .unwrap(),
    )
    .unwrap();
    let _ = doc.add_sketch("AsmSketch", plane, empty_sk).unwrap();
    assert_eq!(doc.sketches().sketches().len(), 1);

    doc.add_relationship(AssemblyRelationshipRecipe {
        name: "Mate:1".into(),
        kind: AssemblyRelationshipKind::Mate,
        ..AssemblyRelationshipRecipe::default()
    });
    doc.add_pattern(AssemblyPatternRecipe {
        id: 1,
        name: "Pattern 1:1".into(),
        mode: AssemblyPatternMode::Rectangular,
        seed_occurrence: "P:1".into(),
        component: "cube.opd".into(),
        column_axis: None,
        column_count: 1,
        column_spacing_mm: 10.0,
        column_reversed: false,
        row_axis: None,
        row_count: 1,
        row_spacing_mm: 10.0,
        row_reversed: false,
        circular_axis: None,
        circular_count: 1,
        circular_angle_deg: 90.0,
        circular_reversed: false,
        circular_positioning: AssemblyCircularPositioning::Incremental,
        circular_orientation: AssemblyCircularOrientation::Rotational,
        circular_radius_point: None,
        elements: Vec::new(),
    });
    doc.add_joint(AssemblyJointRecipe::default());
    assert_eq!(doc.relationships().len(), 1);
    assert_eq!(doc.patterns().len(), 1);
    assert_eq!(doc.joints().len(), 1);

    doc.on_parameters_changed(&[]).unwrap();
    doc.on_parameters_changed(&[ParameterId::new(1).unwrap()])
        .unwrap();
    let removed = doc.remove_occurrence(id2).unwrap();
    assert_eq!(removed.name, "P:2");
    assert!(doc.remove_occurrence(id2).is_err());
}

#[test]
fn express_view_validation_and_codec_error_paths() {
    let mut doc = AssemblyDocument::new(DocumentId::new(8).unwrap(), "CodecErr");
    let id = doc
        .place_occurrence("C:1", "cube.opd", identity_transform())
        .unwrap();
    let mut occ = doc.occurrences()[0].clone();
    occ.session_id = 0;
    let base_view = sample_view(occ);

    let mut bad_ver = base_view.clone();
    bad_ver.version = 99;
    assert!(bad_ver.validate_content().is_err());
    let mut bad_err = base_view.clone();
    bad_err.chord_error = 0.0;
    assert!(bad_err.validate_content().is_err());
    let mut bad_sha = base_view.clone();
    bad_sha.catalog_digest = "NOT_HEX".into();
    assert!(bad_sha.validate_content().is_err());
    let mut bad_src = base_view.clone();
    bad_src.sources[0].reference.clear();
    assert!(bad_src.validate_content().is_err());
    let mut bad_tri = base_view.clone();
    bad_tri.triangles[0].color = [2.0, 0.0, 0.0, 1.0];
    assert!(bad_tri.validate_content().is_err());

    assert!(base_view.validate_producer(&sha(b"other")).is_err());
    assert!(base_view.validate_display_quality(0.05, 0.5).is_ok());
    assert!(base_view.validate_display_quality(0.05, 0.01).is_err());

    let mut live = BTreeMap::new();
    live.insert(
        PathBuf::from("/abs/cube.opd"),
        ExpressSourceState {
            resolved_path: PathBuf::from("/abs/cube.opd"),
            identity: "guid-cube".into(),
            digest: sha(b"cube-src"),
            dirty: false,
        },
    );
    let prod = sha(b"prod");
    let cat = sha(b"cat");
    assert!(
        base_view
            .validate_against_sources(&PathBuf::from("rel.opd"), &prod, &cat, &live)
            .is_err()
    );
    assert!(
        base_view
            .validate_against_sources(&PathBuf::from("/abs/cube.opd"), &prod, &cat, &live)
            .is_err()
    );
    assert!(
        base_view
            .validate_against_sources(
                &PathBuf::from("/abs/top.opd"),
                &prod,
                &cat,
                &BTreeMap::new()
            )
            .is_err()
    );
    let mut few_src = base_view.clone();
    few_src.sources.clear();
    assert!(
        few_src
            .validate_against_sources(&PathBuf::from("/abs/top.opd"), &prod, &cat, &live)
            .is_err()
    );

    doc.set_express_view(Some(base_view.clone())).unwrap();
    doc.set_occurrence_asset_override(
        id,
        OccurrenceAssetOverride {
            material_id: Some("gold".into()),
            appearance_id: Some("satin".into()),
        },
    )
    .unwrap();
    let pkg = AssemblyCodec::encode(&doc).unwrap();
    let decoded = AssemblyCodec::decode(DocumentId::new(8).unwrap(), &pkg).unwrap();
    assert_eq!(decoded.express_view(), Some(&base_view));

    let part_pkg = RawDocumentPackage::empty(DocumentKind::Part, "Wrong");
    assert!(AssemblyCodec::decode(DocumentId::new(9).unwrap(), &part_pkg).is_err());

    let mut bad_ids = pkg.clone();
    let mut model = bad_ids
        .root()
        .get("model")
        .and_then(Value::as_mapping)
        .cloned()
        .unwrap_or_default();
    model.insert(
        "occurrenceIds".into(),
        serde_yaml_ng::to_value(vec![1u64, 2]).unwrap(),
    );
    bad_ids
        .root_mut()
        .insert("model".into(), Value::Mapping(model));
    assert!(AssemblyCodec::decode(DocumentId::new(8).unwrap(), &bad_ids).is_err());

    let mut bad_opts = RawDocumentPackage::empty(DocumentKind::Assembly, "BadOpts");
    let mut om = Mapping::new();
    om.insert("options".into(), Value::String("oops".into()));
    bad_opts
        .root_mut()
        .insert("model".into(), Value::Mapping(om));
    assert!(AssemblyCodec::decode(DocumentId::new(8).unwrap(), &bad_opts).is_err());

    let tampered = pkg.with_stream(
        crate::express::ASSEMBLY_VIEW_SECTION,
        format!("content: '{{}}'\ndigest: {}\n", sha(b"wrong")).as_bytes(),
    );
    assert!(AssemblyCodec::decode(DocumentId::new(8).unwrap(), &tampered).is_err());

    let mut no_ids = pkg.clone();
    let mut nm = no_ids
        .root()
        .get("model")
        .and_then(Value::as_mapping)
        .cloned()
        .unwrap_or_default();
    nm.remove("occurrenceIds");
    no_ids.root_mut().insert("model".into(), Value::Mapping(nm));
    let restored = AssemblyCodec::decode(DocumentId::new(8).unwrap(), &no_ids).unwrap();
    assert_eq!(restored.occurrences()[0].session_id, 1);

    // Multi-occurrence reuse of the same component path passes Express validation (B3).
    let mut shared = base_view.clone();
    shared.occurrences.push(shared.occurrences[0].clone());
    shared.sources.push(AssemblySourceRecord {
        occurrence_path: vec![1],
        reference: "cube.opd".into(),
        resolved_path: PathBuf::from("/abs/cube.opd"),
        identity: "guid-cube".into(),
        digest: sha(b"cube-src"),
    });
    shared
        .validate_against_sources(&PathBuf::from("/abs/top.opd"), &prod, &cat, &live)
        .unwrap();

    // Duplicate occurrence_path and true ancestor cycle must both be rejected.
    let mut dup_path = shared.clone();
    dup_path.sources[1].occurrence_path = vec![0];
    assert!(
        dup_path
            .validate_against_sources(&PathBuf::from("/abs/top.opd"), &prod, &cat, &live)
            .is_err()
    );
    let mut ancestor_cycle = base_view.clone();
    ancestor_cycle.sources.push(AssemblySourceRecord {
        occurrence_path: vec![0, 0],
        reference: "cube.opd".into(),
        resolved_path: PathBuf::from("/abs/cube.opd"),
        identity: "guid-cube".into(),
        digest: sha(b"cube-src"),
    });
    assert!(
        ancestor_cycle
            .validate_against_sources(&PathBuf::from("/abs/top.opd"), &prod, &cat, &live)
            .is_err()
    );
}
