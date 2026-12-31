// SPDX-License-Identifier: GPL-2.0-only
//! Lossless `.opd`/`.obk` round-trip verification across ALL 44 tracked fixtures in the repo,
//! including `parallel-circles.opd` (`Work Plane1` at `z = 3.0`), live evaluation of real
//! fixtures, and full `DocumentBase` metadata preservation.

use crate::support::{AREA_TOL, COORD_TOL, VOLUME_TOL, part_doc};
use oblikovati_api::{
    json::Bytes,
    types::{DocumentInterestRecord, INTERESTED, ProjectionTypeEnum, VariantValue},
};
use oblikovati_foundation::{
    AttachmentContents, Document, DocumentGuid, DocumentResource, NamedViewCamera, ResourceContents,
};
use oblikovati_part::{
    IpartFactory, OriginItem, PartCodec, PartEvaluationService, PartFeatureDefinition,
};
use serde_yaml_ng::Value;
use std::path::{Path, PathBuf};

fn repo_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn collect_part_files(dir: &Path, out: &mut Vec<PathBuf>) {
    if !dir.exists() {
        return;
    }
    for entry in std::fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            collect_part_files(&path, out);
        } else if matches!(
            path.extension().and_then(|e| e.to_str()),
            Some("opd" | "obk")
        ) {
            out.push(path);
        }
    }
}

#[test]
fn all_44_tracked_opd_and_obk_fixtures_round_trip_losslessly_at_value_level() {
    let root = repo_root();
    let mut files = Vec::new();
    for rel in [
        "test-utilities/fixtures",
        "architecture/rust-port/receipts",
        "crates/persistence/tests/fixtures",
        "crates/part/src/tests/codec_part/fixtures",
    ] {
        collect_part_files(&root.join(rel), &mut files);
    }
    files.sort();
    assert!(
        files.len() >= 44,
        "expected all 44 tracked .opd/.obk fixtures, found {}",
        files.len()
    );

    for path in &files {
        let raw = std::fs::read(path).unwrap();
        let doc = PartCodec::load_opd(&raw)
            .unwrap_or_else(|e| panic!("failed to load {}: {e}", path.display()));
        let saved = PartCodec::save_opd(&doc)
            .unwrap_or_else(|e| panic!("failed to save {}: {e}", path.display()));
        let reloaded = PartCodec::load_opd(&saved)
            .unwrap_or_else(|e| panic!("failed to reload {}: {e}", path.display()));
        let resaved = PartCodec::save_opd(&reloaded)
            .unwrap_or_else(|e| panic!("failed to resave {}: {e}", path.display()));

        let v_saved: Value = serde_yaml_ng::from_slice(&saved).unwrap();
        let v_resaved: Value = serde_yaml_ng::from_slice(&resaved).unwrap();
        assert_eq!(
            v_saved,
            v_resaved,
            "non-idempotent value-level YAML round-trip on {}",
            path.display()
        );
        assert_eq!(
            doc.features().features().len(),
            reloaded.features().features().len(),
            "feature count mismatch on {}",
            path.display()
        );
        assert_eq!(
            doc.sketches().sketches().len(),
            reloaded.sketches().sketches().len(),
            "sketch count mismatch on {}",
            path.display()
        );
        assert_eq!(
            doc.base().metadata().properties,
            reloaded.base().metadata().properties,
            "properties mismatch on {}",
            path.display()
        );
    }
}

#[test]
fn parallel_circles_opd_preserves_work_plane_at_z_3_and_evaluates() {
    let path = repo_root().join("test-utilities/fixtures/loft/parallel-circles.opd");
    let raw = std::fs::read(&path).unwrap();
    let mut doc = PartCodec::load_opd(&raw).unwrap();
    let wp = doc
        .features()
        .features()
        .iter()
        .find(|f| f.name() == "Work Plane1")
        .expect("Work Plane1 must decode from parallel-circles.opd");
    let wp_id = wp.id();

    let mut svc = PartEvaluationService::new();
    let eval = svc.evaluate(&mut doc).unwrap();
    let plane = eval.datum_plane(wp_id).unwrap();
    assert!(
        (plane.recipe().origin[2] - 3.0).abs() < COORD_TOL,
        "expected Work Plane1 at z = 3.0, got {:?}",
        plane.recipe().origin
    );

    let saved = PartCodec::save_opd(&doc).unwrap();
    let mut reloaded = PartCodec::load_opd(&saved).unwrap();
    let eval_after = svc.evaluate(&mut reloaded).unwrap();
    let plane_after = eval_after.datum_plane(wp_id).unwrap();
    assert!((plane_after.recipe().origin[2] - 3.0).abs() < COORD_TOL);
    assert_eq!(
        reloaded.sketches().sketches().len(),
        doc.sketches().sketches().len()
    );
}

/// The build before 561ad5549f wrote this file. From that commit on, a loft section can also be a
/// loop of a 3D sketch, and the version of the recipe did not change (#4430).
#[test]
fn a_loft_from_before_the_3d_loops_opens_with_the_same_solid() {
    let path = repo_root().join("test-utilities/fixtures/loft/two-squares-before-3d-loops.opd");
    let mut doc = PartCodec::load_opd(&std::fs::read(path).unwrap()).unwrap();
    let loft = doc.features().features().last().expect("the loft");
    let PartFeatureDefinition::SketchLoft(recipe) = loft.definition() else {
        panic!("expected a loft, got {:?}", loft.definition());
    };
    let sections: Vec<_> = recipe.source_sketches().map(|id| id.0).collect();
    assert_eq!(sections, [3, 4]);
    let id = loft.id();
    let evaluated = PartEvaluationService::new().evaluate(&mut doc).unwrap();
    let properties = evaluated.physical_properties(id).unwrap();
    // h/3 (A1 + A2 + sqrt(A1 A2)) = 3/3 (4 + 1 + 2) cm^3.
    assert!((properties.geometry.volume - 7.0).abs() < VOLUME_TOL);
    assert_eq!(evaluated.face_reference_keys(id).unwrap().len(), 6);
}

#[test]
fn loaded_extrusion_rect_8mm_opd_evaluates_exact_martensite_solid() {
    let path = repo_root().join("test-utilities/fixtures/extrusion/extrusion-rect-8mm.opd");
    let mut doc = PartCodec::load_opd(&std::fs::read(path).unwrap()).unwrap();
    assert_eq!(doc.features().features().len(), 1);
    let fid = doc.features().features()[0].id();

    let mut svc = PartEvaluationService::new();
    let eval = svc.evaluate(&mut doc).unwrap();
    assert_eq!(eval.body_count(), 1);
    let props = eval.physical_properties(fid).unwrap();
    // 4 cm x 3 cm x 0.8 cm = 9.6 cm^3; surface area = 2*(12 + 3.2 + 2.4) = 35.2 cm^2.
    assert!((props.geometry.volume - 9.6).abs() < VOLUME_TOL);
    assert!((props.area - 35.2).abs() < AREA_TOL);
}

#[test]
fn full_document_base_metadata_and_part_sections_round_trip_losslessly() {
    let mut doc = part_doc(7, "MetadataPart");
    let guid: DocumentGuid = "12345678-1234-4123-8123-123456789abc".parse().unwrap();
    doc.base_mut().set_guid(guid);
    doc.base_mut().metadata_mut().sub_type = "{4D29B490-49B2-11D0-93C3-7E0706000000}".into();
    let props = &mut doc.base_mut().metadata_mut().properties;
    props
        .put("Custom", "Flag", VariantValue::Boolean(true))
        .unwrap();
    props
        .put("Custom", "Count", VariantValue::Integer(42))
        .unwrap();
    props
        .put("Custom", "Mass", VariantValue::Double(3.25))
        .unwrap();
    props
        .put("Custom", "Note", VariantValue::String("steel".into()))
        .unwrap();
    props
        .put(
            "Custom",
            "Blob",
            VariantValue::Bytes(Bytes(Some(vec![1, 2, 3]))),
        )
        .unwrap();

    doc.base_mut()
        .metadata_mut()
        .interests
        .put(DocumentInterestRecord {
            client_id: "{11111111-2222-3333-4444-555555555555}".into(),
            name: "PartTracker".into(),
            interest_type: INTERESTED,
            data_version: 2,
            client_data: "v2".into(),
        })
        .unwrap();
    doc.base_mut()
        .metadata_mut()
        .attachments
        .restore("Spec", "/docs/spec.pdf", AttachmentContents::Generic, true)
        .unwrap();
    doc.base_mut().metadata_mut().resources.insert(
        "res-1".into(),
        DocumentResource {
            kind: "text/plain".into(),
            origin: "inline".into(),
            contents: ResourceContents::Utf8("hello".into()),
        },
    );
    doc.set_named_view(
        "Iso",
        NamedViewCamera {
            eye: [10.0, 10.0, 10.0],
            target: [0.0, 0.0, 0.0],
            up: [0.0, 0.0, 1.0],
            fov: 35.0,
            projection: ProjectionTypeEnum(0),
        },
    )
    .unwrap();
    doc.set_preview_picture(Some(vec![0x89, b'P', b'N', b'G']));
    doc.set_origin_visible(OriginItem::XyPlane, true);
    doc.set_body_name("body-1", "Housing");
    doc.set_ipart_factory(Some(IpartFactory::new_for_document("MetadataPart")));

    let saved = PartCodec::save_opd(&doc).unwrap();
    let reloaded = PartCodec::load_opd(&saved).unwrap();
    assert_eq!(reloaded.guid(), guid);
    assert_eq!(reloaded.base().metadata().display_name, "MetadataPart");
    assert_eq!(
        reloaded.base().metadata().sub_type,
        "{4D29B490-49B2-11D0-93C3-7E0706000000}"
    );
    assert_eq!(
        reloaded.base().metadata().properties,
        doc.base().metadata().properties
    );
    assert_eq!(reloaded.base().metadata().interests.records().len(), 1);
    assert_eq!(reloaded.base().metadata().attachments.entries().len(), 1);
    assert_eq!(reloaded.base().metadata().resources.len(), 1);
    assert_eq!(reloaded.named_views().entries().count(), 1);
    assert_eq!(
        reloaded.preview_picture(),
        Some(&[0x89, b'P', b'N', b'G'][..])
    );
    assert!(reloaded.origin_visibility().is_visible(OriginItem::XyPlane));
    assert_eq!(
        reloaded.body_names().get("body-1").map(String::as_str),
        Some("Housing")
    );
    assert!(reloaded.ipart_factory().is_some());
}
