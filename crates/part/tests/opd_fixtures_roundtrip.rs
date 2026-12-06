// SPDX-License-Identifier: GPL-2.0-only
//! Backward-compatible `.opd` codec tests across all 16 real fixtures (schema v2..v3, legacy
//! `model.workPlanes` -> canonical `PartFeatureGraph`) and live B-Rep evaluation of loaded `.opd`.

use oblikovati_part::{PartCodec, PartEvaluationService, PartFeatureKind};
use std::path::PathBuf;

fn fixtures_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../test-utilities/fixtures")
}

fn collect_opd_files(dir: &PathBuf, out: &mut Vec<PathBuf>) {
    for entry in std::fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            collect_opd_files(&path, out);
        } else if path.extension().and_then(|e| e.to_str()) == Some("opd") {
            out.push(path);
        }
    }
}

#[test]
fn all_16_tracked_opd_fixtures_load_losslessly_and_round_trip() {
    let mut files = Vec::new();
    collect_opd_files(&fixtures_dir(), &mut files);
    files.sort();
    assert!(
        files.len() >= 16,
        "expected at least 16 tracked .opd fixtures, found {}",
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

        assert_eq!(
            doc.features().len(),
            reloaded.features().len(),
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
            doc.model_states().list().len(),
            reloaded.model_states().list().len(),
            "model state count mismatch on {}",
            path.display()
        );
        for (a, b) in doc
            .features()
            .features()
            .iter()
            .zip(reloaded.features().features())
        {
            assert_eq!(a.id(), b.id());
            assert_eq!(a.name(), b.name());
            assert_eq!(a.kind(), b.kind());
            assert_eq!(a.suppressed(), b.suppressed());
        }
    }
}

#[test]
fn loaded_extrusion_rect_8mm_opd_evaluates_exact_martensite_solid_volume() {
    let path = fixtures_dir().join("extrusion/extrusion-rect-8mm.opd");
    let doc = PartCodec::load_opd(&std::fs::read(path).unwrap()).unwrap();
    assert_eq!(doc.features().len(), 1);
    assert_eq!(
        doc.features().features()[0].kind(),
        PartFeatureKind::Extrude
    );

    let mut service = PartEvaluationService::new();
    let eval = service.evaluate(&doc).unwrap();
    assert_eq!(eval.body_count(), 1);
    let props = eval.analytic_properties().expect("valid analytic solid");
    // 4 cm x 3 cm x 0.8 cm = 9.6 cm^3; surface area = 2*(12 + 3.2 + 2.4) = 35.2 cm^2.
    assert!((props.geometry.volume - 9.6).abs() < 1e-6);
    assert!((props.area - 35.2).abs() < 1e-6);
}

#[test]
fn legacy_work_planes_decoder_preserves_datums_modify_and_extended_tags() {
    let yaml = r#"
schemaVersion: 3
documentType: 1
displayName: legacy-mixed
model:
  workPlanes:
    featureHighWater: 10
    recipe:
      version: 88
      end_of_part: null
      features:
      - id: 1
        name: PlaneOffset
        definition:
          version: 1
          definition: !Offset
            base: !Origin Xy
            distance: !Constant 1.5
        suppressed: false
        condition: null
        definition_reads:
          keys: []
          unattributed: false
      - id: 2
        name: Axis1
        definition:
          version: 3
          definition: !Axis
            origin: [0.0, 0.0, 0.0]
            direction: [0.0, 0.0, 1.0]
        suppressed: false
        condition: null
        definition_reads:
          keys: []
          unattributed: false
      - id: 3
        name: Point1
        definition:
          version: 4
          definition: !Point [!Constant 1.0, !Constant 2.0, !Constant 3.0]
        suppressed: false
        condition: null
        definition_reads:
          keys: []
          unattributed: false
      - id: 4
        name: Coil1
        definition:
          version: 39
          definition: !SketchCoil
            pitch: 2.0
        suppressed: false
        condition: null
        definition_reads:
          keys: []
          unattributed: false
"#;
    let doc = PartCodec::load_opd(yaml.as_bytes()).unwrap();
    assert_eq!(doc.features().len(), 4);
    assert_eq!(
        doc.features().features()[0].kind(),
        PartFeatureKind::WorkPlane
    );
    assert_eq!(
        doc.features().features()[1].kind(),
        PartFeatureKind::WorkAxis
    );
    assert_eq!(
        doc.features().features()[2].kind(),
        PartFeatureKind::WorkPoint
    );
    assert!(matches!(
        doc.features().features()[3].kind(),
        PartFeatureKind::Extended(_)
    ));

    let saved = PartCodec::save_opd(&doc).unwrap();
    let reloaded = PartCodec::load_opd(&saved).unwrap();
    assert_eq!(reloaded.features().len(), 4);
}
