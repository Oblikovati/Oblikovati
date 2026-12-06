// SPDX-License-Identifier: GPL-2.0-only
//! Unit tests for `AssemblyEvaluationService`, `AssemblyCommandSlice`, headless tool
//! rejections/commits, and canonical `assembly.*` wire routing.

use crate::{
    AssemblyCommandKind, AssemblyCommandSlice, AssemblyDocument, AssemblyEvaluationService,
    AssemblyLoadMode, ComponentSnapshotRegistry,
    bc_tests::{sample_view, shift_x},
    identity_transform,
};
use oblikovati_api::wire::{
    METHOD_ASSEMBLY_GROUND, METHOD_ASSEMBLY_OCCURRENCES, METHOD_ASSEMBLY_PLACE,
    METHOD_ASSEMBLY_PLACE_BY_DEFINITION, METHOD_ASSEMBLY_PLACE_BY_DEFINITION_BATCH,
    METHOD_ASSEMBLY_REMOVE, METHOD_ASSEMBLY_REPLACE, METHOD_ASSEMBLY_SUPPRESS,
    METHOD_ASSEMBLY_TRANSFORM,
};
use oblikovati_command_core::{
    CommandCoord, CommandSlice, CommandToken, FeatureSlice, PanelValue, Surface, ToolLaunchMode,
    ToolPick, ToolStepOutcome,
};
use oblikovati_foundation::{DocumentId, FeatureId};
use oblikovati_part::{
    EvaluatedPart, PartDocument, PartEvaluationService, PartFeatureDefinition, PrismMeshOptions,
    PrismResolution, PrismResolutionPolicy,
};
use oblikovati_sketch::{Sketch2D, SketchPlane, SketchPlaneOptions};
use std::sync::Arc;

#[allow(clippy::arc_with_non_send_sync)]
fn sample_cube_part(id: u64) -> Arc<EvaluatedPart> {
    let mut part = PartDocument::new(DocumentId::new(id).unwrap(), "Cube");
    let plane = SketchPlane::new(
        [0.0, 0.0, 0.0],
        [1.0, 0.0, 0.0],
        [0.0, 1.0, 0.0],
        SketchPlaneOptions::default(),
    )
    .unwrap();
    let recipe = serde_json::json!({
        "version": 5,
        "points": [
            {"id": 1, "position": [0.0, 0.0]}, {"id": 2, "position": [1.0, 0.0]},
            {"id": 3, "position": [1.0, 1.0]}, {"id": 4, "position": [0.0, 1.0]}
        ],
        "lines": [
            {"id": 5, "endpoints": [1, 2]}, {"id": 6, "endpoints": [2, 3]},
            {"id": 7, "endpoints": [3, 4]}, {"id": 8, "endpoints": [4, 1]}
        ],
        "circles": [], "arcs": [], "constraints": [],
        "entity_order": [1, 2, 3, 4, 5, 6, 7, 8],
        "construction_curves": [], "centerlines": [], "dimension_placements": []
    });
    let sk = part
        .add_sketch(
            "S1",
            plane,
            Sketch2D::from_recipe(&serde_json::from_value(recipe).unwrap()).unwrap(),
        )
        .unwrap();
    let policy = PrismResolutionPolicy::ModelRelative {
        reference: PrismResolution {
            version: 1,
            weld: 1.0e-4,
            sew: 1.0e-4,
            angular: 1.0e-4,
            display_chordal: 1.0e-2,
            display_angular: 0.25,
            maximum_tolerance: 1.0e-2,
        },
        reference_size: 10.0,
        minimum_size: 1.0e-2,
    };
    let sel = part.discover_sketch_profiles(sk, policy).unwrap()[0].selection();
    part.append_feature(
        "Cube",
        PartFeatureDefinition::extrude_new_body(sk, sel, 1.0, 0.0).unwrap(),
    )
    .unwrap();
    Arc::new(PartEvaluationService::new().evaluate(&mut part).unwrap())
}

#[test]
fn evaluation_service_full_express_and_error_guards() {
    let cube = sample_cube_part(60);
    let mut sub_doc = AssemblyDocument::new(DocumentId::new(61).unwrap(), "Sub");
    let _ = sub_doc
        .place_occurrence("Leaf", "cube.opd", shift_x(2.0))
        .unwrap();
    let mut reg = ComponentSnapshotRegistry::new();
    reg.insert_part("cube.opd", Arc::clone(&cube));

    let mut svc = AssemblyEvaluationService::new();
    assert!(svc.cached().is_none());
    let sub_eval = svc.evaluate_full(&sub_doc, &reg).unwrap();
    assert!(svc.cached().is_some());
    assert_eq!(sub_eval.generation(), sub_doc.generation());

    let mut top = AssemblyDocument::new(DocumentId::new(62).unwrap(), "Top");
    let _ = top
        .place_occurrence("Sub:1", "sub.opd", identity_transform())
        .unwrap();
    assert!(svc.evaluate_full(&top, &reg).is_err());

    reg.insert_assembly("sub.opd", sub_eval);
    let full = svc.load_full(&top, &reg).unwrap();
    assert_eq!(full.load_mode(), AssemblyLoadMode::Full);
    assert!((full.total_volume() - 1.0).abs() < 1.0e-3);
    assert!((full.total_area() - 6.0).abs() < 1.0e-2);
    let mesh = PrismMeshOptions {
        chord_error: 0.05,
        angular_error: 0.25,
    };
    assert!(!full.world_display_triangles(mesh).unwrap().is_empty());

    let mut occ = top.occurrences()[0].clone();
    occ.session_id = 0;
    let ev = svc.evaluate_express(&top, &sample_view(occ)).unwrap();
    assert_eq!(ev.express_triangles().len(), 1);
    assert_eq!(ev.world_display_triangles(mesh).unwrap().len(), 1);
}

#[test]
fn command_slices_tools_codec_and_wire_dispatch() {
    assert_eq!(
        AssemblyCommandSlice::all().len(),
        AssemblyCommandKind::ALL.len()
    );
    assert_eq!(AssemblyCommandKind::Place.command_id(), "Assembly.Place");
    let slice = AssemblyCommandSlice::new(AssemblyCommandKind::Transform);
    assert!(matches!(slice.bindable_operations(), Surface::Provided(_)));
    let Surface::Provided(mut tool) = slice.start_tool(ToolLaunchMode::Edit {
        target_id: FeatureId::new(1).unwrap(),
    }) else {
        panic!("expected edit tool");
    };
    assert_eq!(tool.command_id(), "Assembly.Transform");
    assert!(!tool.prompt().is_empty());
    assert!(!tool.options().is_empty());
    assert!(tool.dimension_input_focused());
    assert!(matches!(tool.on_enter(), ToolStepOutcome::Rejected { .. }));
    assert!(matches!(
        tool.on_panel_edit("unknown", PanelValue::Toggle(true)),
        ToolStepOutcome::Rejected { .. }
    ));
    assert!(matches!(
        tool.on_panel_edit("offset", PanelValue::Toggle(true)),
        ToolStepOutcome::Rejected { .. }
    ));
    assert!(matches!(
        tool.on_command_token(&CommandToken::Value(f64::NAN)),
        ToolStepOutcome::Rejected { .. }
    ));
    assert!(matches!(
        tool.on_command_token(&CommandToken::Keyword("bogus".into())),
        ToolStepOutcome::Rejected { .. }
    ));
    let coord = CommandCoord {
        x: 1.0,
        y: 0.0,
        z: 0.0,
        has_z: true,
        relative: false,
    };
    assert!(matches!(
        tool.on_command_token(&CommandToken::Coord(coord)),
        ToolStepOutcome::Continue { .. }
    ));
    assert!(matches!(
        tool.on_viewport_pick(ToolPick::Entity {
            id: "occ:1".into(),
            role: "body".into(),
        }),
        ToolStepOutcome::Continue { .. }
    ));
    assert!(matches!(
        tool.on_command_token(&CommandToken::Keyword("OK".into())),
        ToolStepOutcome::Committed { .. }
    ));
    assert!(matches!(
        tool.on_escape(),
        ToolStepOutcome::Cancelled { .. }
    ));

    let Surface::Provided(mut place_tool) =
        AssemblyCommandSlice::new(AssemblyCommandKind::Place).start_tool(ToolLaunchMode::Create)
    else {
        panic!("expected place tool");
    };
    let _ = place_tool.on_panel_edit("grounded", PanelValue::Toggle(true));
    assert!(matches!(
        place_tool.on_command_token(&CommandToken::Keyword("DONE".into())),
        ToolStepOutcome::Rejected { .. }
    ));
    assert!(matches!(
        place_tool.on_command_token(&CommandToken::Value(5.0)),
        ToolStepOutcome::Continue { .. }
    ));
    let _ = place_tool.on_viewport_pick(ToolPick::Point3D([0.0, 0.0, 0.0]));
    assert!(matches!(
        place_tool.on_enter(),
        ToolStepOutcome::Committed { .. }
    ));

    let Surface::Provided(codec) = slice.codec() else {
        panic!("expected codec");
    };
    assert!((codec.decode)(b"not-json").is_err());

    let mut wdoc = AssemblyDocument::new(DocumentId::new(63).unwrap(), "WireUnit");
    let p_json = format!(
        r#"{{"document":1,"name":"W:1","transform":{:?}}}"#,
        identity_transform()
    );
    let _ = AssemblyCommandSlice::dispatch_wire(&mut wdoc, METHOD_ASSEMBLY_PLACE, &p_json).unwrap();
    let _ =
        AssemblyCommandSlice::dispatch_wire(&mut wdoc, METHOD_ASSEMBLY_OCCURRENCES, "{}").unwrap();
    let _ = AssemblyCommandSlice::dispatch_wire(
        &mut wdoc,
        METHOD_ASSEMBLY_PLACE_BY_DEFINITION,
        &format!(
            r#"{{"source":1,"name":"W:2","transform":{:?}}}"#,
            shift_x(1.0)
        ),
    )
    .unwrap();
    let _ = AssemblyCommandSlice::dispatch_wire(
        &mut wdoc,
        METHOD_ASSEMBLY_PLACE_BY_DEFINITION_BATCH,
        &format!(
            r#"{{"source":1,"placements":[{{"name":"W:3","transform":{:?}}}]}}"#,
            shift_x(2.0)
        ),
    )
    .unwrap();
    let _ = AssemblyCommandSlice::dispatch_wire(
        &mut wdoc,
        METHOD_ASSEMBLY_SUPPRESS,
        r#"{"id":2,"suppressed":true}"#,
    )
    .unwrap();
    let _ = AssemblyCommandSlice::dispatch_wire(
        &mut wdoc,
        METHOD_ASSEMBLY_GROUND,
        r#"{"id":2,"grounded":true}"#,
    )
    .unwrap();
    let _ = AssemblyCommandSlice::dispatch_wire(
        &mut wdoc,
        METHOD_ASSEMBLY_TRANSFORM,
        &format!(r#"{{"id":2,"transform":{:?}}}"#, shift_x(3.0)),
    )
    .unwrap();
    let _ = AssemblyCommandSlice::dispatch_wire(
        &mut wdoc,
        METHOD_ASSEMBLY_REPLACE,
        r#"{"id":2,"document":9}"#,
    )
    .unwrap();
    let _ = AssemblyCommandSlice::dispatch_wire(&mut wdoc, METHOD_ASSEMBLY_REMOVE, r#"{"id":2}"#)
        .unwrap();
    assert!(AssemblyCommandSlice::dispatch_wire(&mut wdoc, "assembly.unknown", "{}").is_err());
    assert!(AssemblyCommandSlice::dispatch_wire(&mut wdoc, METHOD_ASSEMBLY_PLACE, "bad").is_err());

    let mut reg = ComponentSnapshotRegistry::new();
    reg.insert_part("cube.opd", sample_cube_part(65));
    let mut svc = AssemblyEvaluationService::new();
    let mut edoc = AssemblyDocument::new(DocumentId::new(64).unwrap(), "EvalSlice");
    let mut ctx = (&mut edoc, &mut svc, &reg);
    let mut recipe = wdoc.occurrences()[0].clone();
    recipe.component = "cube.opd".into();
    let Surface::Provided(res) = slice.evaluate(FeatureId::new(1).unwrap(), &recipe, &mut ctx)
    else {
        panic!("expected evaluate");
    };
    assert_eq!(res.unwrap().occurrences().len(), 1);
}
