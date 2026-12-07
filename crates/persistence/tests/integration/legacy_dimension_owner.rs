// SPDX-License-Identifier: GPL-2.0-only
use oblikovati_model::{document_sketch::DocumentSketchId, sketch::PlanarConstraint};
use oblikovati_persistence::package::DocumentPackage;

const GO_CUBE: &str = include_str!(
    "../../../../architecture/rust-port/receipts/2026-11-14-go-cube-fixture/go-cube.obk"
);

fn named_dimensions(first: &str, second: &str) -> String {
    let marker = "              expression: size\n";
    let base = GO_CUBE.replace("\r\n", "\n");
    let source = base.replacen(
        marker,
        &format!("{marker}              parameterName: {first}\n"),
        1,
    );
    let position = source.find("parameterName:").unwrap();
    let tail = source[position..].replacen(
        marker,
        &format!("{marker}              parameterName: {second}\n"),
        1,
    );
    format!("{}{tail}", &source[..position])
}

#[test]
fn named_dimensions_bind_existing_model_parameters_without_duplicates() {
    let package = DocumentPackage::decode(named_dimensions("d0", "d1").as_bytes()).unwrap();
    let candidate = package.prepare_legacy_sketch_candidate().unwrap();
    let parameters = &candidate.parameters.parameters;
    assert_eq!(parameters.ids().len(), 3);
    let sketch = candidate.sketches.get(DocumentSketchId(1)).unwrap();
    let actual: Vec<_> = sketch
        .geometry()
        .constraints()
        .iter()
        .filter_map(|entry| {
            if let PlanarConstraint::Distance { parameter, .. } = entry.relation {
                Some(parameter)
            } else {
                None
            }
        })
        .collect();
    assert_eq!(
        actual,
        [
            parameters.find("d0").unwrap(),
            parameters.find("d1").unwrap()
        ]
    );
}

#[test]
fn invalid_or_duplicate_named_dimension_owners_are_refused() {
    for names in [("d0", "d0"), ("missing", "d1"), ("size", "d1")] {
        let package =
            DocumentPackage::decode(named_dimensions(names.0, names.1).as_bytes()).unwrap();
        let original = package.clone();
        let error = package
            .prepare_legacy_sketch_candidate()
            .unwrap_err()
            .to_string();
        assert!(error.contains(names.0), "{error}");
        assert_eq!(package, original);
    }
}

#[test]
fn mixed_named_and_unnamed_owners_are_refused_before_allocation() {
    let source = named_dimensions("d0", "d2").replace("              parameterName: d0\n", "");
    let package = DocumentPackage::decode(source.as_bytes()).unwrap();
    let error = package
        .prepare_legacy_sketch_candidate()
        .unwrap_err()
        .to_string();
    assert!(error.contains("d2"), "{error}");
    let source = named_dimensions("d0", "d1").replace("              parameterName: d0\n", "");
    let package = DocumentPackage::decode(source.as_bytes()).unwrap();
    let error = package
        .prepare_legacy_sketch_candidate()
        .unwrap_err()
        .to_string();
    assert!(error.contains("all or no dimensions"), "{error}");
}

#[test]
fn named_owner_must_have_the_same_expression_and_a_length_value() {
    let source = named_dimensions("d0", "d1").replacen(
        "              expression: size\n",
        "              expression: 10 mm\n",
        1,
    );
    let package = DocumentPackage::decode(source.as_bytes()).unwrap();
    let error = package
        .prepare_legacy_sketch_candidate()
        .unwrap_err()
        .to_string();
    assert!(error.contains("d0"), "{error}");
}

#[test]
fn legacy_codec_retains_dimension_owner_names_on_round_trip() {
    let original = DocumentPackage::decode(named_dimensions("d0", "d1").as_bytes()).unwrap();
    let restored = DocumentPackage::decode(&original.encode().unwrap()).unwrap();
    let candidate = restored.prepare_legacy_sketch_candidate().unwrap();
    assert_eq!(candidate.parameters.parameters.ids().len(), 3);
    assert_eq!(original, restored);
}

#[test]
fn go_named_dimension_fixture_keeps_all_parameters_and_sketch_bindings() {
    let input = include_bytes!(
        "../../../../architecture/rust-port/receipts/2026-11-15-dimension-owner-draft/named-dimensions-synthetic.obk"
    );
    let original = DocumentPackage::decode(input).unwrap();
    let candidate = original.prepare_legacy_sketch_candidate().unwrap();
    let parameters = &candidate.parameters.parameters;
    assert_eq!(parameters.ids().len(), 5);
    let sketch = candidate.sketches.get(DocumentSketchId(1)).unwrap();
    let owners: Vec<_> = sketch
        .geometry()
        .constraints()
        .iter()
        .filter_map(|entry| {
            if let PlanarConstraint::Distance { parameter, .. } = entry.relation {
                Some(parameter)
            } else {
                None
            }
        })
        .collect();
    assert_eq!(
        owners,
        [
            parameters.find("d0").unwrap(),
            parameters.find("d1").unwrap()
        ]
    );
    let reopened = DocumentPackage::decode(&original.encode().unwrap()).unwrap();
    assert_eq!(
        reopened
            .prepare_legacy_sketch_candidate()
            .unwrap()
            .parameters
            .parameters
            .ids()
            .len(),
        5
    );
}

#[test]
fn present_null_or_empty_owner_name_is_refused() {
    for value in ["null", "''"] {
        let source = named_dimensions(value, "d1");
        let package = DocumentPackage::decode(source.as_bytes()).unwrap();
        let error = package
            .prepare_legacy_sketch_candidate()
            .unwrap_err()
            .to_string();
        assert!(error.contains("parameter"), "{error}");
    }
}

#[test]
fn named_owners_survive_conversion_to_native_sketch_and_parameter_recipes() {
    let source = DocumentPackage::decode(named_dimensions("d0", "d1").as_bytes()).unwrap();
    let candidate = source.prepare_legacy_sketch_candidate().unwrap();
    let native = DocumentPackage::decode(b"schemaVersion: 2\ndocumentType: 1\n").unwrap();
    let native = native
        .with_parameters(
            &candidate.parameters.parameters,
            source.document_units().unwrap(),
        )
        .unwrap();
    let native = native.with_sketches(&candidate.sketches, 1, 9).unwrap();
    let reopened = DocumentPackage::decode(&native.encode().unwrap()).unwrap();
    let params = reopened.restore_document_parameters().unwrap().parameters;
    let sketches = reopened.restore_sketches().unwrap().sketches;
    let owners: Vec<_> = sketches
        .get(DocumentSketchId(1))
        .unwrap()
        .geometry()
        .constraints()
        .iter()
        .filter_map(|entry| {
            if let PlanarConstraint::Distance { parameter, .. } = entry.relation {
                Some(parameter)
            } else {
                None
            }
        })
        .collect();
    assert_eq!(params.ids().len(), 3);
    assert_eq!(
        owners,
        [params.find("d0").unwrap(), params.find("d1").unwrap()]
    );
}

#[test]
fn named_distance_owner_with_non_length_value_is_refused() {
    let source = named_dimensions("d0", "d1")
        .replacen(
            "          expression: size\n",
            "          expression: 1 deg\n",
            1,
        )
        .replacen(
            "              expression: size\n",
            "              expression: 1 deg\n",
            1,
        );
    let package = DocumentPackage::decode(source.as_bytes()).unwrap();
    let error = package
        .prepare_legacy_sketch_candidate()
        .unwrap_err()
        .to_string();
    assert!(error.contains("d0"), "{error}");
}
