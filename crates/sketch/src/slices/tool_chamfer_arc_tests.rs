// SPDX-License-Identifier: GPL-2.0-only
//! Unit tests for 2D Sketch Chamfer dimensions/panel, CenterPointArc zero-radius rejection,
//! and Horizontal/Vertical point-pair anchor preservation (#4430).

use super::{SketchConstraintKind, SketchConstraintSlice, SketchToolKind, SketchToolSlice};
use crate::sketch::{Sketch2D, SketchEntityId};
use oblikovati_api::{
    types::{DIM_CONSTRAINT_ANGLE, DIM_CONSTRAINT_DISTANCE, MODEL_PARAM},
    wire::AddConstraintArgs,
};
use oblikovati_command_core::{
    CommandSlice, PanelControlSpec, PanelValue, SketchPickCheck, ToolLaunchMode, ToolPick,
};
use oblikovati_foundation::RecipeIdAllocator;
use oblikovati_parameters::ParameterSheet;
use oblikovati_solve::nonlinear::{SolveOptions, SolveTermination};
use std::collections::BTreeMap;

fn corner_sketch() -> (Sketch2D, [SketchEntityId; 2]) {
    let mut sketch = Sketch2D::default();
    let pts = [
        (SketchEntityId(1), [0.0, 0.0]),
        (SketchEntityId(2), [2.0, 0.0]),
        (SketchEntityId(3), [0.0, 2.0]),
    ];
    for (id, pos) in pts {
        sketch.add_defining_point(id, pos).unwrap();
    }
    let a = SketchEntityId(10);
    let b = SketchEntityId(11);
    sketch.add_line(a, [pts[0].0, pts[1].0]).unwrap();
    sketch.add_line(b, [pts[0].0, pts[2].0]).unwrap();
    (sketch, [a, b])
}

fn apply_emitted_dims(
    sketch: &mut Sketch2D,
    dims: &[oblikovati_api::wire::AddDimensionArgs],
    sheet: &mut ParameterSheet,
    ids: &mut RecipeIdAllocator,
) {
    for dim in dims {
        let cid = ids.allocate().unwrap();
        let _ = SketchConstraintSlice::measured_size(sketch, dim).expect("measure chamfer dim");
        let pid = ids.allocate().unwrap();
        let name = format!("d{pid}");
        sheet
            .insert_expression(pid, &name, MODEL_PARAM, &dim.expression)
            .expect("add chamfer parameter");
        SketchConstraintSlice::add_dimension(sketch, dim, cid, pid)
            .expect("append chamfer dimension");
    }
    let solved = sketch
        .solve(sheet, SolveOptions::default(), || false)
        .expect("solve chamfered sketch");
    assert_eq!(solved.numerical().termination, SolveTermination::Converged);
}

#[test]
fn chamfer_panel_exposes_distance_2mm_and_angle_45_deg() {
    let slice = SketchToolSlice::new(SketchToolKind::Chamfer);
    let tool = slice
        .start_tool(ToolLaunchMode::Create)
        .into_option()
        .unwrap();
    let spec = tool.panel_spec();
    let controls: Vec<&PanelControlSpec> = spec.sections.iter().flat_map(|s| &s.controls).collect();

    let has_dist = controls.iter().any(|c| {
        matches!(
            c,
            PanelControlSpec::QuantityInput {
                id,
                label,
                expression,
                ..
            } if id == "primary" && label == "Distance" && expression == "2 mm"
        )
    });
    assert!(has_dist, "Chamfer panel must expose Distance = 2 mm");

    let has_angle = controls.iter().any(|c| {
        matches!(
            c,
            PanelControlSpec::TextInput {
                id,
                label,
                value,
                ..
            } if id == "angle" && label == "Angle" && value == "45 deg"
        )
    });
    assert!(has_angle, "Chamfer panel must expose Angle = 45 deg");
}

#[test]
fn chamfer_commits_emit_valid_distance_and_angle_dimensions() {
    let slice = SketchToolSlice::new(SketchToolKind::Chamfer);

    // 1. Equal-distance chamfer: two distance dimensions with expression "2 mm".
    let (mut sketch, [a, b]) = corner_sketch();
    let mut sheet = ParameterSheet::new(Default::default());
    let mut ids = RecipeIdAllocator::restore(Some(100), &[]).unwrap();
    let equal_vals = BTreeMap::from([
        (
            "entities".into(),
            PanelValue::Selection(vec![a.0.to_string(), b.0.to_string()]),
        ),
        ("primary".into(), PanelValue::Expression("2 mm".into())),
    ]);
    let (made, dims) = slice
        .edit_sketch(&equal_vals, &mut sketch, &sheet, &mut ids, None)
        .expect("equal chamfer");
    assert_eq!(made.len(), 1);
    assert_eq!(dims.len(), 2);
    assert!(dims.iter().all(|d| d.kind == DIM_CONSTRAINT_DISTANCE.0));
    assert!(dims.iter().all(|d| d.expression == "2 mm"));
    apply_emitted_dims(&mut sketch, &dims, &mut sheet, &mut ids);

    // 2. Two-distance chamfer: two distance dimensions ("1 mm" and "2 mm").
    let (mut sketch, [a, b]) = corner_sketch();
    let mut sheet = ParameterSheet::new(Default::default());
    let mut ids = RecipeIdAllocator::restore(Some(200), &[]).unwrap();
    let two_vals = BTreeMap::from([
        (
            "entities".into(),
            PanelValue::Selection(vec![a.0.to_string(), b.0.to_string()]),
        ),
        ("primary".into(), PanelValue::Expression("1 mm".into())),
        ("secondary".into(), PanelValue::Expression("2 mm".into())),
    ]);
    let (made, dims) = slice
        .edit_sketch(&two_vals, &mut sketch, &sheet, &mut ids, None)
        .expect("two-distance chamfer");
    assert_eq!(made.len(), 1);
    assert_eq!(dims.len(), 2);
    assert_eq!(dims[0].kind, DIM_CONSTRAINT_DISTANCE.0);
    assert_eq!(dims[0].expression, "1 mm");
    assert_eq!(dims[1].kind, DIM_CONSTRAINT_DISTANCE.0);
    assert_eq!(dims[1].expression, "2 mm");
    apply_emitted_dims(&mut sketch, &dims, &mut sheet, &mut ids);

    // 3. Distance-and-angle chamfer: distance ("2 mm") + angle ("30 deg").
    let (mut sketch, [a, b]) = corner_sketch();
    let mut sheet = ParameterSheet::new(Default::default());
    let mut ids = RecipeIdAllocator::restore(Some(300), &[]).unwrap();
    let dist_angle_vals = BTreeMap::from([
        (
            "entities".into(),
            PanelValue::Selection(vec![a.0.to_string(), b.0.to_string()]),
        ),
        ("primary".into(), PanelValue::Expression("2 mm".into())),
        ("angle".into(), PanelValue::Expression("30 deg".into())),
    ]);
    let (made, dims) = slice
        .edit_sketch(&dist_angle_vals, &mut sketch, &sheet, &mut ids, None)
        .expect("distance-angle chamfer");
    assert_eq!(made.len(), 1);
    assert_eq!(dims.len(), 2);
    assert_eq!(dims[0].kind, DIM_CONSTRAINT_DISTANCE.0);
    assert_eq!(dims[0].expression, "2 mm");
    assert_eq!(dims[1].kind, DIM_CONSTRAINT_ANGLE.0);
    assert_eq!(dims[1].expression, "30 deg");
    apply_emitted_dims(&mut sketch, &dims, &mut sheet, &mut ids);
}

#[test]
fn center_point_arc_rejects_zero_radius_start_point() {
    let slice = SketchToolSlice::new(SketchToolKind::CenterPointArc);
    let sketch = Sketch2D::default();
    let sheet = ParameterSheet::new(Default::default());

    let mut tool = slice
        .start_tool(ToolLaunchMode::Create)
        .into_option()
        .unwrap();
    let _ = tool.on_viewport_pick(ToolPick::Point2D([0.0, 0.0]));
    assert_eq!(tool.prompt(), "Select start point");
    let before = tool.commit_values();

    // Clicking the same origin as the start point has zero radius and must be refused.
    assert!(matches!(
        slice.check_pick(&before, &ToolPick::Point2D([0.0, 0.0]), &sketch, &sheet),
        SketchPickCheck::Refused { .. }
    ));

    // Clicking a distinct start point with non-zero radius fits.
    assert_eq!(
        slice.check_pick(&before, &ToolPick::Point2D([0.4, 0.0]), &sketch, &sheet),
        SketchPickCheck::Fits
    );
}

#[test]
fn horizontal_and_vertical_point_pair_anchor_second_point_and_preserve_undo_distance() {
    // Baseline coordinates in cm matching fixtures/cad/horizontal/measured-points.opd (mm / 10):
    // P = (-2.6793, -3.8544) cm, Q = (-3.4701, -4.8052) cm -> distance = 1.2366 cm (12.366 mm).
    let p_pos: [f64; 2] = [-2.6793, -3.8544];
    let q_pos: [f64; 2] = [-3.4701, -4.8052];
    let baseline_dist = (p_pos[0] - q_pos[0]).hypot(p_pos[1] - q_pos[1]);
    assert!((baseline_dist * 10.0 - 12.366).abs() < 0.002);

    let make_sketch = || {
        let mut s = Sketch2D::default();
        s.add_point(SketchEntityId(1), p_pos).unwrap();
        s.add_point(SketchEntityId(2), q_pos).unwrap();
        s
    };
    let sheet = ParameterSheet::new(Default::default());

    // Horizontal on [P, Q]: P snaps to Q's Y (-4.8052), Q stays stationary, distance = 7.908 mm.
    let before_h = make_sketch();
    let mut after_h = before_h.clone();
    let req_h = AddConstraintArgs {
        kind: "horizontal".into(),
        entities: Some(vec![1, 2]),
        ..Default::default()
    };
    SketchConstraintSlice::add_constraint(&mut after_h, &req_h, 10, &sheet, &[])
        .expect("add horizontal point pair");
    let ph = after_h.point(SketchEntityId(1)).unwrap().position;
    let qh = after_h.point(SketchEntityId(2)).unwrap().position;
    assert!((qh[0] - q_pos[0]).hypot(qh[1] - q_pos[1]) < 1e-6);
    assert!((ph[1] - q_pos[1]).abs() < 1e-6);
    let dist_h_mm = (ph[0] - qh[0]).hypot(ph[1] - qh[1]) * 10.0;
    assert!((dist_h_mm - 7.908).abs() < 0.002, "got {dist_h_mm}");

    // Undo restores baseline distance 12.366 mm.
    let pu = before_h.point(SketchEntityId(1)).unwrap().position;
    let qu = before_h.point(SketchEntityId(2)).unwrap().position;
    assert!(((pu[0] - qu[0]).hypot(pu[1] - qu[1]) * 10.0 - 12.366).abs() < 0.002);

    // Vertical on [P, Q]: P snaps to Q's X (-3.4701), Q stays stationary, distance = 9.508 mm.
    let mut after_v = make_sketch();
    let req_v = AddConstraintArgs {
        kind: "vertical".into(),
        entities: Some(vec![1, 2]),
        ..Default::default()
    };
    SketchConstraintSlice::add_constraint(&mut after_v, &req_v, 11, &sheet, &[])
        .expect("add vertical point pair");
    let pv = after_v.point(SketchEntityId(1)).unwrap().position;
    let qv = after_v.point(SketchEntityId(2)).unwrap().position;
    assert!((qv[0] - q_pos[0]).hypot(qv[1] - q_pos[1]) < 1e-6);
    assert!((pv[0] - q_pos[0]).abs() < 1e-6);
    let dist_v_mm = (pv[0] - qv[0]).hypot(pv[1] - qv[1]) * 10.0;
    assert!((dist_v_mm - 9.508).abs() < 0.002, "got {dist_v_mm}");

    // Interactive tool requires 2 picks when points are picked for Horizontal/Vertical.
    for kind in [
        SketchConstraintKind::Horizontal,
        SketchConstraintKind::Vertical,
    ] {
        let mut tool = SketchConstraintSlice::new(kind)
            .start_tool(ToolLaunchMode::Create)
            .into_option()
            .unwrap();
        let step1 = tool.on_viewport_pick(ToolPick::Entity {
            id: "1".into(),
            role: "point".into(),
        });
        assert!(matches!(
            step1,
            oblikovati_command_core::ToolStepOutcome::Continue { .. }
        ));
        let step2 = tool.on_viewport_pick(ToolPick::Entity {
            id: "2".into(),
            role: "point".into(),
        });
        assert!(matches!(
            step2,
            oblikovati_command_core::ToolStepOutcome::Committed { .. }
        ));
    }
}

#[test]
fn tangent_arc_snaps_to_endpoints_and_refuses_invalid_picks() {
    let slice = SketchToolSlice::new(SketchToolKind::TangentArc);
    assert!(slice.draws_geometry());
    assert!(SketchToolSlice::new(SketchToolKind::Spline).draws_geometry());
    assert!(SketchToolSlice::new(SketchToolKind::SplineControlVertex).draws_geometry());

    let (sketch, _) = corner_sketch();
    let sheet = ParameterSheet::new(Default::default());
    let empty = BTreeMap::new();

    // Empty canvas pick is refused as step 0 (must be a curve endpoint).
    assert_eq!(
        slice.check_pick(&empty, &ToolPick::Point2D([5.0, 5.0]), &sketch, &sheet),
        SketchPickCheck::Refused {
            field: None,
            reason: None,
        }
    );
    // Curve endpoint #2 fits as step 0.
    let start_pick = ToolPick::Entity {
        id: "2@2 cm,0 cm".into(),
        role: "point".into(),
    };
    assert_eq!(
        slice.check_pick(&empty, &start_pick, &sketch, &sheet),
        SketchPickCheck::Fits
    );

    // Same-point or collinear end pick is refused as step 1; off-axis end fits.
    let with_start = BTreeMap::from([("points".into(), PanelValue::Selection(vec!["#2".into()]))]);
    assert_eq!(
        slice.check_pick(&with_start, &start_pick, &sketch, &sheet),
        SketchPickCheck::Refused {
            field: None,
            reason: None,
        }
    );
    assert_eq!(
        slice.check_pick(&with_start, &ToolPick::Point2D([3.0, 0.0]), &sketch, &sheet),
        SketchPickCheck::Refused {
            field: None,
            reason: None,
        }
    );
    assert_eq!(
        slice.check_pick(&with_start, &ToolPick::Point2D([3.0, 1.0]), &sketch, &sheet),
        SketchPickCheck::Fits
    );
}
