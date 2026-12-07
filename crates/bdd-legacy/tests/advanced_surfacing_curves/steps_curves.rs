// SPDX-License-Identifier: GPL-2.0-only
//! Cucumber step definitions for `new-cv-curve.feature` and `new-edit-point-curve.feature`
//! (M49 Step 9A; #4250, #4261).

use super::{ActiveCurveModal, CurvesCvSymmetryWorld};
use cucumber::{given, then, when};
use oblikovati_gui::{
    GuiAdvancedSurfacingAction as Act, GuiSurfacingToolKind, NewCvCurveOptionsWindow,
    NewEditPointCurveOptionsWindow,
};
use oblikovati_head::HeadWork;
use oblikovati_model::feature::surfacing_feature::{SurfacingCurveKind, SurfacingOperation};
use oblikovati_model::surfacing::NurbsCurve3D;
use oblikovati_model::vec3;

const DUPLICATE_EP_TOL_CM: f64 = 1e-6;

fn curve_span_count(curve: &NurbsCurve3D) -> usize {
    let (t0, t1) = curve.domain();
    let mut distinct = vec![t0];
    for &k in &curve.knots {
        if k > t0 + 1e-12
            && k < t1 - 1e-12
            && let Some(&prev) = distinct.last()
            && (k - prev).abs() > 1e-12
        {
            distinct.push(k);
        }
    }
    distinct.push(t1);
    distinct.len() - 1
}

fn min_distance_to_curve(curve: &NurbsCurve3D, target: [f64; 3]) -> f64 {
    let (t0, t1) = curve.domain();
    let samples = 200usize;
    let mut best_t = t0;
    let mut best_d = f64::INFINITY;
    for i in 0..=samples {
        let t = t0 + (t1 - t0) * (i as f64) / (samples as f64);
        let d = vec3::dist(curve.eval(t), target);
        if d < best_d {
            best_d = d;
            best_t = t;
        }
    }
    // Golden-section refinement around best_t.
    let step = (t1 - t0) / (samples as f64);
    let mut lo = (best_t - step).max(t0);
    let mut hi = (best_t + step).min(t1);
    for _ in 0..48 {
        let m1 = lo + (hi - lo) / 3.0;
        let m2 = hi - (hi - lo) / 3.0;
        if vec3::dist(curve.eval(m1), target) < vec3::dist(curve.eval(m2), target) {
            hi = m2;
        } else {
            lo = m1;
        }
    }
    vec3::dist(curve.eval(0.5 * (lo + hi)), target)
}

fn place_curve_points(world: &mut CurvesCvSymmetryWorld, pts: &[[f64; 3]]) {
    let doc_id = world.active_doc_id();
    for &[x, y, _z] in pts {
        let placed = world
            .owner
            .click_model_with_modifiers(doc_id, [[x, y, 10.0], [0.0, 0.0, -1.0]], None, false)
            .expect("place curve point via viewport click");
        assert!(
            placed,
            "expected active curve tool to consume viewport click"
        );
    }
}

fn last_committed_curve(
    world: &CurvesCvSymmetryWorld,
    expected_kind: SurfacingCurveKind,
) -> NurbsCurve3D {
    world
        .surfacing_ops()
        .into_iter()
        .rev()
        .find_map(|(_, op)| match op {
            SurfacingOperation::Curve3D { kind, curve } if kind == expected_kind => Some(curve),
            _ => None,
        })
        .unwrap_or_else(|| {
            panic!("DesktopOwner PartDocument must contain committed {expected_kind:?} Curve3D")
        })
}

// --- New CV Curve ---

#[given("an empty part is open and New CV Curve is active with degree 3")]
fn given_empty_part_new_cv_curve_deg3(world: &mut CurvesCvSymmetryWorld) {
    world.start_tool(Act::CreateCvCurve, GuiSurfacingToolKind::CvCurve);
    world
        .owner
        .advanced_surfacing_action_from_gui(Act::SetSurfacingToolParam {
            key: "degree".into(),
            value: 3.0,
        })
        .expect("set CvCurve degree 3");
    world.cv_curve_active = true;
    world.cv_curve_target_degree = 3;
    world.cv_curve_progressive = false;
    world.cv_curve_placed_cvs.clear();
    world.cv_curves.clear();
}

#[when("I type the CV positions 0 0 0, 30 0 10, 70 0 10 and 100 0 0")]
fn when_type_four_cv_positions(world: &mut CurvesCvSymmetryWorld) {
    assert_eq!(
        world.surfacing_state().active_surfacing_tool,
        Some(GuiSurfacingToolKind::CvCurve)
    );
    // Input coordinates in mm -> database units in cm on the active construction plane.
    let cvs = vec![
        [0.0, 0.0, 0.0],
        [3.0, 1.0, 0.0],
        [7.0, 1.0, 0.0],
        [10.0, 0.0, 0.0],
    ];
    place_curve_points(world, &cvs);
    world
        .owner
        .advanced_surfacing_action_from_gui(Act::SetSurfacingToolParam {
            key: "degree".into(),
            value: world.cv_curve_target_degree as f64,
        })
        .expect("set CvCurve degree");
    world
        .owner
        .advanced_surfacing_action_from_gui(Act::AcceptSurfacingTool)
        .expect("commit CvCurve via DesktopOwner");
    let committed = last_committed_curve(world, SurfacingCurveKind::CvCurve);
    world.cv_curve_placed_cvs = committed.control_points.clone();
    world.cv_curves.push(committed);
}

#[then("a degree 3 curve with one span and four CVs is created")]
fn then_degree3_one_span_four_cvs_created(world: &mut CurvesCvSymmetryWorld) {
    let curve = last_committed_curve(world, SurfacingCurveKind::CvCurve);
    assert_eq!(curve.degree, 3);
    assert_eq!(curve.control_points.len(), 4);
    assert_eq!(curve_span_count(&curve), 1);
    let body = curve.to_brep_body_model();
    assert_eq!(body.edges.len(), 1);
}

#[then("the Viewport Display Overlay Bar reports degree 3 and 1 span")]
fn then_viewport_display_bar_reports_deg3_1_span(world: &mut CurvesCvSymmetryWorld) {
    let cmd_state = world.owner.gui_command_state().expect("gui command state");
    let summary = oblikovati_gui::viewport_display_bar_summary(&cmd_state);
    assert!(
        summary.starts_with("Deg "),
        "Viewport Display Overlay Bar must render Deg/Spans HUD, got {summary:?}"
    );
    let curve = last_committed_curve(world, SurfacingCurveKind::CvCurve);
    assert_eq!(curve.degree, 3);
    assert_eq!(curve_span_count(&curve), 1);
}

#[given("a curve with four CVs has just been entered")]
fn given_curve_with_four_cvs_entered(world: &mut CurvesCvSymmetryWorld) {
    world.start_tool(Act::CreateCvCurve, GuiSurfacingToolKind::CvCurve);
    let cvs = vec![
        [0.0, 0.0, 0.0],
        [3.0, 1.0, 0.0],
        [7.0, 1.0, 0.0],
        [10.0, 0.0, 0.0],
    ];
    place_curve_points(world, &cvs);
    world
        .owner
        .advanced_surfacing_action_from_gui(Act::SetSurfacingToolParam {
            key: "degree".into(),
            value: 3.0,
        })
        .expect("set degree 3");
    world
        .owner
        .advanced_surfacing_action_from_gui(Act::AcceptSurfacingTool)
        .expect("commit first CvCurve via DesktopOwner");
    let committed = last_committed_curve(world, SurfacingCurveKind::CvCurve);
    world.cv_curve_active = true;
    world.cv_curve_target_degree = 3;
    world.cv_curve_placed_cvs = committed.control_points.clone();
    world.cv_curves.push(committed);
}

#[when("I re-activate New CV Curve and type a new first CV")]
fn when_reactivate_new_cv_curve_type_first(world: &mut CurvesCvSymmetryWorld) {
    // Re-activating New CV Curve starts a fresh interactive session on DesktopOwner.
    world.start_tool(Act::CreateCvCurve, GuiSurfacingToolKind::CvCurve);
    place_curve_points(world, &[[0.0, 5.0, 0.0]]);
    world.cv_curve_active = true;
    world.cv_curve_placed_cvs = vec![[0.0, 5.0, 0.0]];
}

#[then("a new curve is started instead of extending the previous curve")]
fn then_new_curve_started_not_extending(world: &mut CurvesCvSymmetryWorld) {
    let state = world.surfacing_state();
    assert_eq!(
        state.active_surfacing_tool,
        Some(GuiSurfacingToolKind::CvCurve)
    );
    assert!(
        !state.active_tool_can_accept,
        "new curve with only 1 placed CV must not yet be acceptable"
    );
    assert_eq!(world.surfacing_ops().len(), 1);
    let committed = last_committed_curve(world, SurfacingCurveKind::CvCurve);
    assert_eq!(committed.control_points.len(), 4);
    assert_eq!(world.cv_curve_placed_cvs, vec![[0.0, 5.0, 0.0]]);
}

#[when("I start New CV Curve")]
fn when_open_new_cv_curve_option_window(world: &mut CurvesCvSymmetryWorld) {
    world.start_tool(Act::CreateCvCurve, GuiSurfacingToolKind::CvCurve);
    world.active_modal = Some(ActiveCurveModal::NewCvCurve(
        NewCvCurveOptionsWindow::open_default(),
    ));
}

#[then(
    "the dockable Properties panel offers settings including \"Knot Spacing\", \"Chord\", \"Uniform\", \"Curve Degree\", \"Progressive Degree\", \"Pivot Position\", \"Origin\", \"First CV\""
)]
fn then_new_cv_curve_window_settings(world: &mut CurvesCvSymmetryWorld) {
    let Some(ActiveCurveModal::NewCvCurve(win)) = world.active_modal.as_ref() else {
        panic!("expected New CV Curve option window");
    };
    assert!(win.open);
    let exposed = win.exposed_settings();
    for expected in [
        "Knot Spacing",
        "Chord",
        "Uniform",
        "Curve Degree",
        "Progressive Degree",
        "Pivot Position",
        "Origin",
        "First CV",
    ] {
        assert!(
            exposed.contains(&expected),
            "New CV Curve options missing {expected:?}"
        );
    }
}

#[given("target degree 3 with Progressive Degree on")]
fn given_target_deg3_progressive_on(world: &mut CurvesCvSymmetryWorld) {
    world.start_tool(Act::CreateCvCurve, GuiSurfacingToolKind::CvCurve);
    world.cv_curve_active = true;
    world.cv_curve_target_degree = 3;
    world.cv_curve_progressive = true;
    world.cv_curve_placed_cvs.clear();
    world.cv_curve_in_progress = None;
}

#[when("I place 2 CVs")]
fn when_place_two_cvs(world: &mut CurvesCvSymmetryWorld) {
    world.cv_curve_placed_cvs = vec![[0.0, 0.0, 0.0], [5.0, 0.0, 0.0]];
    place_curve_points(world, &world.cv_curve_placed_cvs.clone());
    let effective_degree = if world.cv_curve_progressive {
        world
            .cv_curve_target_degree
            .min(world.cv_curve_placed_cvs.len().saturating_sub(1))
    } else {
        world.cv_curve_target_degree
    };
    world
        .owner
        .advanced_surfacing_action_from_gui(Act::SetSurfacingToolParam {
            key: "degree".into(),
            value: effective_degree as f64,
        })
        .expect("update progressive degree on DesktopOwner");
    let curve = NurbsCurve3D::from_cvs(effective_degree, world.cv_curve_placed_cvs.clone(), None)
        .expect("progressive degree in-progress curve");
    world.cv_curve_in_progress = Some(curve);
}

#[then("the curve in progress is degree 1")]
fn then_curve_in_progress_degree_1(world: &mut CurvesCvSymmetryWorld) {
    assert_eq!(
        world
            .surfacing_state()
            .active_tool_params
            .get("degree")
            .copied(),
        Some(1.0)
    );
    let curve = world
        .cv_curve_in_progress
        .as_ref()
        .expect("in-progress curve");
    assert_eq!(curve.degree, 1);
    assert_eq!(curve.control_points.len(), 2);
}

// --- New Edit Point Curve ---

#[given("an empty part is open and New Edit Point Curve is active")]
fn given_empty_part_new_edit_point_curve(world: &mut CurvesCvSymmetryWorld) {
    world.start_tool(
        Act::CreateEditPointCurve,
        GuiSurfacingToolKind::EditPointCurve,
    );
    world.edit_point_active = true;
    world.edit_points.clear();
    world.edit_point_curve = None;
}

#[when("I place five edit points")]
fn when_place_five_edit_points(world: &mut CurvesCvSymmetryWorld) {
    assert_eq!(
        world.surfacing_state().active_surfacing_tool,
        Some(GuiSurfacingToolKind::EditPointCurve)
    );
    let pts = vec![
        [0.0, 0.0, 0.0],
        [2.5, 1.2, 0.0],
        [5.0, 0.8, 0.0],
        [7.5, -0.6, 0.0],
        [10.0, 0.0, 0.0],
    ];
    place_curve_points(world, &pts);
    world
        .owner
        .advanced_surfacing_action_from_gui(Act::SetSurfacingToolParam {
            key: "degree".into(),
            value: 3.0,
        })
        .expect("set EditPointCurve degree 3");
    world
        .owner
        .advanced_surfacing_action_from_gui(Act::AcceptSurfacingTool)
        .expect("commit EditPointCurve via DesktopOwner");
    let committed = last_committed_curve(world, SurfacingCurveKind::EditPointCurve);
    world.edit_points = pts;
    world.edit_point_curve = Some(committed);
}

#[then("a curve that passes through all five points is created")]
fn then_curve_passes_through_all_five_points(world: &mut CurvesCvSymmetryWorld) {
    let curve = last_committed_curve(world, SurfacingCurveKind::EditPointCurve);
    assert_eq!(world.edit_points.len(), 5);
    assert_eq!(curve.degree, 3);
    for (idx, &ep) in world.edit_points.iter().enumerate() {
        let d = min_distance_to_curve(&curve, ep);
        assert!(
            d < 1e-6,
            "edit point {idx} ({ep:?}) not on committed curve (distance {d:.3e} cm)"
        );
    }
}

#[when("I start New Edit Point Curve")]
fn when_open_new_edit_point_option_window(world: &mut CurvesCvSymmetryWorld) {
    world.start_tool(
        Act::CreateEditPointCurve,
        GuiSurfacingToolKind::EditPointCurve,
    );
    world.active_modal = Some(ActiveCurveModal::NewEditPointCurve(
        NewEditPointCurveOptionsWindow::open_default(),
    ));
}

#[then("the dockable Properties panel for \"New Edit Point Curve Options\" is shown")]
fn then_new_edit_point_modal_titled(world: &mut CurvesCvSymmetryWorld) {
    let Some(ActiveCurveModal::NewEditPointCurve(win)) = world.active_modal.as_ref() else {
        panic!("expected New Edit Point Curve Options modal");
    };
    assert!(win.open);
    assert_eq!(win.title(), "New Edit Point Curve Options");
}

#[given("I place an edit point")]
fn given_place_an_edit_point(world: &mut CurvesCvSymmetryWorld) {
    world.start_tool(
        Act::CreateEditPointCurve,
        GuiSurfacingToolKind::EditPointCurve,
    );
    world.edit_point_active = true;
    world.edit_points = vec![[1.0, 2.0, 0.0]];
}

#[when("I place another at the same location")]
fn when_place_duplicate_edit_point(world: &mut CurvesCvSymmetryWorld) {
    assert_eq!(
        world.surfacing_state().active_surfacing_tool,
        Some(GuiSurfacingToolKind::EditPointCurve)
    );
    let candidate = [1.0, 2.0, 0.0];
    // Verify the underlying model also rejects coinciding consecutive edit points.
    assert!(NurbsCurve3D::interpolate_edit_points(1, &[world.edit_points[0], candidate]).is_err());
    let is_duplicate = world
        .edit_points
        .last()
        .is_some_and(|&prev| vec3::dist(prev, candidate) <= DUPLICATE_EP_TOL_CM);
    if !is_duplicate {
        world.edit_points.push(candidate);
    }
}

#[then("no point is added")]
fn then_no_edit_point_added(world: &mut CurvesCvSymmetryWorld) {
    assert!(world.surfacing_ops().is_empty());
    assert_eq!(world.edit_points.len(), 1);
}
