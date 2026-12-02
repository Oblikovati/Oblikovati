// SPDX-License-Identifier: GPL-2.0-only

use oblikovati_model::{
    document_sketch::{DocumentSketchId, DocumentSketches},
    feature::work_plane::WorkPlaneOrigin,
    identity::{DocumentIdentityIndex, SystemGuidSource},
    quantity::Dimension,
    sketch::Sketch2D,
};
use oblikovati_persistence::{
    atomic::NativeAtomicFiles,
    load::{NativePackageReader, load_registered},
    package::{DocumentPackage, PackageSaveTarget},
};

#[test]
fn resolves_ordinary_nested_and_sequence_merges_consistently_for_all_consumers() {
    let source = br#"
schemaVersion: 3
documentType: 1
model:
  <<:
    - &first
      <<: &deep
        units:
          length: mm
          angle: deg
        parameters:
          - {name: Width, kind: user, expression: "20 mm"}
        fromDeep: deep
        custom:
          winner: deep
      custom:
        winner: first
        fromFirst: true
    - &second
      units:
        length: in
        angle: rad
      custom:
        winner: second
        fromSecond: true
  planarSketches:
    <<:
      recipe:
        version: 1
        sketches: []
      sketchHighWater: 4
      entityHighWater: 9
  explicitFlag: true
"#;
    let package = DocumentPackage::decode(source).unwrap();

    // Units consumer sees merged units from *first/*deep (not *second).
    let units = package.document_units().unwrap();
    assert_eq!(units.preferred_name(Dimension::Length), "mm");
    assert_eq!(units.preferred_name(Dimension::Angle), "deg");

    // Parameters consumer sees merged parameter from *deep.
    let params = package.restore_document_parameters().unwrap();
    assert!(params.parameters.find("Width").is_some());

    // Sketch consumer sees merged planarSketches high-water marks.
    let sketches = package.restore_sketches().unwrap();
    assert!(sketches.sketches.sketches().is_empty());
    assert_eq!(sketches.sketch_ids.high_water(), 4);
    assert_eq!(sketches.entity_ids.high_water(), 9);

    // Work geometry consumer agrees on the same effective model.
    assert!(
        package
            .restore_work_geometry()
            .unwrap()
            .program
            .features()
            .is_empty()
    );

    // Raw model section & digest see the resolved mapping without `<<`.
    let model_yaml = String::from_utf8(package.section_yaml("model").unwrap().unwrap()).unwrap();
    assert!(!model_yaml.contains("<<"), "{model_yaml}");
    assert!(model_yaml.contains("explicitFlag: true"), "{model_yaml}");
    assert!(model_yaml.contains("winner: first"), "{model_yaml}");
    assert!(model_yaml.contains("fromDeep: deep"), "{model_yaml}");
    assert!(model_yaml.contains("fromFirst: true"), "{model_yaml}");
    assert!(package.recipe_digest().unwrap().is_some());

    // Lossless encode -> decode round-trip.
    let reopened = DocumentPackage::decode(&package.encode().unwrap()).unwrap();
    assert_eq!(reopened, package);
}

#[test]
fn explicit_keys_override_merged_keys_regardless_of_order() {
    let before = br#"
schemaVersion: 2
documentType: 1
model:
  units:
    length: cm
  <<:
    units:
      length: mm
    custom: kept
"#;
    let after = br#"
schemaVersion: 2
documentType: 1
model:
  <<:
    units:
      length: mm
    custom: kept
  units:
    length: cm
"#;
    for source in [before.as_slice(), after.as_slice()] {
        let package = DocumentPackage::decode(source).unwrap();
        assert_eq!(
            package
                .document_units()
                .unwrap()
                .preferred_name(Dimension::Length),
            "cm"
        );
        let model_yaml =
            String::from_utf8(package.section_yaml("model").unwrap().unwrap()).unwrap();
        assert!(model_yaml.contains("custom: kept"), "{model_yaml}");
    }
}

#[test]
fn distinguishes_merge_keys_from_quoted_and_explicit_str_literal_keys() {
    // Plain `<<` and `!!merge '<<'` are merges in both block and flow styles.
    for merge_src in [
        "schemaVersion: 2\ndocumentType: 1\nmodel:\n  <<: {units: {length: in}}\n",
        "schemaVersion: 2\ndocumentType: 1\nmodel:\n  !!merge '<<': {units: {length: in}}\n",
        "schemaVersion: 2\ndocumentType: 1\nmodel: {!!merge \"<<\": {units: {length: in}}}\n",
        "schemaVersion: 2\ndocumentType: 1\nmodel: {!<tag:yaml.org,2002:merge> '<<': {units: {length: in}}}\n",
    ] {
        let pkg = DocumentPackage::decode(merge_src.as_bytes()).unwrap();
        assert_eq!(
            pkg.document_units()
                .unwrap()
                .preferred_name(Dimension::Length),
            "in",
            "{merge_src}"
        );
        assert!(pkg.encode().is_ok(), "{merge_src}");
    }

    // Quoted `'<<'`, `"<<"` and `!!str <<` are literal keys: NOT merged, refused on encode.
    for literal_src in [
        "schemaVersion: 2\ndocumentType: 1\nmodel:\n  '<<': {units: {length: in}}\n",
        "schemaVersion: 2\ndocumentType: 1\nmodel:\n  \"<<\": {units: {length: in}}\n",
        "schemaVersion: 2\ndocumentType: 1\nmodel:\n  !!str <<: {units: {length: in}}\n",
        "schemaVersion: 2\ndocumentType: 1\nmodel: {'<<': {units: {length: in}}}\n",
        "schemaVersion: 2\ndocumentType: 1\nmodel: {!!str <<: {units: {length: in}}}\n",
    ] {
        let pkg = DocumentPackage::decode(literal_src.as_bytes()).unwrap();
        assert_ne!(
            pkg.document_units()
                .unwrap()
                .preferred_name(Dimension::Length),
            "in",
            "{literal_src}"
        );
        let err = pkg.encode().unwrap_err();
        assert!(err.to_string().contains("<<"), "{literal_src}: {err}");
    }
}

#[test]
fn resolves_aliases_defined_outside_model_and_refuses_forward_or_unknown_aliases() {
    let cross_section = br#"
schemaVersion: 2
documentType: 1
bodyNames: &shared_names
  face1: Top
model:
  <<:
    preservedNames: *shared_names
  units:
    length: mm
"#;
    let package = DocumentPackage::decode(cross_section).unwrap();
    let model_yaml = String::from_utf8(package.section_yaml("model").unwrap().unwrap()).unwrap();
    assert!(model_yaml.contains("face1: Top"), "{model_yaml}");
    let reopened = DocumentPackage::decode(&package.encode().unwrap()).unwrap();
    assert_eq!(reopened, package);

    for bad_alias in [
        "schemaVersion: 2\ndocumentType: 1\nmodel: {<<: *missing}\n",
        "schemaVersion: 2\ndocumentType: 1\nmodel:\n  <<: *later\n  base: &later {a: 1}\n",
    ] {
        let err = DocumentPackage::decode(bad_alias.as_bytes()).unwrap_err();
        assert!(err.to_string().contains("alias"), "{bad_alias}: {err}");
    }
}

#[test]
fn rejects_duplicate_keys_invalid_merge_targets_cycles_and_yaml_bombs() {
    let invalid_cases = [
        // Duplicate explicit keys and duplicate merge keys.
        "schemaVersion: 2\ndocumentType: 1\nmodel: {a: 1, a: 2}\n",
        "schemaVersion: 2\ndocumentType: 1\nmodel: {<<: {a: 1}, <<: {b: 2}}\n",
        // Invalid merge targets.
        "schemaVersion: 2\ndocumentType: 1\nmodel: {<<: 42}\n",
        "schemaVersion: 2\ndocumentType: 1\nmodel: {<<: null}\n",
        "schemaVersion: 2\ndocumentType: 1\nmodel: {<<: 'text'}\n",
        "schemaVersion: 2\ndocumentType: 1\nmodel: {<<: [{a: 1}, 42]}\n",
        "schemaVersion: 2\ndocumentType: 1\nmodel: {<<: [[{a: 1}]]}\n",
        "schemaVersion: 2\ndocumentType: 1\nmodel: {<<: !custom {a: 1}}\n",
        "schemaVersion: 2\ndocumentType: 1\nmodel: {!!merge 'not_merge': {a: 1}}\n",
        // Direct and indirect cyclic aliases.
        "schemaVersion: 2\ndocumentType: 1\nmodel: &a {<<: *a}\n",
        "schemaVersion: 2\ndocumentType: 1\nmodel: &a {nested: {<<: *a}}\n",
        "schemaVersion: 2\ndocumentType: 1\nmodel: &a {selfRef: *a}\n",
    ];
    for case in invalid_cases {
        assert!(
            DocumentPackage::decode(case.as_bytes()).is_err(),
            "expected refusal for: {case}"
        );
    }

    // Billion-laughs exponential alias bomb must be refused promptly.
    let bomb = "\
schemaVersion: 2
documentType: 1
model:
  a: &a [1, 1]
  b: &b [*a, *a, *a, *a]
  c: &c [*b, *b, *b, *b]
  d: &d [*c, *c, *c, *c]
  e: &e [*d, *d, *d, *d]
  f: &f [*e, *e, *e, *e]
  g: &g [*f, *f, *f, *f]
  h: &h [*g, *g, *g, *g]
";
    let bomb_err = DocumentPackage::decode(bomb.as_bytes()).unwrap_err();
    assert!(
        bomb_err.to_string().contains("limit"),
        "expected limit error: {bomb_err}"
    );

    // Deep nesting (> 64) must be refused.
    let deep = format!(
        "schemaVersion: 2\ndocumentType: 1\nmodel: {}1{}\n",
        "{a: ".repeat(70),
        "}".repeat(70)
    );
    let deep_err = DocumentPackage::decode(deep.as_bytes()).unwrap_err();
    assert!(
        deep_err.to_string().contains("depth"),
        "expected depth error: {deep_err}"
    );
}

#[test]
fn open_edit_save_reopen_round_trip_and_original_file_preserved_on_refusal() {
    let dir = tempfile::tempdir().unwrap();

    // 1. Valid merged schema-3 file: open -> edit -> save -> reopen.
    let valid_path = dir.path().join("merged.obk");
    let valid_bytes = br#"
schemaVersion: 3
documentType: 1
model:
  <<: &defaults
    units:
      length: in
    customMeta:
      author: cad
  planarSketches:
    <<:
      recipe:
        version: 1
        sketches: []
      sketchHighWater: 0
      entityHighWater: 0
"#;
    std::fs::write(&valid_path, valid_bytes).unwrap();

    let mut index = DocumentIdentityIndex::default();
    let mut guids = SystemGuidSource;
    let mut reader = NativePackageReader;
    let loaded =
        load_registered(&valid_path, 1, "1.0.0", &mut index, &mut guids, &mut reader).unwrap();
    assert_eq!(
        loaded
            .package
            .document_units()
            .unwrap()
            .preferred_name(Dimension::Length),
        "in"
    );

    // Edit sketches and save via PackageSaveTarget.
    let mut sketches = DocumentSketches::default();
    let id = DocumentSketchId(1);
    sketches
        .add_on_origin_plane(id, "Sketch1", WorkPlaneOrigin::XY, Sketch2D::default())
        .unwrap();
    let mut edited = loaded.package.with_sketches(&sketches, id.0, 0).unwrap();
    let digest = edited.recipe_digest().unwrap();

    let mut files = NativeAtomicFiles;
    let mut target = PackageSaveTarget::new(&mut edited, &valid_path, &mut files);
    index
        .save(1, digest, "1.0.1", &mut guids, &mut target)
        .unwrap();

    // Reopen saved file and verify lossless state without `<<`.
    let saved_bytes = std::fs::read(&valid_path).unwrap();
    let saved_text = String::from_utf8(saved_bytes.clone()).unwrap();
    assert!(!saved_text.contains("<<"), "{saved_text}");
    let reopened = DocumentPackage::decode(&saved_bytes).unwrap();
    assert_eq!(
        reopened
            .document_units()
            .unwrap()
            .preferred_name(Dimension::Length),
        "in"
    );
    assert_eq!(
        reopened
            .restore_sketches()
            .unwrap()
            .sketches
            .sketches()
            .len(),
        1
    );
    let model_yaml = String::from_utf8(reopened.section_yaml("model").unwrap().unwrap()).unwrap();
    assert!(model_yaml.contains("author: cad"), "{model_yaml}");

    // 2. Malformed/cyclic file: load fails and original file on disk is untouched.
    let bad_path = dir.path().join("cyclic.obk");
    let bad_bytes = b"schemaVersion: 2\ndocumentType: 1\nmodel: &loop {<<: *loop}\n";
    std::fs::write(&bad_path, bad_bytes).unwrap();
    assert!(load_registered(&bad_path, 2, "1.0.0", &mut index, &mut guids, &mut reader).is_err());
    assert_eq!(std::fs::read(&bad_path).unwrap(), bad_bytes);
}
