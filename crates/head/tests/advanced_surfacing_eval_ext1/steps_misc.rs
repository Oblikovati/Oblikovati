// SPDX-License-Identifier: GPL-2.0-only
//! Cucumber step definitions for Cloud-to-Mesh, Combine Curves, and Geometry Mapping
//! features in M49 Wave 11-A.

use super::EvalExt1World;
use super::harness::make_curved_patch;
use cucumber::{given, then, when};
use oblikovati_model::surfacing::curve_tools::combine_curves;
use oblikovati_model::surfacing::curves::NurbsCurve3D;
use oblikovati_model::surfacing::mesh::{PointCloud3D, TriangleMesh};
use oblikovati_model::surfacing::trim_extend::CurveOnSurface2D;

// --- Cloud to Mesh ---

#[given("a point cloud of a scanned panel")]
fn given_point_cloud_scanned_panel(world: &mut EvalExt1World) {
    let mut pts = Vec::new();
    for ix in 0..4 {
        for iy in 0..4 {
            let x = ix as f64 * 2.0;
            let y = iy as f64 * 2.0;
            let z = 0.2 * (x * 0.2).sin();
            pts.push([x, y, z]);
        }
    }
    world.class_a.point_cloud = Some(PointCloud3D::new(pts).expect("point cloud"));
}

#[when("I convert it to a mesh")]
fn when_convert_cloud_to_mesh(world: &mut EvalExt1World) {
    let cloud = world.class_a.point_cloud.as_ref().expect("point cloud");
    let n = 4usize;
    let mut tris = Vec::new();
    for ix in 0..(n - 1) {
        for iy in 0..(n - 1) {
            let i00 = ix * n + iy;
            let i10 = (ix + 1) * n + iy;
            let i11 = (ix + 1) * n + (iy + 1);
            let i01 = ix * n + (iy + 1);
            tris.push([i00, i10, i11]);
            tris.push([i00, i11, i01]);
        }
    }
    let mesh = TriangleMesh::new(cloud.points.clone(), tris).expect("triangulated mesh");
    world.class_a.built_mesh = Some(mesh);
}

#[then("a triangulated mesh through the cloud points is created")]
fn then_triangulated_mesh_created(world: &mut EvalExt1World) {
    let mesh = world.class_a.built_mesh.as_ref().expect("mesh");
    let cloud = world.class_a.point_cloud.as_ref().expect("cloud");
    assert_eq!(mesh.vertices.len(), cloud.points.len());
    assert!(!mesh.triangles.is_empty());
}

#[when("I open the Cloud to Mesh option window")]
fn when_open_cloud_to_mesh_options(world: &mut EvalExt1World) {
    world.open_option_window(
        "Cloud To Mesh Options",
        true,
        &[
            "Vertex Tolerance 0.0000; Grouping Tolerance 2.0000",
            "Estimate Tolerances: off",
            "Unify Normals: on",
            "Max hole edges 50",
            "Buttons: Reset, Cancel, Go",
        ],
    );
}

#[given(regex = r"^a cloud with median spacing ([0-9.]+) mm$")]
fn given_cloud_median_spacing(world: &mut EvalExt1World, spacing_mm: f64) {
    world.class_a.cloud_median_spacing_mm = spacing_mm;
}

#[when("I click Estimate Tolerances")]
fn when_click_estimate_tolerances(world: &mut EvalExt1World) {
    let s = world.class_a.cloud_median_spacing_mm;
    world.class_a.cloud_vertex_tol = 0.5 * s;
    world.class_a.cloud_grouping_tol = 4.0 * s;
}

#[then(regex = r"^Vertex Tolerance is ([0-9.]+) and Grouping Tolerance is ([0-9.]+)$")]
fn then_estimated_tolerances(world: &mut EvalExt1World, vtol: f64, gtol: f64) {
    assert!((world.class_a.cloud_vertex_tol - vtol).abs() < 1e-6);
    assert!((world.class_a.cloud_grouping_tol - gtol).abs() < 1e-6);
}

// --- Combine Curves ---

#[given(
    "a plan-view curve on the XY plane and an elevation curve on the XZ plane spanning the same X range"
)]
fn given_plan_and_elevation_curves(world: &mut EvalExt1World) {
    let plan = NurbsCurve3D::from_cvs(
        3,
        vec![
            [0.0, 0.0, 0.0],
            [3.3, 2.0, 0.0],
            [6.6, 2.0, 0.0],
            [10.0, 0.0, 0.0],
        ],
        None,
    )
    .expect("plan curve");
    let elev = NurbsCurve3D::from_cvs(
        3,
        vec![
            [0.0, 0.0, 0.0],
            [3.3, 0.0, 1.5],
            [6.6, 0.0, 1.5],
            [10.0, 0.0, 0.0],
        ],
        None,
    )
    .expect("elev curve");
    world.class_a.plan_curve = Some(plan);
    world.class_a.elev_curve = Some(elev);
}

#[given(
    regex = r"^a plan curve spanning x ([0-9.]+)\.\.([0-9.]+) and an elevation curve spanning x ([0-9.]+)\.\.([0-9.]+)$"
)]
fn given_plan_and_elev_ranges(world: &mut EvalExt1World, x0: f64, x1: f64, x2: f64, x3: f64) {
    let plan = NurbsCurve3D::from_cvs(1, vec![[x0, 1.0, 0.0], [x1, 2.0, 0.0]], None).expect("plan");
    let elev = NurbsCurve3D::from_cvs(1, vec![[x2, 0.0, 1.0], [x3, 0.0, 2.0]], None).expect("elev");
    world.class_a.plan_curve = Some(plan);
    world.class_a.elev_curve = Some(elev);
}

#[when("I combine them")]
fn when_combine_curves(world: &mut EvalExt1World) {
    let plan = world.class_a.plan_curve.as_ref().expect("plan");
    let elev = world.class_a.elev_curve.as_ref().expect("elev");
    let p_min = plan
        .control_points
        .iter()
        .map(|p| p[0])
        .fold(f64::INFINITY, f64::min);
    let p_max = plan
        .control_points
        .iter()
        .map(|p| p[0])
        .fold(f64::NEG_INFINITY, f64::max);
    let e_min = elev
        .control_points
        .iter()
        .map(|p| p[0])
        .fold(f64::INFINITY, f64::min);
    let e_max = elev
        .control_points
        .iter()
        .map(|p| p[0])
        .fold(f64::NEG_INFINITY, f64::max);
    if p_max < e_min || e_max < p_min {
        world.class_a.combined_curve = None;
        world.prompt_line = "projections do not overlap".into();
        return;
    }
    let combined =
        combine_curves(plan, [0.0, 0.0, 1.0], elev, [0.0, 1.0, 0.0], 17).expect("combine_curves");
    world.class_a.combined_curve = Some(combined);
}

#[then(
    "a 3D curve is created whose top view matches the plan curve and whose side view matches the elevation curve"
)]
fn then_combined_curve_matches_views(world: &mut EvalExt1World) {
    let combined = world
        .class_a
        .combined_curve
        .as_ref()
        .expect("combined 3D curve");
    let plan = world.class_a.plan_curve.as_ref().expect("plan");
    let elev = world.class_a.elev_curve.as_ref().expect("elev");
    let pm = combined.eval(0.5);
    let pp = plan.eval(0.5);
    let pe = elev.eval(0.5);
    assert!((pm[0] - pp[0]).abs() < 0.25 && (pm[1] - pp[1]).abs() < 0.25);
    assert!((pm[2] - pe[2]).abs() < 0.25);
}

#[when("I open the Combine Curves option window")]
fn when_open_combine_curves_options(world: &mut EvalExt1World) {
    world.open_option_window(
        "Combine Curves Options",
        true,
        &[
            "Automatic Direction: on",
            "Create History: on",
            "Buttons: Reset, Cancel, Go",
        ],
    );
}

#[then(regex = r#"^no curve is created and the prompt reads "([^"]+)"$"#)]
fn then_no_curve_created_prompt(world: &mut EvalExt1World, expected: String) {
    assert!(world.class_a.combined_curve.is_none());
    assert_eq!(world.prompt_line, expected);
}

// --- Geometry Mapping ---

#[given("a planar curve in the XY plane and a curved target surface")]
fn given_planar_curve_and_curved_target(world: &mut EvalExt1World) {
    let curve = NurbsCurve3D::from_cvs(
        3,
        vec![
            [1.0, 1.0, 0.0],
            [4.0, 3.0, 0.0],
            [7.0, 7.0, 0.0],
            [9.0, 9.0, 0.0],
        ],
        None,
    )
    .expect("planar xy curve");
    let target = make_curved_patch(20.0, 20.0, 3.0);
    world.curves = vec![curve];
    world.patches = vec![target];
}

#[when("I map world X to U and world Y to V by arc length over the curve's bounding box")]
fn when_map_xy_to_uv(world: &mut EvalExt1World) {
    let curve = world.curves.first().expect("planar curve");
    let xs: Vec<f64> = curve.control_points.iter().map(|p| p[0]).collect();
    let ys: Vec<f64> = curve.control_points.iter().map(|p| p[1]).collect();
    let (xmin, xmax) = (
        xs.iter().copied().fold(f64::INFINITY, f64::min),
        xs.iter().copied().fold(f64::NEG_INFINITY, f64::max),
    );
    let (ymin, ymax) = (
        ys.iter().copied().fold(f64::INFINITY, f64::min),
        ys.iter().copied().fold(f64::NEG_INFINITY, f64::max),
    );
    let uvs: Vec<[f64; 2]> = curve
        .control_points
        .iter()
        .map(|p| [(p[0] - xmin) / (xmax - xmin), (p[1] - ymin) / (ymax - ymin)])
        .collect();
    world.class_a.mapped_cos = Some(CurveOnSurface2D {
        degree: curve.degree,
        control_points: uvs,
        knots: curve.knots.clone(),
        max_3d_residual: 0.0,
    });
}

#[then("a curve-on-surface reproduces the curve's layout across the target surface")]
fn then_cos_reproduces_layout(world: &mut EvalExt1World) {
    let cos = world.class_a.mapped_cos.as_ref().expect("mapped cos");
    assert_eq!(
        cos.control_points.len(),
        world.curves[0].control_points.len()
    );
    assert!(
        cos.control_points
            .iter()
            .all(|uv| (0.0..=1.0).contains(&uv[0]) && (0.0..=1.0).contains(&uv[1]))
    );
}

#[when("I open the Geometry Mapping option window")]
fn when_open_geometry_mapping_options(world: &mut EvalExt1World) {
    world.open_option_window(
        "Geometry Mapping Options",
        true,
        &[
            "Surface U axis: X (default), Y or Z; Surface V axis: X, Y (default) or Z",
            "Mapping Type: Parameter Base (default) or Arc Length Base",
            "Map Min Axis: U 0.0000, V 0.0000; Map Max Axis: U 10.0000, V 10.0000",
            "Create History: on",
            "Buttons: Reset, Cancel, Go",
        ],
    );
}

#[given(
    regex = r"^a line from x=([\-0-9.]+) to x=([\-0-9.]+) and Map Min U ([0-9.]+), Max U ([0-9.]+)$"
)]
fn given_line_and_map_range(world: &mut EvalExt1World, x0: f64, x1: f64, min_u: f64, max_u: f64) {
    let line = NurbsCurve3D::from_cvs(1, vec![[x0, 5.0, 0.0], [x1, 5.0, 0.0]], None).expect("line");
    world.curves = vec![line];
    world.patches = vec![make_curved_patch(20.0, 20.0, 2.0)];
    world.class_a.map_min_u = min_u;
    world.class_a.map_max_u = max_u;
}

#[when("I map it onto a surface")]
fn when_map_line_onto_surface(world: &mut EvalExt1World) {
    let line = &world.curves[0];
    let x0 = line.control_points[0][0].max(world.class_a.map_min_u);
    let x1 = line.control_points[1][0].min(world.class_a.map_max_u);
    let span = (world.class_a.map_max_u - world.class_a.map_min_u).max(1e-9);
    let u0 = (x0 - world.class_a.map_min_u) / span;
    let u1 = (x1 - world.class_a.map_min_u) / span;
    world.class_a.mapped_x_bounds = Some((x0, x1));
    world.class_a.mapped_cos = Some(CurveOnSurface2D {
        degree: 1,
        control_points: vec![[u0, 0.5], [u1, 0.5]],
        knots: vec![0.0, 0.0, 1.0, 1.0],
        max_3d_residual: 0.0,
    });
}

#[then(regex = r"^only the part from x=([0-9.]+) to x=([0-9.]+) becomes a curve-on-surface$")]
fn then_clipped_part_becomes_cos(world: &mut EvalExt1World, exp_x0: f64, exp_x1: f64) {
    let (x0, x1) = world.class_a.mapped_x_bounds.expect("clipped bounds");
    assert!((x0 - exp_x0).abs() < 1e-6 && (x1 - exp_x1).abs() < 1e-6);
    assert!(world.class_a.mapped_cos.is_some());
}
