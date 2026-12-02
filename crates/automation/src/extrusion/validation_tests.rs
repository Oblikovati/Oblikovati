// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use oblikovati_api::types::USER_PARAM;
use oblikovati_model::{
    parameter::ParameterCollection, property::DocumentProperties, units::UnitsOfMeasure,
};

fn document_with_depth() -> DocumentSnapshot {
    let mut parameters = ParameterCollection::new(UnitsOfMeasure::default());
    parameters
        .insert_expression(1, "depth", USER_PARAM, "8 mm")
        .unwrap();
    parameters
        .insert_expression(2, "angle", USER_PARAM, "2 deg")
        .unwrap();
    DocumentSnapshot {
        parameters,
        properties: DocumentProperties::default(),
        assembly: None,
        drawing: None,
        model_states: None,
        ipart_factory: None,
        body_names: Default::default(),
        origin_visibility: Default::default(),
        export_objects: Default::default(),
        design_views: Default::default(),
        part_design_views: None,
        work_geometry: Default::default(),
        assets: Default::default(),
        sketch_settings: None,
        sketches: Default::default(),
        attributes: Default::default(),
        attachments: Default::default(),
        interests: Default::default(),
        resources: Default::default(),
    }
}

#[test]
fn draft_validation_uses_the_feature_distance_rules_without_edits() {
    let snapshot = document_with_depth();
    for source in ["8", "8 mm", "1 mm + 2 mm", "depth", "depth * 2"] {
        assert!(
            validate_extrude_distance(&snapshot, source).is_ok(),
            "{source:?}"
        );
    }
    for source in [
        "",
        "0",
        "-1 mm",
        "2 deg",
        "angle",
        "missing",
        "angle * 2",
        "missing * 2",
        "depth * 0",
    ] {
        assert!(
            validate_extrude_distance(&snapshot, source).is_err(),
            "{source:?}"
        );
    }
    assert!(matches!(
        distance(&snapshot, "depth"),
        Ok(DatumLength::Parameter(1))
    ));
    assert!((evaluated_extrude_distance(&snapshot, "depth * 2").unwrap() - 1.6).abs() < 1e-12);
    assert_eq!(snapshot.parameters.ids(), &[1, 2]);
}

#[test]
fn through_all_extent_accepts_taper_and_round_trips_recipe() {
    let snapshot = document_with_depth();
    let (taper, owned) = length::parse_taper(&snapshot, "-60 deg").unwrap();
    assert!(taper.is_some());
    assert_eq!(owned.as_deref(), Some("-60 deg"));
    let (param_taper, param_owned) = length::parse_taper(&snapshot, "angle").unwrap();
    assert!(param_taper.is_some());
    assert!(param_owned.is_none());

    let selection = SketchPrismSelection {
        outer: vec![
            oblikovati_model::feature::sketch_prism::SketchDirectedCurve {
                curve: oblikovati_model::sketch::SketchEntityId(1),
                reversed: false,
            },
        ],
        holes: Vec::new(),
    };
    let document = "11111111-2222-3333-4444-555555555555".parse().unwrap();
    let target_key = oblikovati_model::identity::sketch_prism_reference_name(
        document,
        FeatureId(1),
        DocumentSketchId(1),
        oblikovati_model::identity::SketchPrismReferenceRole::Body,
    )
    .unwrap();
    let def = SketchPrismDefinition::between_planes(
        DocumentSketchId(1),
        selection,
        SketchPrismExtent::ThroughAll {
            direction: oblikovati_model::feature::sketch_prism::ThroughAllDirection::Negative,
        },
    )
    .unwrap()
    .with_taper(taper)
    .unwrap()
    .with_cut_target(target_key)
    .unwrap();
    let recipe = def.recipe();
    assert_eq!(recipe.taper, taper);
    let restored = SketchPrismDefinition::from_recipe(&recipe).unwrap();
    assert_eq!(restored.taper(), def.taper());
}
