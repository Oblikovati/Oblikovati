// SPDX-License-Identifier: GPL-2.0-only
//! Tier-2 contract tests for `ParameterWireService` and interval expression evaluation.

use oblikovati_api::{types::USER_PARAM, wire::*};
use oblikovati_foundation::{Dimension, Enclosure, UnitsOfMeasure};
use oblikovati_parameters::{
    ConditionalValue, Expression, ParameterSheet, ParameterVocabulary, ParameterWireService,
};

#[test]
fn parameter_wire_service_and_interval_evaluation_cover_all_queries_and_edits() {
    let mut sheet = ParameterSheet::new(UnitsOfMeasure::default());
    let mut next_id = 1u64;
    let mut alloc = || {
        let id = next_id;
        next_id += 1;
        Ok(id)
    };

    let added = ParameterWireService::add(
        &mut sheet,
        &mut alloc,
        ParameterSetArgs {
            name: "width".into(),
            expression: "10 mm".into(),
            ..Default::default()
        },
    )
    .unwrap();
    assert_eq!(added.name, "width");

    ParameterWireService::add(
        &mut sheet,
        &mut alloc,
        ParameterSetArgs {
            name: "height".into(),
            expression: "width * 2".into(),
            ..Default::default()
        },
    )
    .unwrap();
    ParameterWireService::add(
        &mut sheet,
        &mut alloc,
        ParameterSetArgs {
            name: "flag".into(),
            value_type: "boolean".into(),
            expression: "true".into(),
            ..Default::default()
        },
    )
    .unwrap();
    assert!(ParameterWireService::boolean_literal("true").unwrap());
    assert!(!ParameterWireService::boolean_literal("false").unwrap());

    assert_eq!(
        ParameterWireService::list(&sheet)
            .unwrap()
            .parameters
            .unwrap()
            .len(),
        3
    );
    assert_eq!(
        ParameterWireService::get(
            &sheet,
            ParameterNameArgs {
                name: "height".into()
            }
        )
        .unwrap()
        .name,
        "height"
    );
    assert_eq!(
        ParameterWireService::neighbors(
            &sheet,
            ParameterNameArgs {
                name: "height".into()
            },
            true
        )
        .unwrap()
        .names
        .unwrap(),
        vec!["width"]
    );
    assert_eq!(
        ParameterWireService::neighbors(
            &sheet,
            ParameterNameArgs {
                name: "width".into()
            },
            false
        )
        .unwrap()
        .names
        .unwrap(),
        vec!["height"]
    );

    let detail = ParameterWireService::detail(
        &sheet,
        ParameterNameArgs {
            name: "width".into(),
        },
    )
    .unwrap();
    assert!(detail.in_use);

    // Edit operations: set, update, tolerance, choices, sweep, settings, units, groups, rename, convert, export/import, delete.
    ParameterWireService::set(
        &mut sheet,
        ParameterSetArgs {
            name: "width".into(),
            expression: "15 mm".into(),
            ..Default::default()
        },
    )
    .unwrap();
    ParameterWireService::update(
        &mut sheet,
        ParameterUpdateArgs {
            name: "width".into(),
            comment: Some(Box::new("main width".into())),
            is_key: Some(Box::new(true)),
            ..Default::default()
        },
    )
    .unwrap();
    ParameterWireService::apply_tolerance(
        &mut sheet,
        ParameterToleranceArgs {
            name: "width".into(),
            mode: "symmetric".into(),
            upper: "0.1 mm".into(),
            lower: "-0.1 mm".into(),
            ..Default::default()
        },
    )
    .unwrap();
    ParameterWireService::replace_choices(
        &mut sheet,
        ParameterExpressionListArgs {
            name: "width".into(),
            expressions: Some(vec!["15 mm".into(), "20 mm".into()]),
            allow_custom_values: true,
            ..Default::default()
        },
    )
    .unwrap();
    let sweep = ParameterWireService::sweep_choices(
        &mut sheet,
        ParameterSweepArgs {
            model_value_type: "upper".into(),
        },
    )
    .unwrap();
    assert!(sweep.affected >= 1);

    let grp = ParameterWireService::group_add(
        &mut sheet,
        ParameterGroupAddArgs {
            internal_name: "dims".into(),
            display_name: "Dims".into(),
            ..Default::default()
        },
    )
    .unwrap();
    assert_eq!(grp.display_name, "Dims");
    ParameterWireService::group_rename(
        &mut sheet,
        ParameterGroupDisplayNameArgs {
            internal_name: "dims".into(),
            display_name: "Dimensions".into(),
        },
    )
    .unwrap();
    ParameterWireService::group_membership(
        &mut sheet,
        ParameterGroupMemberArgs {
            internal_name: "dims".into(),
            parameter: "height".into(),
        },
        true,
    )
    .unwrap();
    assert_eq!(
        ParameterWireService::groups(&sheet)
            .unwrap()
            .groups
            .unwrap()
            .len(),
        1
    );
    ParameterWireService::group_delete(
        &mut sheet,
        ParameterGroupDeleteArgs {
            internal_name: "dims".into(),
            delete_parameters: false,
        },
    )
    .unwrap();

    ParameterWireService::apply_settings(
        &mut sheet,
        ParameterSettingsUpdateArgs {
            dimension_display_type: Some(Box::new("expression".into())),
            ..Default::default()
        },
    )
    .unwrap();
    assert_eq!(
        ParameterWireService::settings(&sheet)
            .unwrap()
            .dimension_display_type,
        "expression"
    );

    let uinfo = ParameterWireService::apply_units(
        &mut sheet,
        SetDocumentUnitsArgs {
            length_unit: Some(Box::new("mm".into())),
            ..Default::default()
        },
    )
    .unwrap();
    assert_eq!(uinfo.length_unit, "mm");

    // XML export + import round-trip.
    let exported = ParameterWireService::export(&sheet).unwrap();
    let mut imported_sheet = ParameterSheet::new(UnitsOfMeasure::default());
    let mut import_id = 100u64;
    let mut alloc2 = || {
        let id = import_id;
        import_id += 1;
        Ok(id)
    };
    let imp = ParameterWireService::import(
        &mut imported_sheet,
        &mut alloc2,
        ParameterImportArgs { xml: exported.xml },
    )
    .unwrap();
    assert!(imp.added >= 1);

    // dispatch_query coverage across all read methods.
    for (method, req) in [
        (METHOD_PARAMETERS_LIST, "{}"),
        (METHOD_PARAMETERS_GET, r#"{"name":"width"}"#),
        (METHOD_PARAMETERS_GET_DETAIL, r#"{"name":"width"}"#),
        (METHOD_PARAMETERS_GET_SETTINGS, "{}"),
        (METHOD_PARAMETERS_GROUPS_LIST, "{}"),
        (METHOD_PARAMETERS_EXPORT, "{}"),
        (METHOD_PARAMETERS_DRIVEN_BY, r#"{"name":"height"}"#),
        (METHOD_PARAMETERS_DEPENDENTS, r#"{"name":"width"}"#),
        (METHOD_DOCUMENTS_GET_UNITS, "{}"),
        (
            METHOD_UNITS_CONVERT,
            r#"{"value":10.0,"from":"mm","to":"cm"}"#,
        ),
        (METHOD_UNITS_GET_TYPE_FROM_STRING, r#"{"unitString":"mm"}"#),
        (
            METHOD_UNITS_GET_STRING_FROM_TYPE,
            r#"{"unitsType":"length"}"#,
        ),
        (
            METHOD_UNITS_GET_STRING_FROM_VALUE,
            r#"{"value":2.0,"unitsType":"length"}"#,
        ),
        (
            METHOD_UNITS_GET_PRECISE_STRING_FROM_VALUE,
            r#"{"value":2.0,"unitsType":"length"}"#,
        ),
        (
            METHOD_UNITS_GET_VALUE_FROM_EXPRESSION,
            r#"{"expression":"width + 5 mm","unitsType":"length"}"#,
        ),
        (
            METHOD_UNITS_GET_DATABASE_UNITS_FROM_EXPRESSION,
            r#"{"expression":"width"}"#,
        ),
        (
            METHOD_UNITS_IS_EXPRESSION_VALID,
            r#"{"expression":"width + 5 mm","unitsType":"length"}"#,
        ),
        (
            METHOD_UNITS_COMPATIBLE_UNITS,
            r#"{"expression":"width","unitsType":"length"}"#,
        ),
        (
            METHOD_UNITS_GET_DRIVING_PARAMETERS,
            r#"{"expression":"width * 2"}"#,
        ),
        (
            METHOD_UNITS_GET_LOCALE_CORRECTED_EXPRESSION,
            r#"{"expression":"10 mm"}"#,
        ),
    ] {
        assert!(
            ParameterWireService::dispatch_query(&sheet, method, req.as_bytes()).is_ok(),
            "dispatch_query failed for {method}"
        );
    }
    assert!(ParameterWireService::dispatch_query(&sheet, "unknown.method", b"{}").is_err());

    // Rename, convert, delete.
    ParameterWireService::rename(
        &mut sheet,
        ParameterRenameArgs {
            name: "flag".into(),
            new_name: "enabled".into(),
        },
    )
    .unwrap();
    ParameterWireService::convert(
        &mut sheet,
        ParameterConvertArgs {
            name: "height".into(),
            target_kind: "reference".into(),
        },
    )
    .unwrap();
    ParameterWireService::delete(
        &mut sheet,
        ParameterNameArgs {
            name: "enabled".into(),
        },
    )
    .unwrap();

    // Conditional interval evaluation + ParameterVocabulary sanity check.
    let iv = Expression::evaluate_interval("width + 5 mm", sheet.units(), |name| {
        assert_eq!(name, "width");
        Ok(ConditionalValue {
            bounds: Enclosure::new([1.5, 1.5]).unwrap(),
            dimension: Dimension::Length,
        })
    })
    .unwrap();
    assert_eq!(iv.dimension, Dimension::Length);
    assert!(iv.bounds.bounds()[0] <= 2.0 && iv.bounds.bounds()[1] >= 2.0);
    assert_eq!(ParameterVocabulary::kind_name(USER_PARAM), Some("user"));
}
