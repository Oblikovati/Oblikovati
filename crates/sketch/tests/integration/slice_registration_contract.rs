// SPDX-License-Identifier: GPL-2.0-only
//! Tier-2 vertical-slice registration, discoverability, alias, shortcut, and wire contracts.

use oblikovati_api::types::SKETCH_ENVIRONMENT;
use oblikovati_api::wire::{ExecuteCommandArgs, SearchCommandsArgs, SubmitCommandLineArgs};
use oblikovati_command_core::{
    BindingScope, CatalogState, CommandCatalog, CommandRepl, CommandSlice, CustomViewId,
    FeatureSlice, KeyInputEvent, KeyModifiers, KeyboardRouter, PanelControlSpec, PhysicalKey,
    RouteDecision, RouterContext, ToolLaunchMode,
};
use oblikovati_foundation::{FeatureId, UnitsOfMeasure};
use oblikovati_parameters::ParameterSheet;
use oblikovati_sketch::legacy::slices::{
    SketchConstraintRecipe, SketchEvalContext, SketchToolRecipe,
};
use oblikovati_sketch::{
    Sketch2D, SketchConstraintKind, SketchConstraintSlice, SketchToolKind, SketchToolSlice,
};

fn sketch_state() -> CatalogState {
    CatalogState {
        has_active_document: true,
        active_environment: SKETCH_ENVIRONMENT,
        has_selection: false,
        ..CatalogState::default()
    }
}

fn setup_registry() -> (CommandCatalog, CommandRepl, KeyboardRouter) {
    let mut catalog = CommandCatalog::new();
    catalog.set_catalog_state(sketch_state());
    SketchToolSlice::register_slices(&mut catalog).expect("register sketch slices into catalog");

    let mut repl_catalog = CommandCatalog::new();
    repl_catalog.set_catalog_state(sketch_state());
    SketchToolSlice::register_slices(&mut repl_catalog)
        .expect("register sketch slices into repl catalog");
    let mut repl = CommandRepl::new(repl_catalog);
    SketchToolSlice::register_tool_factories(&mut repl);

    let mut router = KeyboardRouter::new();
    SketchToolSlice::register_bindings(&mut router).expect("register sketch bindings");
    (catalog, repl, router)
}

#[test]
fn all_46_tools_and_13_constraints_are_searchable_executable_and_wire_honest() {
    assert_eq!(SketchToolKind::ALL.len(), 46);
    assert_eq!(SketchConstraintKind::ALL.len(), 13);
    let (catalog, _, _) = setup_registry();
    let required_ids = [
        "Sketch.Line",
        "Sketch.MidpointLine",
        "Sketch.Rectangle",
        "Sketch.Circle",
        "Sketch.Circle.Tangent",
        "Sketch.Arc.Tangent",
        "Sketch.Ellipse",
        "Sketch.Polygon",
        "Sketch.Slot",
        "Sketch.Slot.Overall",
        "Sketch.Slot.CenterPoint",
        "Sketch.Slot.CenterPointArc",
        "Sketch.Spline",
        "Sketch.Spline.ControlVertex",
        "Sketch.BridgeCurve",
        "Sketch.EquationCurve",
        "Sketch.Offset",
        "Sketch.Split",
        "Sketch.Trim",
        "Sketch.Extend",
        "Sketch.Mirror",
        "Sketch.Copy",
        "Sketch.Rotate",
        "Sketch.Scale",
        "Sketch.Stretch",
        "Sketch.CircularPattern",
        "Sketch.AutoDimension",
        "Sketch.Centerline",
        "Sketch.Construction",
        "Sketch.ProjectGeometry",
        "Sketch.Fillet",
        "Sketch.Text",
        "Sketch.Dimension",
        "Sketch.Coincident",
        "Sketch.Collinear",
        "Sketch.Concentric",
        "Sketch.Equal",
        "Sketch.Fix",
        "Sketch.Horizontal",
        "Sketch.Vertical",
        "Sketch.Parallel",
        "Sketch.Perpendicular",
        "Sketch.Tangent",
        "Sketch.Symmetric",
        "Sketch.Smooth",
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
fn canonical_primary_words_aliases_and_shortcuts_match_desktop_defaults() {
    let (_, mut repl, router) = setup_registry();
    for token in [
        "L",
        "ML",
        "RECTANG",
        "REC",
        "C",
        "EL",
        "DIM",
        "POL",
        "SLOT",
        "SPL",
        "OFF",
        "BREAK",
        "BR",
        "TR",
        "EX",
        "MI",
        "CO",
        "RO",
        "SC",
        "BLOCK",
        "INSERT",
        "ARRAYRECT",
        "ARRAYPOLAR",
        "PROJECT",
        "PROJ",
        "FIL",
        "TXT",
        "GCCOINCIDENT",
        "GCHORIZONTAL",
        "GCSYMMETRIC",
        "GCSMOOTH",
    ] {
        let res = repl.submit(&SubmitCommandLineArgs { line: token.into() });
        assert!(
            res.error.is_empty(),
            "token {token} should launch tool: {res:?}"
        );
        assert!(repl.active_tool().is_some(), "token {token} activates tool");
        let _ = repl.escape();
    }

    // Verify Shift+- routes to Sketch.Horizontal in Sketch environment.
    let sketch_ctx = RouterContext {
        active_environment: SKETCH_ENVIRONMENT,
        ..Default::default()
    };
    let shift_minus = KeyInputEvent {
        key: PhysicalKey::Minus,
        modifiers: KeyModifiers {
            shift: true,
            ..Default::default()
        },
        text: None,
        pressed: true,
        repeat: false,
    };
    assert!(matches!(
        router.route(&shift_minus, &sketch_ctx),
        RouteDecision::InvokeOperation { ref operation_id, .. }
            if operation_id == "Sketch.Horizontal"
    ));

    // Verify Rectangle, Fillet, Split, Offset remain unbound in defaults.
    for kind in [
        SketchToolKind::Rectangle,
        SketchToolKind::Fillet,
        SketchToolKind::Split,
        SketchToolKind::Offset,
    ] {
        let bindings = SketchToolSlice::new(kind)
            .bindable_operations()
            .into_option()
            .expect("bindings");
        assert!(
            bindings.iter().all(|b| b.default_chord.is_none()),
            "{kind:?} must remain unbound in desktop defaults"
        );
    }

    // Verify Alt+A active-tool TangentArc shortcut on Sketch.Line.
    let line_ctx = RouterContext {
        active_environment: SKETCH_ENVIRONMENT,
        active_tool: Some("Sketch.Line".into()),
        ..Default::default()
    };
    let alt_a = KeyInputEvent {
        key: PhysicalKey::A,
        modifiers: KeyModifiers {
            alt: true,
            ..Default::default()
        },
        text: None,
        pressed: true,
        repeat: false,
    };
    assert!(matches!(
        router.route(&alt_a, &line_ctx),
        RouteDecision::InvokeOperation {
            ref operation_id,
            scope: BindingScope::ActiveTool(_),
            ..
        } if operation_id == "Sketch.Line.TangentArc"
    ));
}

#[test]
fn sketch_text_rich_view_closed_slot_and_all_45_tool_codecs_roundtrip() {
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

    let mut sheet = ParameterSheet::new(UnitsOfMeasure::default());
    sheet.insert_auto_model(10, "15 mm").unwrap();
    let fid1 = FeatureId::new(1).unwrap();
    let fid2 = FeatureId::new(2).unwrap();

    for &kind in SketchToolKind::ALL {
        let slice = SketchToolSlice::new(kind);
        let codec = slice.codec().into_option().expect("tool codec");
        let recipe = SketchToolRecipe::default_for(kind);
        let bytes = codec.encode_recipe(&recipe).expect("encode tool");
        assert_eq!(codec.decode_recipe(&bytes).expect("decode tool"), recipe);
        assert!(slice.start_tool(ToolLaunchMode::Create).is_provided());
        verify_tool_real_evaluation(kind, fid1, &sheet);
    }

    let mut scratch = Sketch2D::default();
    let wrong_tool = SketchToolSlice::new(SketchToolKind::Line);
    let mut ctx = SketchEvalContext {
        sketch: &mut scratch,
        parameters: &sheet,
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
        third_id: None,
        fix_position: None,
        parameter_id: Some(10),
    };
    let cbytes = ccodec.encode_recipe(&crecipe).expect("encode constraint");
    assert_eq!(ccodec.decode_recipe(&cbytes).unwrap(), crecipe);
}

fn seed_two_corner_lines() -> (Sketch2D, u64, u64) {
    use oblikovati_sketch::legacy::sketch::SketchEntityId;
    let mut sk = Sketch2D::default();
    sk.add_point(SketchEntityId(1), [0.0, 0.0]).unwrap();
    sk.add_point(SketchEntityId(2), [10.0, 0.0]).unwrap();
    sk.add_point(SketchEntityId(3), [0.0, 10.0]).unwrap();
    sk.add_line(SketchEntityId(10), [SketchEntityId(1), SketchEntityId(2)])
        .unwrap();
    sk.add_line(SketchEntityId(11), [SketchEntityId(1), SketchEntityId(3)])
        .unwrap();
    (sk, 10, 11)
}

fn verify_tool_real_evaluation(kind: SketchToolKind, fid: FeatureId, sheet: &ParameterSheet) {
    use oblikovati_sketch::legacy::sketch::SketchEntityId;
    let slice = SketchToolSlice::new(kind);
    let mut recipe = SketchToolRecipe::default_for(kind);
    let (mut sk, l0, l1) = seed_two_corner_lines();

    // Host-level / 3D B-Rep tools MUST fail closed with explicit validation errors (zero no-ops).
    if matches!(
        kind,
        SketchToolKind::CreateBlock
            | SketchToolKind::PlaceBlock
            | SketchToolKind::ExplodeBlock
            | SketchToolKind::ProjectGeometry
    ) {
        let mut ctx = SketchEvalContext {
            sketch: &mut sk,
            parameters: sheet,
        };
        assert!(
            slice
                .evaluate(fid, &recipe, &mut ctx)
                .into_option()
                .unwrap()
                .is_err(),
            "{kind:?} must fail closed without document/B-Rep host context"
        );
        return;
    }

    match kind {
        SketchToolKind::Trim => {
            sk.add_point(SketchEntityId(4), [5.0, -5.0]).unwrap();
            sk.add_point(SketchEntityId(5), [5.0, 5.0]).unwrap();
            sk.add_line(SketchEntityId(12), [SketchEntityId(4), SketchEntityId(5)])
                .unwrap();
            recipe.target_ids = vec![l0];
            recipe.points = vec![[8.0, 0.0]];
        }
        SketchToolKind::Extend => {
            sk.add_point(SketchEntityId(4), [15.0, -5.0]).unwrap();
            sk.add_point(SketchEntityId(5), [15.0, 5.0]).unwrap();
            sk.add_line(SketchEntityId(12), [SketchEntityId(4), SketchEntityId(5)])
                .unwrap();
            recipe.target_ids = vec![l0];
            recipe.points = vec![[9.0, 0.0]];
        }
        SketchToolKind::BridgeCurve => {
            sk.add_point(SketchEntityId(4), [20.0, 0.0]).unwrap();
            sk.add_point(SketchEntityId(5), [25.0, 5.0]).unwrap();
            sk.add_line(SketchEntityId(12), [SketchEntityId(4), SketchEntityId(5)])
                .unwrap();
            recipe.target_ids = vec![l0, 12];
            recipe.points = vec![[10.0, 0.0], [20.0, 0.0]];
        }
        SketchToolKind::Fillet | SketchToolKind::Chamfer => {
            recipe.target_ids = vec![l0, l1];
            recipe.primary_value = 2.0;
        }
        SketchToolKind::ArcSlot | SketchToolKind::SlotCenterPointArc => {
            sk = Sketch2D::default();
            recipe.points = vec![[0.0, 0.0], [10.0, 0.0], [0.0, 10.0]];
            recipe.secondary_value = 2.0;
        }
        SketchToolKind::StraightSlot
        | SketchToolKind::SlotOverall
        | SketchToolKind::SlotCenterPoint => {
            sk = Sketch2D::default();
            recipe.points = vec![[0.0, 0.0], [10.0, 0.0]];
            recipe.secondary_value = 2.0;
        }
        SketchToolKind::Construction => {
            recipe.target_ids = vec![l0];
            recipe.construction = true;
        }
        SketchToolKind::Move
        | SketchToolKind::Stretch
        | SketchToolKind::Rotate
        | SketchToolKind::Scale
        | SketchToolKind::Mirror
        | SketchToolKind::Copy
        | SketchToolKind::Split
        | SketchToolKind::Offset
        | SketchToolKind::TangentCircle
        | SketchToolKind::RectangularPattern
        | SketchToolKind::CircularPattern
        | SketchToolKind::AutoDimension => {
            recipe.target_ids = vec![l0];
            recipe.points = vec![[2.0, 2.0], [6.0, 5.0]];
            recipe.primary_value = 2.0;
        }
        _ => {}
    }

    let before_recipe = sk.recipe();
    let mut ctx = SketchEvalContext {
        sketch: &mut sk,
        parameters: sheet,
    };
    let _out = slice
        .evaluate(fid, &recipe, &mut ctx)
        .into_option()
        .expect("eval surface")
        .unwrap_or_else(|e| panic!("tool {kind:?} eval failed: {e}"));

    if kind == SketchToolKind::ArcSlot || kind == SketchToolKind::SlotCenterPointArc {
        assert_eq!(sk.arcs().len(), 4, "{kind:?} must create 4 arcs");
        assert_eq!(sk.lines().len(), 0, "{kind:?} must not use straight lines");
    } else if kind == SketchToolKind::StraightSlot {
        assert_eq!(sk.lines().len(), 2);
        assert_eq!(sk.arcs().len(), 2);
    } else {
        assert_ne!(
            sk.recipe(),
            before_recipe,
            "{kind:?} must mutate Sketch2D (zero silent no-ops)"
        );
    }
}

#[test]
fn smooth_g2_label_is_discoverable_via_command_search() {
    let (catalog, _, _) = setup_registry();
    let found = catalog.search(&SearchCommandsArgs {
        query: "Smooth (G2)".into(),
    });
    let hits = found.commands.unwrap_or_default();
    assert!(
        hits.iter()
            .any(|item| item.id == "Sketch.Smooth" && item.display_name == "Smooth (G2)"),
        "expected Sketch.Smooth with Smooth (G2) label, got {hits:?}"
    );
}
