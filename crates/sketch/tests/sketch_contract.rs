// SPDX-License-Identifier: GPL-2.0-only

use oblikovati_api::{
    types::Environment,
    wire::{ExecuteCommandArgs, SearchCommandsArgs, SubmitCommandLineArgs},
};
use oblikovati_command_core::{
    CommandCatalog, CommandLine, CommandToken, CustomViewId, FocusState, KeyCode, KeyEvent,
    KeyRouteDecision, Modifiers, ToolInput, ToolStepOutcome,
};
use oblikovati_foundation::{DocumentKind, ParameterId, RawPackageSections, Vec3};
use oblikovati_sketch::{
    DocumentSketches, SketchConstraintKind, SketchEntity2D, SketchEntity3D, SketchPlane,
    SketchPoint2, SketchToolKind, handle_sketch_wire, register_sketch_slices, start_sketch_tool,
};
use serde_json::json;

#[test]
fn all_sketch_tools_and_constraints_register_exhaustively_and_focus_dimension_box() {
    let mut catalog = CommandCatalog::new();
    register_sketch_slices(&mut catalog).unwrap();
    let expected_total = SketchToolKind::ALL.len() + SketchConstraintKind::ALL.len();
    assert_eq!(catalog.all().count(), expected_total);

    // Verify all previously missing/disabled tools are reachable via search, execute, and REPL.
    for (query, expected_id, alias) in [
        ("polygon", "Sketch.Polygon", "PL"),
        ("slot", "Sketch.StraightSlot", "SL"),
        ("spline", "Sketch.Spline", "SPL"),
        ("offset", "Sketch.Offset", "OF"),
        ("split", "Sketch.Split", "SP"),
        ("project", "Sketch.ProjectGeometry", "PG"),
        ("midpoint", "Sketch.MidpointLine", "ML"),
        ("fillet", "Sketch.Fillet", "SF"),
        ("text", "Sketch.Text", "TX"),
        ("ellipse", "Sketch.Ellipse", "EL"),
        ("dimension", "Sketch.Dimension", "DIM"),
    ] {
        let hits = catalog
            .handle_ui_search(&SearchCommandsArgs {
                query: query.into(),
            })
            .commands
            .unwrap();
        assert!(
            hits.iter().any(|c| c.id == expected_id),
            "ui.search({query:?}) missing {expected_id}"
        );
        let exec = catalog
            .handle_commands_execute(&ExecuteCommandArgs {
                id: expected_id.into(),
            })
            .unwrap();
        assert_eq!(exec.command_id, expected_id);

        let mut repl = CommandLine::default();
        let res = repl.submit(&SubmitCommandLineArgs { line: alias.into() }, &catalog);
        assert!(
            res.error.is_empty(),
            "REPL alias {alias:?} failed: {}",
            res.error
        );
    }

    // Text tool declares CustomViewId::SketchRichText.
    let text_tool = start_sketch_tool(SketchToolKind::Text);
    assert_eq!(
        text_tool.panel_spec().custom_view,
        Some(CustomViewId::SketchRichText)
    );

    // Active placement tools focus dimension box so KeyboardRouter routes digits/Tab/Enter there first.
    for kind in [
        SketchToolKind::Line,
        SketchToolKind::Rectangle,
        SketchToolKind::Circle,
    ] {
        let mut tool = start_sketch_tool(kind);
        assert!(!tool.is_dimension_input_focused());
        let step = tool
            .apply_input(ToolInput::CommandToken(CommandToken::CoordAbs(Vec3::ZERO)))
            .unwrap();
        assert!(matches!(
            step,
            ToolStepOutcome::Continue {
                dimension_box_focused: true,
                ..
            }
        ));
        assert!(tool.is_dimension_input_focused());
        let focus = FocusState {
            tool_dimension_box_focused: tool.is_dimension_input_focused(),
            active_environment: Environment(2),
            active_tool: Some(tool.command_id().into()),
            ..Default::default()
        };
        assert_eq!(
            catalog
                .keyboard()
                .route(KeyEvent::new(KeyCode::Char('5'), Modifiers::NONE), &focus),
            KeyRouteDecision::RouteToToolDimensionBox
        );
        assert_eq!(
            catalog
                .keyboard()
                .route(KeyEvent::new(KeyCode::Tab, Modifiers::NONE), &focus),
            KeyRouteDecision::RouteToToolDimensionBox
        );
        assert!(matches!(
            tool.apply_input(ToolInput::Confirm).unwrap(),
            ToolStepOutcome::Commit { .. }
        ));
    }
}

#[test]
fn sketch_2d_and_3d_solve_profiles_split_pick_wire_and_round_trip_opd() {
    let mut sketches = DocumentSketches::new();
    let custom_plane = SketchPlane::custom(
        "OffsetXY",
        Vec3::new(0.0, 0.0, 2.0),
        Vec3::new(1.0, 0.0, 0.0),
        Vec3::new(0.0, 1.0, 0.0),
        Some("plane/1".into()),
    )
    .unwrap();
    assert_eq!(
        custom_plane.to_world(SketchPoint2::new(3.0, 4.0)),
        Vec3::new(3.0, 4.0, 2.0)
    );

    let sk_id = sketches
        .create_2d(Some("BaseSketch".into()), custom_plane)
        .unwrap();
    let sk = sketches.get_2d_mut(sk_id).unwrap();
    let rect_ids = sk
        .add_rectangle(SketchPoint2::new(0.0, 0.0), SketchPoint2::new(4.0, 3.0))
        .unwrap();
    let circle_id = sk
        .add_entity(SketchEntity2D::Circle {
            center: SketchPoint2::new(2.0, 1.5),
            radius: 0.5,
            construction: false,
        })
        .unwrap();
    let pid = ParameterId::try_new(1).unwrap();
    sk.add_constraint(
        SketchConstraintKind::GeneralDimension,
        vec![rect_ids[0]],
        Some("40 mm".into()),
        Some(pid),
    )
    .unwrap();

    let witness = sk.pick_nearest(SketchPoint2::new(2.0, 0.02), 0.1).unwrap();
    assert_eq!(witness.entity_id, rect_ids[0]);
    let report = sk.solve();
    assert!(report.converged);
    assert_eq!(report.profiles.len(), 2);
    assert!(!sk.is_dirty());

    // Split one line cleanly into 2 lines.
    let (a, b) = sk.split_entity(rect_ids[0], 0.5).unwrap();
    assert_ne!(a, b);
    assert!(sk.split_entity(circle_id, 0.5).is_err());

    // Parameter invalidation marks only referencing sketches dirty.
    let dirty = sketches.invalidate_for_parameters(&[pid]);
    assert_eq!(dirty, vec![sk_id]);

    // 3D Sketch curve evaluation using Martensite 3D distances.
    let sk3_id = sketches.create_3d(None).unwrap();
    let sk3 = sketches.get_3d_mut(sk3_id).unwrap();
    sk3.add_entity(SketchEntity3D::Line3D {
        start: Vec3::ZERO,
        end: Vec3::new(3.0, 4.0, 0.0),
    })
    .unwrap();
    let curves = sk3.evaluate_curves();
    assert_eq!(curves.len(), 1);
    assert!((curves[0].length_cm - 5.0).abs() < 1e-9);

    // Wire dispatch round-trip.
    let created =
        handle_sketch_wire(&mut sketches, "sketch.create", &json!({"plane": "XZ"})).unwrap();
    let wire_sk_id = created["sketchId"].as_u64().unwrap();
    handle_sketch_wire(
        &mut sketches,
        "sketch.addEntity",
        &json!({"sketchId": wire_sk_id, "kind": "rectangle", "width": 5.0, "height": 2.0}),
    )
    .unwrap();
    let solved = handle_sketch_wire(
        &mut sketches,
        "sketch.solve",
        &json!({"sketchId": wire_sk_id}),
    )
    .unwrap();
    assert_eq!(solved["profiles"], 1);
    let listed = handle_sketch_wire(&mut sketches, "sketch.list", &json!({})).unwrap();
    assert_eq!(listed["sketches"].as_array().unwrap().len(), 2);
    let sk3_wire = handle_sketch_wire(&mut sketches, "sketch3d.create", &json!({})).unwrap();
    handle_sketch_wire(
        &mut sketches,
        "sketch3d.addEntity",
        &json!({"sketchId": sk3_wire["sketchId"].as_u64().unwrap()}),
    )
    .unwrap();
    assert!(handle_sketch_wire(&mut sketches, "sketch.unknown", &json!({})).is_err());

    // Private .opd section codec round-trip.
    let mut raw = RawPackageSections::new(3, DocumentKind::Part, "Part1");
    sketches.encode_section(&mut raw).unwrap();
    let restored = DocumentSketches::decode_section(&raw).unwrap();
    assert_eq!(restored.list_2d().count(), 2);
    assert_eq!(restored.list_3d().count(), 2);
}

#[test]
fn sketch_wire_split_arc_constraints_and_tool_lifecycle_coverage() {
    let mut sketches = DocumentSketches::new();
    let yz = SketchPlane::yz();
    let xy = SketchPlane::xy();
    assert_eq!(yz.name, "YZ");
    assert_eq!(xy.name, "XY");
    assert!(
        SketchPlane::custom(
            "Bad",
            Vec3::ZERO,
            Vec3::ZERO,
            Vec3::new(0.0, 1.0, 0.0),
            None
        )
        .is_err()
    );

    let sk_id = sketches.create_2d(None, xy).unwrap();
    let sk = sketches.get_2d_mut(sk_id).unwrap();
    let arc_id = sk
        .add_entity(SketchEntity2D::Arc {
            center: SketchPoint2::new(0.0, 0.0),
            radius: 2.0,
            start_rad: 0.0,
            end_rad: std::f64::consts::PI,
            construction: false,
        })
        .unwrap();
    let (a1, a2) = sk.split_entity(arc_id, 0.5).unwrap();
    assert_ne!(a1, a2);
    assert!(sk.split_entity(a1, 1.5).is_err());
    assert!(
        sk.add_entity(SketchEntity2D::Circle {
            center: SketchPoint2::new(0.0, 0.0),
            radius: -1.0,
            construction: false
        })
        .is_err()
    );
    assert!(
        sk.add_entity(SketchEntity2D::Line {
            start: SketchPoint2::new(0.0, 0.0),
            end: SketchPoint2::new(0.0, 0.0),
            construction: false
        })
        .is_err()
    );
    let pt_id = sk
        .add_entity(SketchEntity2D::Point {
            at: SketchPoint2::new(5.0, 5.0),
            construction: false,
        })
        .unwrap();
    assert_eq!(
        sk.pick_nearest(SketchPoint2::new(5.01, 5.0), 0.1)
            .unwrap()
            .entity_id,
        pt_id
    );

    // Exercise all remaining wire endpoints: YZ plane, circle, line, split, addConstraint, sketch3d.list.
    let w_id = handle_sketch_wire(&mut sketches, "sketch.create", &json!({"plane": "YZ"})).unwrap()
        ["sketchId"]
        .as_u64()
        .unwrap();
    let line_id = handle_sketch_wire(
        &mut sketches,
        "sketch.addEntity",
        &json!({"sketchId": w_id, "kind": "line"}),
    )
    .unwrap()["entityId"]
        .as_u64()
        .unwrap();
    let _ = handle_sketch_wire(
        &mut sketches,
        "sketch.addEntity",
        &json!({"sketchId": w_id, "kind": "circle", "radius": 2.0}),
    )
    .unwrap();
    handle_sketch_wire(
        &mut sketches,
        "sketch.addConstraint",
        &json!({"sketchId": w_id, "entityId": line_id}),
    )
    .unwrap();
    handle_sketch_wire(
        &mut sketches,
        "sketch.split",
        &json!({"sketchId": w_id, "entityId": line_id, "t": 0.4}),
    )
    .unwrap();
    let s3 = handle_sketch_wire(&mut sketches, "sketch3d.list", &json!({})).unwrap();
    assert!(s3["sketches"].is_array());

    // Exercise tool panel edit + cancel + non-coord token paths.
    let mut tool = start_sketch_tool(SketchToolKind::Offset);
    assert!(!tool.prompt().is_empty());
    assert!(matches!(
        tool.apply_input(ToolInput::PanelFieldEdit {
            field: "distance".into(),
            value: "5 mm".into()
        })
        .unwrap(),
        ToolStepOutcome::Continue { .. }
    ));
    assert!(matches!(
        tool.apply_input(ToolInput::CommandToken(CommandToken::Word("Flip".into())))
            .unwrap(),
        ToolStepOutcome::Continue { .. }
    ));
    assert!(matches!(
        tool.apply_input(ToolInput::Cancel).unwrap(),
        ToolStepOutcome::Cancelled
    ));
}
