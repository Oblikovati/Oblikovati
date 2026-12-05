// SPDX-License-Identifier: GPL-2.0-only
//! Tier-2 contract tests for scalar expression contexts, collection settings,
//! parameter vocabulary, derived tables, and schema-3 codec diagnostics.

use oblikovati_api::{
    types::{
        ACTION_NONE, DIMENSION_DISPLAY_EXPRESSION, DIMENSION_DISPLAY_NAME,
        DIMENSION_DISPLAY_PRECISE_VALUE, DIMENSION_DISPLAY_TOLERANCE, DIMENSION_DISPLAY_VALUE,
        DISPLAY_FORMAT_DECIMAL, DISPLAY_FORMAT_FRACTIONAL, MODEL_PARAM, MODEL_VALUE_MEDIAN,
        MODEL_VALUE_NOMINAL, MODEL_VALUE_UPPER, TOLERANCE_LIMIT_LINEAR, TOLERANCE_SYMMETRIC,
        USER_PARAM,
    },
    wire::{DerivedParameterTableDeleteArgs, ParameterImportArgs, ParameterSettingsUpdateArgs},
};
use oblikovati_foundation::{Dimension, DocumentKind, Quantity, UnitsOfMeasure};
use oblikovati_parameters::{
    CollectionSettings, DimensionExpressionContext, ParameterCodec, ParameterSheet,
    ParameterVocabulary, ParameterWireService, StandardToleranceRow,
};
use oblikovati_storage::RawDocumentPackage;
use std::collections::BTreeMap;

fn from_json<T: serde::de::DeserializeOwned>(raw: &str) -> T {
    serde_json::from_str(raw).unwrap()
}

#[test]
fn scalar_expression_context_display_and_codec_schema3_round_trip() {
    let mut sheet = ParameterSheet::new(UnitsOfMeasure::default());
    sheet
        .insert_expression(1, "width", USER_PARAM, "20 mm")
        .unwrap();
    sheet
        .insert_scalar_expression(2, "depth", "width / 2 + 5", Dimension::Length)
        .unwrap();
    sheet
        .insert_scalar_expression(3, "plain", "12", Dimension::Length)
        .unwrap();

    // Scalar editor expression promotes unitless literals and preserves formulas.
    let editor_plain = sheet
        .scalar_editor_expression(3, Dimension::Length)
        .unwrap();
    assert!(editor_plain.contains("mm") || editor_plain.contains("cm"));
    let editor_formula = sheet
        .scalar_editor_expression(2, Dimension::Length)
        .unwrap();
    assert!(editor_formula.contains("width"));

    // Context validation passes on matching units.
    let ctx =
        DimensionExpressionContext::new(&UnitsOfMeasure::default(), Dimension::Length).unwrap();
    ctx.validate(&UnitsOfMeasure::default()).unwrap();

    // Round-trip schema-3 scalar expression context + derived table + settings through ParameterCodec.
    let settings = CollectionSettings {
        linear_dimension_precision: 4,
        angular_dimension_precision: 3,
        linear_standard_tolerance: "0.1=0.5;0.12=0.1;0.123=0.05".into(),
        angular_standard_tolerance: "0=1 deg;0.1=0.5 deg".into(),
        use_standard_tolerances: true,
        export_standard_tolerances: true,
        dimension_display_type: DIMENSION_DISPLAY_EXPRESSION,
        display_parameter_as_expression: true,
    };
    sheet.set_settings(settings.clone()).unwrap();

    let source = BTreeMap::from([("module".to_owned(), Quantity::new(0.2, Dimension::Length))]);
    let new_ids = BTreeMap::from([("module".to_owned(), 4_u64)]);
    sheet
        .add_derived_table(7, "gear.obk", &["module".into()], &source, &new_ids)
        .unwrap();
    sheet
        .restore_derived_failure(7, Some(&["module".into()]))
        .unwrap();
    sheet.restore_derived_failure(7, None).unwrap();

    let pkg = RawDocumentPackage::empty(DocumentKind::Part, "Schema3Part");
    let saved = ParameterCodec::with_parameters(&pkg, &sheet, UnitsOfMeasure::default()).unwrap();
    let encoded = saved.encode().unwrap();
    let decoded = RawDocumentPackage::decode(&encoded).unwrap();
    let restored = ParameterCodec::restore_document_parameters(&decoded).unwrap();

    assert_eq!(restored.parameters.settings(), &settings);
    assert_eq!(restored.parameters.derived_tables().len(), 1);
    assert!(
        sheet
            .changed_evaluated_parameters(&restored.parameters)
            .is_some()
    );
    let mut extended = sheet.clone();
    extended
        .insert_expression(5, "extra", USER_PARAM, "5 mm")
        .unwrap();
    assert_eq!(
        sheet
            .appended_unchanged_parameters(&extended)
            .unwrap()
            .len(),
        1
    );

    // Exercise wire derived-table, settings, group, tolerance, choice, units, and exchange endpoints.
    let mut alloc = restored.ids;
    let mut live = restored.parameters;
    let settings_req: ParameterSettingsUpdateArgs = from_json(
        r#"{"linearDimensionPrecision":2,"angularDimensionPrecision":1,"useStandardTolerances":false,"dimensionDisplayType":"value"}"#,
    );
    ParameterWireService::apply_settings(&mut live, settings_req).unwrap();
    ParameterWireService::derived_delete(&mut live, DerivedParameterTableDeleteArgs { id: 7 })
        .unwrap();
    assert!(live.derived_tables().is_empty());

    let grp = ParameterWireService::group_add(
        &mut live,
        from_json(r#"{"displayName":"Chassis","internalName":"chassis"}"#),
    )
    .unwrap();
    ParameterWireService::group_rename(
        &mut live,
        from_json(&format!(
            r#"{{"internalName":{:?},"displayName":"Frame"}}"#,
            grp.internal_name
        )),
    )
    .unwrap();
    ParameterWireService::group_membership(
        &mut live,
        from_json(&format!(
            r#"{{"internalName":{:?},"parameter":"width"}}"#,
            grp.internal_name
        )),
        true,
    )
    .unwrap();
    ParameterWireService::group_membership(
        &mut live,
        from_json(&format!(
            r#"{{"internalName":{:?},"parameter":"width"}}"#,
            grp.internal_name
        )),
        false,
    )
    .unwrap();
    ParameterWireService::group_delete(
        &mut live,
        from_json(&format!(
            r#"{{"internalName":{:?},"deleteParameters":false}}"#,
            grp.internal_name
        )),
    )
    .unwrap();

    ParameterWireService::update(
        &mut live,
        from_json(
            r#"{"name":"width","comment":"Overall width","exposedAsProperty":true,"isKey":true}"#,
        ),
    )
    .unwrap();
    ParameterWireService::apply_tolerance(
        &mut live,
        from_json(r#"{"name":"width","mode":"symmetric","upper":"0.1 mm"}"#),
    )
    .unwrap();
    ParameterWireService::replace_choices(
        &mut live,
        from_json(
            r#"{"name":"width","expressions":["10 mm","20 mm","30 mm"],"allowCustomValues":true}"#,
        ),
    )
    .unwrap();
    ParameterWireService::apply_units(
        &mut live,
        from_json(r#"{"lengthUnit":"mm","angleUnit":"deg"}"#),
    )
    .unwrap();

    let exported = ParameterWireService::export(&live).unwrap();
    let mut next_id = || {
        alloc
            .allocate()
            .map_err(|err| oblikovati_api::Error(err.to_string()))
    };
    ParameterWireService::import(
        &mut live,
        &mut next_id,
        ParameterImportArgs { xml: exported.xml },
    )
    .unwrap();
}

#[test]
fn parameter_vocabulary_and_settings_helpers_cover_all_tables() {
    assert!(!ParameterVocabulary::PRECISION_NAMES.is_empty());
    assert_eq!(ParameterVocabulary::TOLERANCE_NAMES.len(), 14);
    assert_eq!(
        ParameterVocabulary::display_name(DISPLAY_FORMAT_DECIMAL),
        Some("decimal")
    );
    assert_eq!(
        ParameterVocabulary::display_name(DISPLAY_FORMAT_FRACTIONAL),
        Some("fractional")
    );
    assert_eq!(
        ParameterVocabulary::selection_name(MODEL_VALUE_NOMINAL),
        Some("nominal")
    );
    assert_eq!(
        ParameterVocabulary::selection_name(MODEL_VALUE_UPPER),
        Some("upper")
    );
    assert_eq!(
        ParameterVocabulary::selection_name(MODEL_VALUE_MEDIAN),
        Some("median")
    );
    assert!(ParameterVocabulary::action_names(ACTION_NONE).is_empty());
    assert_eq!(ParameterVocabulary::kind_name(MODEL_PARAM), Some("model"));
    assert_eq!(ParameterVocabulary::kind_name(USER_PARAM), Some("user"));

    for mode in [
        DIMENSION_DISPLAY_VALUE,
        DIMENSION_DISPLAY_NAME,
        DIMENSION_DISPLAY_EXPRESSION,
        DIMENSION_DISPLAY_TOLERANCE,
        DIMENSION_DISPLAY_PRECISE_VALUE,
    ] {
        let name = ParameterVocabulary::dimension_display_name(mode).unwrap();
        assert_eq!(
            ParameterVocabulary::parse_dimension_display(name),
            Some(mode)
        );
    }

    assert!(!ParameterVocabulary::is_fit_tolerance(TOLERANCE_SYMMETRIC));
    assert!(!ParameterVocabulary::is_fit_tolerance(
        TOLERANCE_LIMIT_LINEAR
    ));
    let fit = ParameterVocabulary::resolve_fit_tolerance(20.0, 1.0, "H7", "g6").unwrap();
    let _ = ParameterVocabulary::tolerance_offset(&fit, MODEL_VALUE_UPPER);

    for p in 0..=8 {
        let label = ParameterVocabulary::precision_label(p);
        assert_eq!(ParameterVocabulary::parse_precision_label(&label), Some(p));
    }
    assert_eq!(ParameterVocabulary::precision_label(99), "0.123");

    let rows = vec![
        StandardToleranceRow {
            precision: 1,
            tolerance: "0.5".into(),
        },
        StandardToleranceRow {
            precision: 2,
            tolerance: "0.1".into(),
        },
    ];
    let formatted = ParameterVocabulary::format_standard_tolerance_rows(&rows);
    let parsed = ParameterVocabulary::parse_standard_tolerance_rows(&formatted);
    assert_eq!(parsed, rows);
    assert_eq!(
        ParameterVocabulary::standard_tolerance_for_precision(&formatted, 2).as_deref(),
        Some("0.1")
    );

    // Invalid settings are rejected atomically.
    let mut sheet = ParameterSheet::new(UnitsOfMeasure::default());
    let bad = CollectionSettings {
        linear_dimension_precision: 9,
        ..Default::default()
    };
    assert!(sheet.set_settings(bad).is_err());
}
