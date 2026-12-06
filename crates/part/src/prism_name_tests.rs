// SPDX-License-Identifier: GPL-2.0-only
use super::*;

#[test]
fn roles_encode_the_existing_semantic_names_and_validate_sources() {
    let document = "11111111-2222-3333-4444-555555555555".parse().unwrap();
    for (role, kind, tag, sources) in [
        (SketchPrismReferenceRole::Body, 4, "body", vec![7]),
        (SketchPrismReferenceRole::StartCap, 1, "start", vec![7]),
        (SketchPrismReferenceRole::EndCap, 1, "end", vec![7]),
        (SketchPrismReferenceRole::Side(9), 1, "side", vec![7, 9]),
    ] {
        let actual =
            sketch_prism_reference_name(document, FeatureId(3), DocumentSketchId(7), role)
                .unwrap();
        let expected =
            SemanticReferenceName::new(document, 3, kind, "sketch-prism", tag, &sources)
                .unwrap()
                .encode()
                .unwrap();
        assert_eq!(actual, expected);
    }
    assert!(
        sketch_prism_reference_name(
            document,
            FeatureId(0),
            DocumentSketchId(7),
            SketchPrismReferenceRole::StartCap
        )
        .is_err()
    );
    assert!(
        sketch_prism_reference_name(
            document,
            FeatureId(3),
            DocumentSketchId(0),
            SketchPrismReferenceRole::EndCap
        )
        .is_err()
    );
    assert!(
        sketch_prism_reference_name(
            document,
            FeatureId(3),
            DocumentSketchId(7),
            SketchPrismReferenceRole::Side(0)
        )
        .is_err()
    );
}
