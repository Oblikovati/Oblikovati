// SPDX-License-Identifier: GPL-2.0-only
//! Tier-2 contract tests for `ManageParametersSlice`, `ParameterCodec`, and `ParameterWireService`.

use oblikovati_api::{
    types::{
        BASE_ENVIRONMENT, DISPLAY_FORMAT_ARCHITECTURAL, DISPLAY_FORMAT_DECIMAL,
        DISPLAY_FORMAT_FRACTIONAL, MODEL_PARAM, TOLERANCE_SYMMETRIC, USER_PARAM,
    },
    wire::*,
};
use oblikovati_command_core::{
    CatalogState, CommandCatalog, CommandRepl, CommandSlice, CommandToken, KeyboardRouter,
    PanelValue, ToolLaunchMode, ToolPick, ToolStepOutcome,
};
use oblikovati_foundation::{AngleFormat, Dimension, DocumentKind, FeatureId, UnitsOfMeasure};
use oblikovati_parameters::{ManageParametersSlice, ParameterCodec, ParameterSheet};
use oblikovati_storage::RawDocumentPackage;

#[test]
fn manage_parameters_slice_registers_and_executes_tool_and_wire_endpoints() {
    let slice = ManageParametersSlice;
    let mut catalog = CommandCatalog::new();
    let mut router = KeyboardRouter::with_canonical_defaults();
    catalog.register_slice(&slice).unwrap();
    router.register_slice(&slice).unwrap();

    assert!(catalog.get("Manage.Parameters").is_some());
    assert!(!slice.ui_panel_spec().into_option().unwrap().is_valid());
    assert_eq!(
        slice
            .command_bar_grammar()
            .into_option()
            .unwrap()
            .primary_word,
        "PARAMETERS"
    );

    // RequiresActiveDocument availability predicate enforced by CommandCatalog.
    catalog.set_catalog_state(CatalogState {
        has_active_document: false,
        active_document_kind: None,
        active_environment: BASE_ENVIRONMENT,
        has_selection: false,
    });
    assert!(
        catalog
            .execute(&ExecuteCommandArgs {
                id: "Manage.Parameters".into(),
            })
            .is_err()
    );
    catalog.set_catalog_state(CatalogState::default());
    assert!(
        catalog
            .execute(&ExecuteCommandArgs {
                id: "Manage.Parameters".into(),
            })
            .is_ok()
    );

    // Canonical WireEndpoints on CommandSlice: 4 pure stateless + 37 host-stateful routes.
    let endpoints = slice.wire_handler().into_option().unwrap();
    assert_eq!(endpoints.len(), 41);
    assert_eq!(endpoints.iter().filter(|e| e.is_stateless()).count(), 4);
    assert_eq!(endpoints.iter().filter(|e| e.is_mutating()).count(), 20);
    assert!(endpoints.iter().any(|e| e.method == METHOD_PARAMETERS_ADD));
    assert!(endpoints.iter().any(|e| e.method == METHOD_PARAMETERS_SET));
    assert!(
        endpoints
            .iter()
            .any(|e| e.method == METHOD_PARAMETERS_DELETE)
    );
    assert!(
        endpoints
            .iter()
            .any(|e| e.method == METHOD_PARAMETERS_IMPORT)
    );
    assert!(
        endpoints
            .iter()
            .any(|e| e.method == METHOD_DOCUMENTS_SET_UNITS)
    );
    assert!(
        endpoints[0]
            .invoke(r#"{"value":10.0,"from":"mm","to":"cm"}"#)
            .unwrap()
            .contains("1.0")
    );
    assert!(
        endpoints[1]
            .invoke(r#"{"unitString":"mm"}"#)
            .unwrap()
            .contains("length")
    );
    assert!(
        endpoints[2]
            .invoke(r#"{"expression":"2 * width + height"}"#)
            .unwrap()
            .contains("width")
    );
    assert!(
        endpoints[3]
            .invoke(r#"{"expression":"10 mm"}"#)
            .unwrap()
            .contains("10 mm")
    );
    // Host-stateful query and command endpoints fail closed without active host state.
    assert!(
        endpoints
            .iter()
            .find(|e| e.method == METHOD_PARAMETERS_LIST)
            .unwrap()
            .invoke("{}")
            .is_err()
    );
    assert!(
        endpoints
            .iter()
            .find(|e| e.method == METHOD_PARAMETERS_ADD)
            .unwrap()
            .invoke("{}")
            .is_err()
    );

    // Headless InteractiveTool Create + Edit modes + live panel validation + CommandRepl integration.
    let mut create_tool = slice
        .start_tool(ToolLaunchMode::Create)
        .into_option()
        .unwrap();
    assert_eq!(create_tool.command_id(), "Manage.Parameters");
    assert!(!create_tool.panel_spec().is_valid());
    assert!(matches!(
        create_tool.on_enter(),
        ToolStepOutcome::Rejected { .. }
    ));
    assert!(matches!(
        create_tool.on_viewport_pick(ToolPick::Point2D([0.0, 0.0])),
        ToolStepOutcome::Rejected { .. }
    ));
    assert!(matches!(
        create_tool.on_panel_edit("name", PanelValue::Text("width".into())),
        ToolStepOutcome::Continue { .. }
    ));
    assert!(create_tool.panel_spec().is_valid());
    assert!(matches!(
        create_tool.on_panel_edit("equation", PanelValue::Expression("1 +".into())),
        ToolStepOutcome::Continue { .. }
    ));
    assert!(matches!(
        create_tool.on_enter(),
        ToolStepOutcome::Rejected { .. }
    ));
    assert!(matches!(
        create_tool.on_panel_edit("equation", PanelValue::Expression("25 mm".into())),
        ToolStepOutcome::Continue { .. }
    ));
    assert!(matches!(
        create_tool.on_panel_edit("unknown", PanelValue::Text("x".into())),
        ToolStepOutcome::Rejected { .. }
    ));
    assert!(matches!(
        create_tool.on_command_token(&CommandToken::Value(1.0)),
        ToolStepOutcome::Rejected { .. }
    ));
    assert!(matches!(
        create_tool.on_command_token(&CommandToken::Keyword("Units".into())),
        ToolStepOutcome::Continue { .. }
    ));
    assert!(matches!(
        create_tool.on_command_token(&CommandToken::Keyword("Done".into())),
        ToolStepOutcome::Committed { .. }
    ));

    let mut edit_tool = slice
        .start_tool(ToolLaunchMode::Edit {
            target_id: FeatureId::new(3).unwrap(),
        })
        .into_option()
        .unwrap();
    assert!(edit_tool.prompt().contains("Edit"));
    assert!(matches!(
        edit_tool.on_escape(),
        ToolStepOutcome::Cancelled { .. }
    ));

    let mut repl = CommandRepl::new(catalog);
    repl.register_tool_factory("Manage.Parameters", || {
        ManageParametersSlice
            .start_tool(ToolLaunchMode::Create)
            .into_option()
            .unwrap()
    });
    // Starting with blank parameter name rejects Done until valid state is provided; escape cancels.
    let res = repl.submit(&SubmitCommandLineArgs {
        line: "FX Done".into(),
    });
    assert!(res.awaiting);
    let cancelled = repl.escape();
    assert!(!cancelled.awaiting);
}

#[test]
fn parameter_codec_round_trips_schema_2_and_3_units_reservations_groups_and_tolerances() {
    let mut units = UnitsOfMeasure::default();
    units.set_preferred(Dimension::Length, "mm").unwrap();
    let mut opts = units.display_options();
    opts.length_precision = 4;
    opts.length_format = DISPLAY_FORMAT_DECIMAL;
    opts.angle_format = AngleFormat::DegreesMinutesSeconds;
    units.set_display_options(opts).unwrap();

    let mut sheet = ParameterSheet::new(units.clone());
    sheet
        .insert_expression(1, "width", MODEL_PARAM, "20 mm")
        .unwrap();
    sheet
        .insert_expression(2, "height", USER_PARAM, "width * 2")
        .unwrap();
    sheet.insert_text(3, "finish", "anodized").unwrap();
    sheet.insert_boolean(4, "plated", true).unwrap();
    sheet
        .set_tolerance(
            1,
            oblikovati_api::types::Tolerance {
                type_: TOLERANCE_SYMMETRIC,
                upper: 0.02,
                lower: -0.02,
                ..Default::default()
            },
        )
        .unwrap();
    sheet
        .set_expression_list(2, vec!["20 mm".into(), "40 mm".into()], true)
        .unwrap();
    sheet.add_group("g1", "Core", "").unwrap();
    sheet.add_to_group(1, "g1").unwrap();
    sheet.add_to_group(2, "g1").unwrap();

    let base = RawDocumentPackage::empty(DocumentKind::Part, "Bracket");
    let with_params = ParameterCodec::with_parameters(&base, &sheet, units.clone()).unwrap();
    let with_res = ParameterCodec::with_parameter_reservations(&with_params, &sheet, 10).unwrap();
    let with_derived = ParameterCodec::with_derived_reservations(&with_res, 5).unwrap();

    let encoded = with_derived.encode().unwrap();
    let decoded = RawDocumentPackage::decode(&encoded).unwrap();
    let restored = ParameterCodec::restore_document_parameters(&decoded).unwrap();
    assert_eq!(restored.parameters.ids(), &[1, 2, 3, 4]);
    assert_eq!(restored.ids.high_water(), 10);
    assert_eq!(restored.derived_high_water, 5);
    assert_eq!(restored.parameters.groups().len(), 1);
    assert_eq!(
        ParameterCodec::document_units(&decoded)
            .unwrap()
            .preferred_name(Dimension::Length),
        "mm"
    );

    // Reservation marks are strictly monotonic.
    assert!(ParameterCodec::with_parameter_reservations(&decoded, &sheet, 3).is_err());
    assert!(ParameterCodec::with_derived_reservations(&decoded, 2).is_err());

    // Preserved working scale refuses silent rescaling of an existing model.
    let rescaled = UnitsOfMeasure::default().with_working_scale(2.54).unwrap();
    assert!(ParameterCodec::require_preserved_scale(&decoded, &rescaled).is_err());

    // Alternate display formats round-trip cleanly.
    for fmt in [DISPLAY_FORMAT_FRACTIONAL, DISPLAY_FORMAT_ARCHITECTURAL] {
        let mut u = UnitsOfMeasure::default();
        let mut d = u.display_options();
        d.length_format = fmt;
        u.set_display_options(d).unwrap();
        let pkg = RawDocumentPackage::empty(DocumentKind::Part, "Fmt");
        let empty = ParameterSheet::new(u.clone());
        let saved = ParameterCodec::with_parameters(&pkg, &empty, u).unwrap();
        assert_eq!(
            ParameterCodec::document_units(&saved)
                .unwrap()
                .display_options()
                .length_format,
            fmt
        );
    }

    // Schema 2 rejects builtIn/expressionContext fields.
    let bad_schema2 = RawDocumentPackage::decode(
        b"schemaVersion: 2\ndocumentType: 1\nmodel:\n  parameters:\n    - name: d0\n      kind: model\n      expression: 10 mm\n      builtIn: true\n",
    )
    .unwrap();
    assert!(ParameterCodec::restore_document_parameters(&bad_schema2).is_err());
}
