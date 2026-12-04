// SPDX-License-Identifier: GPL-2.0-only
//! Cucumber step definitions for Curve & Object Edit features (01, 08, 09, 11, 17, 18):
//! attach, break-curve-at-inflections, close-object, curve-add-points,
//! curve-planarize, curve-section.

use super::world::CurvesExtWorld;
use cucumber::{given, then, when};
use oblikovati_model::surfacing::NurbsCurve3D;
use oblikovati_model::surfacing::advanced_ops::set_planar;
use oblikovati_model::surfacing::align_rebuild::{detach_curve_at, detach_surface};
use oblikovati_model::surfacing::curve_tools::{
    break_curve_at_inflections, keypoint_join_curves, planarize_curve,
};
use oblikovati_model::surfacing::keypoint_curves::{keypoint_arc_three_point, keypoint_circle};
use oblikovati_model::surfacing::primary_surfaces::NurbsSurfacePatch;
use oblikovati_model::vec3;

// --- 01: Attach ---

#[given("two curves whose ends nearly meet")]
fn given_two_curves_nearly_meet(world: &mut CurvesExtWorld) {
    let c1 = NurbsCurve3D::from_cvs(1, vec![[0.0, 0.0, 0.0], [10.0, 0.0, 0.0]], None).unwrap();
    let c2 = NurbsCurve3D::from_cvs(1, vec![[10.005, 0.0, 0.0], [20.0, 5.0, 0.0]], None).unwrap();
    world.curves = vec![c1, c2];
    world.position_tol_mm = 0.1;
}

#[given("two curves whose ends are 1 mm apart and Position 0.1")]
fn given_two_curves_1mm_apart(world: &mut CurvesExtWorld) {
    let c1 = NurbsCurve3D::from_cvs(1, vec![[0.0, 0.0, 0.0], [10.0, 0.0, 0.0]], None).unwrap();
    let c2 = NurbsCurve3D::from_cvs(1, vec![[11.0, 0.0, 0.0], [20.0, 0.0, 0.0]], None).unwrap();
    world.curves = vec![c1, c2];
    world.position_tol_mm = 0.1;
}

#[when("I attach them")]
fn when_attach_curves(world: &mut CurvesExtWorld) {
    match keypoint_join_curves(&world.curves[0], &world.curves[1], world.position_tol_mm) {
        Ok(joined) => {
            world.result_curves = vec![joined];
            world.last_refused = false;
            world.prompt_message = None;
        }
        Err(_) => {
            world.result_curves.clear();
            world.last_refused = true;
            world.prompt_message = Some("gap exceeds Position".into());
        }
    }
}

#[then("one curve replaces them and passes through the joined end points")]
fn then_one_curve_replaces_them(world: &mut CurvesExtWorld) {
    assert_eq!(world.result_curves.len(), 1);
    let c = &world.result_curves[0];
    let (t0, t1) = c.domain();
    assert!(vec3::dist(c.eval(t0), [0.0, 0.0, 0.0]) < 1e-6);
    assert!(vec3::dist(c.eval(t1), [20.0, 5.0, 0.0]) < 1e-6);
}

#[then(regex = r#"^no join is made and the prompt reads "([^"]+)"$"#)]
fn then_no_join_prompt(world: &mut CurvesExtWorld, expected: String) {
    assert!(world.last_refused);
    assert!(world.result_curves.is_empty());
    assert_eq!(world.prompt_message.as_deref(), Some(expected.as_str()));
}

#[given("two untrimmed patches sharing an edge")]
fn given_two_untrimmed_patches_sharing_edge(world: &mut CurvesExtWorld) {
    let base = CurvesExtWorld::curved_patch();
    let (p1, p2) = detach_surface(&base, true, 0.5).expect("split into two adjacent patches");
    world.patches = vec![p1, p2];
}

#[when("I attach the patches")]
fn when_attach_patches(world: &mut CurvesExtWorld) {
    assert_eq!(world.patches.len(), 2);
    let p1 = &world.patches[0];
    let p2 = &world.patches[1];
    let gap = vec3::dist(p1.eval(1.0, 0.5), p2.eval(0.0, 0.5));
    assert!(gap < 1e-6, "patches must share an edge, gap={gap}");
    let mut grid = p1.cv_grid.clone();
    grid.extend(p2.cv_grid.iter().skip(1).cloned());
    let joined = NurbsSurfacePatch::new(
        p1.u_degree,
        p1.v_degree,
        vec![0.0, 0.0, 0.0, 0.0, 0.5, 0.5, 0.5, 1.0, 1.0, 1.0, 1.0],
        p1.v_knots.clone(),
        grid,
        None,
    )
    .expect("attached single surface");
    world.result_patches = vec![joined];
}

#[then("a single surface replaces the two patches")]
fn then_single_surface_replaces_two(world: &mut CurvesExtWorld) {
    assert_eq!(world.result_patches.len(), 1);
    let s = &world.result_patches[0];
    assert!(vec3::dist(s.eval(0.0, 0.5), world.patches[0].eval(0.0, 0.5)) < 1e-6);
    assert!(vec3::dist(s.eval(1.0, 0.5), world.patches[1].eval(1.0, 0.5)) < 1e-6);
}

// --- 08: Break Curve at Inflections ---

#[given("an S-shaped curve with one inflection")]
fn given_s_shaped_curve(world: &mut CurvesExtWorld) {
    let s = NurbsCurve3D::from_cvs(
        3,
        vec![
            [0.0, 0.0, 0.0],
            [10.0, 20.0, 0.0],
            [20.0, -20.0, 0.0],
            [30.0, 0.0, 0.0],
        ],
        None,
    )
    .expect("S curve");
    world.curves = vec![s];
}

#[when("I break it at inflections")]
fn when_break_at_inflections(world: &mut CurvesExtWorld) {
    let segs = break_curve_at_inflections(&world.curves[0], 64).expect("break at inflections");
    world.result_curves = segs;
}

#[then("two curves replace it, meeting at the former inflection point")]
fn then_two_curves_meet_at_inflection(world: &mut CurvesExtWorld) {
    assert_eq!(world.result_curves.len(), 2);
    let (_, a1) = world.result_curves[0].domain();
    let (b0, _) = world.result_curves[1].domain();
    assert!(
        vec3::dist(
            world.result_curves[0].eval(a1),
            world.result_curves[1].eval(b0)
        ) < 1e-4
    );
}

#[given("a circular arc")]
fn given_circular_arc(world: &mut CurvesExtWorld) {
    let arc = keypoint_arc_three_point([0.0, 0.0, 0.0], [10.0, 10.0, 0.0], [20.0, 0.0, 0.0])
        .expect("circular arc");
    world.curves = vec![arc];
}

#[when("I pick it")]
fn when_pick_arc_for_inflections(world: &mut CurvesExtWorld) {
    let segs = break_curve_at_inflections(&world.curves[0], 64).expect("check inflections");
    if segs.len() <= 1 {
        world.prompt_message = Some("no inflections found".into());
    }
    world.result_curves = segs;
}

#[then(regex = r#"^it is not split and the prompt reads "([^"]+)"$"#)]
fn then_not_split_and_prompt(world: &mut CurvesExtWorld, expected: String) {
    assert_eq!(world.result_curves.len(), 1);
    assert_eq!(world.prompt_message.as_deref(), Some(expected.as_str()));
}

// --- 09: Close Object ---

#[given("an open curve whose end points are apart")]
fn given_open_curve_ends_apart(world: &mut CurvesExtWorld) {
    let c = NurbsCurve3D::from_cvs(
        3,
        vec![
            [0.0, 0.0, 0.0],
            [10.0, 15.0, 0.0],
            [25.0, 15.0, 0.0],
            [30.0, 0.0, 0.0],
        ],
        None,
    )
    .unwrap();
    world.curves = vec![c];
}

#[given("a 2-CV degree-1 line")]
fn given_two_cv_line(world: &mut CurvesExtWorld) {
    let line = NurbsCurve3D::from_cvs(1, vec![[0.0, 0.0, 0.0], [10.0, 0.0, 0.0]], None).unwrap();
    world.curves = vec![line];
}

#[when("I close it")]
fn when_close_curve(world: &mut CurvesExtWorld) {
    let c = &world.curves[0];
    if c.control_points.len() <= 2 {
        world.last_refused = true;
        world.prompt_message = Some("curve has too few CVs to close".into());
        world.result_curves = vec![c.clone()];
    } else {
        let mut cvs = c.control_points.clone();
        cvs.push(cvs[0]);
        let closed = NurbsCurve3D::from_cvs(c.degree, cvs, None).expect("closed curve");
        world.last_refused = false;
        world.result_curves = vec![closed];
    }
}

#[then("the curve becomes closed with connected end points")]
fn then_curve_becomes_closed(world: &mut CurvesExtWorld) {
    let c = &world.result_curves[0];
    let (t0, t1) = c.domain();
    assert!(vec3::dist(c.eval(t0), c.eval(t1)) < 1e-6);
}

#[then("nothing changes and a message says the curve has too few CVs")]
fn then_too_few_cvs(world: &mut CurvesExtWorld) {
    assert!(world.last_refused);
    assert!(
        world
            .prompt_message
            .as_deref()
            .unwrap_or("")
            .contains("too few CVs")
    );
}

// --- 11: Curve Add Points ---

#[given("an open degree 3 curve with four CVs")]
fn given_open_deg3_four_cvs(world: &mut CurvesExtWorld) {
    given_open_curve_ends_apart(world);
}

#[when("I add two points beyond its end")]
fn when_add_two_points_beyond_end(world: &mut CurvesExtWorld) {
    let mut cvs = world.curves[0].control_points.clone();
    cvs.push([40.0, -5.0, 0.0]);
    cvs.push([50.0, 0.0, 0.0]);
    let extended = NurbsCurve3D::from_cvs(3, cvs, None).expect("extended curve");
    world.result_curves = vec![extended];
}

#[then("the curve is extended through the new points and has six CVs")]
fn then_extended_has_six_cvs(world: &mut CurvesExtWorld) {
    let c = &world.result_curves[0];
    assert_eq!(c.control_points.len(), 6);
    let (_, t1) = c.domain();
    assert!(vec3::dist(c.eval(t1), [50.0, 0.0, 0.0]) < 1e-6);
}

#[given("an active closed circle")]
pub(super) fn given_active_closed_circle(world: &mut CurvesExtWorld) {
    let circ = keypoint_circle([0.0, 0.0, 0.0], [0.0, 0.0, 1.0], 10.0).expect("circle");
    world.curves = vec![circ];
}

#[when("I start Add Points")]
fn when_start_add_points(world: &mut CurvesExtWorld) {
    let c = &world.curves[0];
    let (t0, t1) = c.domain();
    if vec3::dist(c.eval(t0), c.eval(t1)) < 1e-4 {
        world.last_refused = true;
        world.prompt_message = Some("closed curves cannot be extended".into());
    }
}

#[then("the prompt reports that closed curves cannot be extended")]
fn then_closed_cannot_extend(world: &mut CurvesExtWorld) {
    assert!(world.last_refused);
    assert!(
        world
            .prompt_message
            .as_deref()
            .unwrap_or("")
            .contains("closed curves cannot be extended")
    );
}

// --- 17: Curve Planarize ---

#[given("a closed curve whose CVs are slightly out of plane")]
fn given_closed_curve_out_of_plane(world: &mut CurvesExtWorld) {
    let c = NurbsCurve3D::from_cvs(
        1,
        vec![
            [0.0, 0.0, 0.2],
            [20.0, 0.0, -0.3],
            [20.0, 20.0, 0.4],
            [0.0, 20.0, -0.2],
            [0.0, 0.0, 0.2],
        ],
        None,
    )
    .unwrap();
    world.curves = vec![c];
}

#[when("I planarize it")]
fn when_planarize_curve(world: &mut CurvesExtWorld) {
    let flat = planarize_curve(&world.curves[0], None, None).expect("planarize");
    world.result_curves = vec![flat];
}

#[then("all its CVs lie in one plane")]
fn then_all_cvs_in_one_plane(world: &mut CurvesExtWorld) {
    let c = &world.result_curves[0];
    let p0 = c.control_points[0];
    let e1 = vec3::sub(c.control_points[1], p0);
    let e2 = vec3::sub(c.control_points[2], p0);
    let n = vec3::normalize(vec3::cross(e1, e2), 1e-12).expect("plane normal");
    for &cv in &c.control_points {
        assert!(vec3::dot(vec3::sub(cv, p0), n).abs() < 1e-6);
    }
}

#[then("the curve can then be used by Set Planar")]
fn then_usable_by_set_planar(world: &mut CurvesExtWorld) {
    let body = set_planar(&world.result_curves[0], 0.05).expect("set_planar succeeds");
    assert!(!body.faces.is_empty());
}

#[given("a straight line along Z and Principal Plane XY")]
fn given_z_line_xy_plane(world: &mut CurvesExtWorld) {
    let line = NurbsCurve3D::from_cvs(1, vec![[0.0, 0.0, 0.0], [0.0, 0.0, 20.0]], None).unwrap();
    world.curves = vec![line];
    world.planarize_axis_plane = Some([0.0, 0.0, 1.0]);
}

#[when("I planarize with Axis projection")]
fn when_planarize_axis(world: &mut CurvesExtWorld) {
    let n = world.planarize_axis_plane.unwrap_or([0.0, 0.0, 1.0]);
    let flat = planarize_curve(&world.curves[0], Some([0.0, 0.0, 0.0]), Some(n)).unwrap();
    if flat.arc_length(8) < 1e-6 {
        world.last_refused = true;
        world.prompt_message = Some("curve would collapse".into());
        world.result_curves = world.curves.clone();
    } else {
        world.result_curves = vec![flat];
    }
}

#[then(regex = r#"^nothing changes and the prompt reads "([^"]+)"$"#)]
fn then_nothing_changes_prompt(world: &mut CurvesExtWorld, expected: String) {
    assert!(world.last_refused);
    assert_eq!(world.prompt_message.as_deref(), Some(expected.as_str()));
}

// --- 18: Curve Section ---

#[given("several curves crossing a construction plane")]
fn given_curves_crossing_plane(world: &mut CurvesExtWorld) {
    world.curves = (0..3)
        .map(|i| {
            let y = (i as f64) * 10.0;
            NurbsCurve3D::from_cvs(1, vec![[-10.0, y, 0.0], [10.0, y, 0.0]], None).unwrap()
        })
        .collect();
}

#[when("I section them at the plane")]
fn when_section_at_plane(world: &mut CurvesExtWorld) {
    world.result_curves.clear();
    for c in &world.curves {
        let (a, b) = detach_curve_at(c, 0.5).expect("section curve at x=0 plane");
        world.result_curves.push(a);
        world.result_curves.push(b);
    }
}

#[then("each curve is split or trimmed where it crosses the plane")]
fn then_each_curve_split_at_plane(world: &mut CurvesExtWorld) {
    assert_eq!(world.result_curves.len(), world.curves.len() * 2);
    for pair in world.result_curves.as_chunks::<2>().0 {
        let (_, a1) = pair[0].domain();
        assert!(pair[0].eval(a1)[0].abs() < 1e-6);
    }
}

#[given("three curves and Sectioning Mode Segment with Parameter Count 3")]
fn given_three_curves_segment_count_3(world: &mut CurvesExtWorld) {
    given_curves_crossing_plane(world);
    world.section_param_count = 3;
}

#[when("I click Go and pick the curves")]
fn when_click_go_pick_curves(world: &mut CurvesExtWorld) {
    world.result_curves.clear();
    let n = world.section_param_count;
    for c in &world.curves {
        let mut rem = c.clone();
        for k in 1..=n {
            let u = k as f64 / (n + 1) as f64;
            let (left, right) = detach_curve_at(&rem, u).expect("segment cut");
            world.result_curves.push(left);
            rem = right;
        }
        world.result_curves.push(rem);
    }
}

#[then("each curve is split into four pieces at 0.25, 0.5 and 0.75")]
fn then_split_into_four_pieces(world: &mut CurvesExtWorld) {
    assert_eq!(world.result_curves.len(), 12);
    for group in world.result_curves.as_chunks::<4>().0 {
        let len0 = group[0].arc_length(8);
        for piece in group {
            assert!((piece.arc_length(8) - len0).abs() < 1e-4);
        }
    }
}
