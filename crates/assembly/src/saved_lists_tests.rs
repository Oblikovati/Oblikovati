// SPDX-License-Identifier: GPL-2.0-only
//! `AssemblyCodec` loses nothing of the lists of an assembly: patterns, relationships, joints,
//! parameters, sketches, and assets.

use crate::{
    AssemblyCodec, AssemblyDocument,
    assembly::{AssemblyRelationshipKind, AssemblyRelationshipRecipe},
    assembly_joint::AssemblyJointRecipe,
    assembly_pattern::AssemblyPatternRecipe,
    identity_transform,
};
use oblikovati_api::types::USER_PARAM;
use oblikovati_assets::{AssetCodec, MaterialAsset};
use oblikovati_foundation::DocumentId;
use oblikovati_sketch::{Sketch2D, SketchPlane, SketchPlaneOptions};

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
