// SPDX-License-Identifier: GPL-2.0-only
//! Tier-2 vertical-slice registration, discoverability, alias, shortcut, and wire contracts.
#![allow(unused_crate_dependencies)]

use oblikovati_api::types::SKETCH_ENVIRONMENT;
use oblikovati_api::wire::{ExecuteCommandArgs, SearchCommandsArgs, SubmitCommandLineArgs};
use oblikovati_command_core::{
    BindingScope, CatalogState, CommandCatalog, CommandRepl, CommandSlice, CustomViewId,
    FeatureSlice, KeyInputEvent, KeyModifiers, KeyboardRouter, PanelControlSpec, PhysicalKey,
    RouteDecision, RouterContext, ToolLaunchMode,
};
use oblikovati_foundation::FeatureId;
use oblikovati_sketch::{
    Sketch2D, SketchConstraintKind, SketchConstraintRecipe, SketchConstraintSlice,
    SketchEvalContext, SketchId, SketchPlane, SketchToolKind, SketchToolRecipe, SketchToolSlice,
    register_sketch_bindings, register_sketch_slices,
};

fn sketch_state() -> CatalogState {
    CatalogState {
        has_active_document: true,
        active_environment: SKETCH_ENVIRONMENT,
        has_selection: false,
    }
}

fn setup_registry() -> (CommandCatalog, CommandRepl, KeyboardRouter) {
    let mut catalog = CommandCatalog::new();
    let mut repl = CommandRepl::new(CommandCatalog::new());
    let mut router = KeyboardRouter::new();
    catalog.set_catalog_state(sketch_state());
    repl.catalog_mut().set_catalog_state(sketch_state());
    register_sketch_slices(&mut catalog, &mut repl).expect("register sketch slices");
    register_sketch_bindings(&mut router).expect("register sketch bindings");
    (catalog, repl, router)
}

#[test]
fn all_tools_and_constraints_are_searchable_executable_and_wire_honest() {
    let (catalog, _, _) = setup_registry();
    let required_ids = [
        "Sketch.Line",
        "Sketch.MidpointLine",
        "Sketch.Rectangle",
        "Sketch.Circle",
        "Sketch.Ellipse",
        "Sketch.Polygon",
        "Sketch.Slot",
        "Sketch.Spline",
        "Sketch.Offset",
        "Sketch.Split",
        "Sketch.ProjectGeometry",
        "Sketch.Fillet",
        "Sketch.Text",
        "Sketch.Dimension",
    ];
    for id in required_ids {
        let found = catalog.search(&SearchCommandsArgs { query: id.into() });
        assert!(
            found
                .commands
                .as_deref()
                .unwrap_or_default()
                .iter()
                .any(|item| item.id == id),
            "missing {id}"
        );
        let exec = catalog
            .execute(&ExecuteCommandArgs { id: id.into() })
            .expect("command executes in sketch env");
        assert_eq!(exec.command_id, id);
    }
    for &kind in SketchToolKind::ALL {
        let slice = SketchToolSlice::new(kind);
        let endpoints = slice.wire_handler().into_option().expect("wire endpoints");
        assert!(!endpoints.is_empty());
        for ep in endpoints {
            assert!(ep.method.starts_with("sketch."));
            assert!(ep.invoke("{}").is_err(), "host command must fail closed");
        }
    }
    for &kind in SketchConstraintKind::ALL {
        let slice = SketchConstraintSlice::new(kind);
        let endpoints = slice.wire_handler().into_option().expect("wire endpoints");
        assert!(!endpoints.is_empty());
        for ep in endpoints {
            assert!(ep.method.starts_with("sketch."));
            assert!(ep.invoke("{}").is_err(), "host command must fail closed");
        }
    }
}

#[test]
fn command_line_aliases_and_active_tool_tangent_arc_shortcut_work() {
    let (_, mut repl, router) = setup_registry();
    for alias in [
        "L", "ML", "REC", "C", "EL", "DIM", "POL", "SLOT", "SPL", "OFF", "BR", "PROJ", "FIL", "TXT",
    ] {
        let res = repl.submit(&SubmitCommandLineArgs { line: alias.into() });
        assert!(
            res.error.is_empty(),
            "alias {alias} should launch tool: {res:?}"
        );
        assert!(repl.active_tool().is_some(), "alias {alias} activates tool");
        let _ = repl.escape();
    }
    let ctx = RouterContext {
        active_environment: SKETCH_ENVIRONMENT,
        active_tool: Some("Sketch.Line".into()),
        ..Default::default()
    };
    let event = KeyInputEvent {
        key: PhysicalKey::A,
        modifiers: KeyModifiers {
            alt: true,
            ..Default::default()
        },
        text: None,
        pressed: true,
        repeat: false,
    };
    let decision = router.route(&event, &ctx);
    assert!(matches!(
        decision,
        RouteDecision::InvokeOperation {
            ref operation_id,
            scope: BindingScope::ActiveTool(_),
            ..
        } if operation_id == "Sketch.Line.TangentArc"
    ));
}

#[test]
fn sketch_text_exposes_rich_text_custom_view_and_all_codecs_roundtrip() {
    let text_panel = SketchToolSlice::new(SketchToolKind::Text)
        .ui_panel_spec()
        .into_option()
        .expect("text panel");
    let has_rich = text_panel.sections.iter().any(|sec| {
        sec.controls.iter().any(|ctrl| {
            matches!(
                ctrl,
                PanelControlSpec::CustomView { view_id, .. }
                    if *view_id == CustomViewId("SketchRichText".into())
            )
        })
    });
    assert!(
        has_rich,
        "Sketch.Text must provide CustomViewId(SketchRichText)"
    );

    let mut sketch = Sketch2D::new(SketchId(1), "Roundtrip", SketchPlane::xy());
    let fid1 = FeatureId::new(1).unwrap();
    let fid2 = FeatureId::new(2).unwrap();
    for &kind in SketchToolKind::ALL {
        let slice = SketchToolSlice::new(kind);
        let codec = slice.codec().into_option().expect("tool codec");
        let recipe = SketchToolRecipe::default_for(kind);
        let bytes = codec.encode_recipe(&recipe).expect("encode tool");
        let decoded = codec.decode_recipe(&bytes).expect("decode tool");
        assert_eq!(decoded, recipe);
        assert!(slice.start_tool(ToolLaunchMode::Create).is_provided());
        let mut ctx = SketchEvalContext {
            sketch: &mut sketch,
            parameters: None,
        };
        let out = slice
            .evaluate(fid1, &recipe, &mut ctx)
            .into_option()
            .expect("eval surface")
            .expect("tool eval succeeds");
        assert!(!out.created_entity_ids.is_empty());
    }
    let wrong_tool = SketchToolSlice::new(SketchToolKind::Line);
    let mut ctx = SketchEvalContext {
        sketch: &mut sketch,
        parameters: None,
    };
    assert!(
        wrong_tool
            .evaluate(
                fid2,
                &SketchToolRecipe::default_for(SketchToolKind::Circle),
                &mut ctx
            )
            .into_option()
            .unwrap()
            .is_err()
    );
    let dim_slice = SketchConstraintSlice::new(SketchConstraintKind::GeneralDimension);
    let ccodec = dim_slice.codec().into_option().expect("constraint codec");
    let crecipe = SketchConstraintRecipe {
        kind: SketchConstraintKind::GeneralDimension,
        first_id: 1,
        second_id: 2,
        fix_position: None,
        value: 12.0,
        parameter_id: None,
        driven: false,
    };
    let cbytes = ccodec.encode_recipe(&crecipe).expect("encode constraint");
    assert_eq!(ccodec.decode_recipe(&cbytes).unwrap(), crecipe);
}
