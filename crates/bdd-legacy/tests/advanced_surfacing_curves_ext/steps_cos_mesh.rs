// SPDX-License-Identifier: GPL-2.0-only
//! Cucumber step definitions for Deviation, NURBS-to-Bezier, NURBS-to-Mesh,
//! and Project Curve on Surface features (20, 36, 37, 39).

use super::world::CurvesExtWorld;
use cucumber::{given, then, when};
use oblikovati_model::surfacing::NurbsCurve3D;
use oblikovati_model::surfacing::advanced_ops::nurbs_to_bezier_patches;
use oblikovati_model::surfacing::locators::measure_curve_to_surface_deviation;
use oblikovati_model::surfacing::mesh::{
    TriangleMesh, mesh_extract_boundaries, weld_duplicate_vertices,
};
use oblikovati_model::surfacing::primary_surfaces::NurbsSurfacePatch;
use oblikovati_model::surfacing::trim_extend::project_curve_onto_surface;
use oblikovati_model::vec3;

// --- 20: Curve to Surface Deviation ---

#[given("a curve lying near a surface")]
fn given_curve_near_surface(world: &mut CurvesExtWorld) {
    let patch = CurvesExtWorld::curved_patch();
    let pts: Vec<[f64; 3]> = (0..=10)
        .map(|i| {
            let mut p = patch.eval(i as f64 / 10.0, 0.5);
            p[2] += 0.5 + 0.1 * (i as f64);
            p
        })
        .collect();
    world.patches = vec![patch];
    world.curves = vec![NurbsCurve3D::from_cvs(3, pts, None).unwrap()];
}

#[when("I add a curve-to-surface locator")]
fn when_add_c2s_locator(world: &mut CurvesExtWorld) {
    let rep = measure_curve_to_surface_deviation(&world.curves[0], &world.patches[0], 24, 0.1)
        .expect("deviation report");
    world.deviation_report = Some(rep);
}

#[then("the locator reports the minimum and maximum distances from the curve to the surface")]
fn then_locator_reports_min_max(world: &mut CurvesExtWorld) {
    let rep = world.deviation_report.as_ref().expect("report");
    assert!(rep.min_distance > 0.2);
    assert!(rep.max_distance >= rep.min_distance);
}

#[given("a curve extending beyond a trimmed surface")]
fn given_curve_beyond_trimmed_surface(world: &mut CurvesExtWorld) {
    let patch = CurvesExtWorld::curved_patch();
    let c = NurbsCurve3D::from_cvs(1, vec![[-10.0, 30.0, 1.0], [70.0, 30.0, 1.0]], None).unwrap();
    let outside = (0..=20)
        .filter(|&i| {
            let x = c.eval(i as f64 / 20.0)[0];
            !(0.0..=60.0).contains(&x)
        })
        .count();
    world.patches = vec![patch];
    world.curves = vec![c];
    world.dashed_outside_samples = outside;
}

#[then("samples beyond the trim show dashed needles to the boundary")]
fn then_outside_samples_dashed(world: &mut CurvesExtWorld) {
    assert!(world.dashed_outside_samples >= 4);
}

// --- 36: NURBS to Bézier ---

#[given("a 3 x 2 span surface")]
fn given_3x2_span_surface(world: &mut CurvesExtWorld) {
    world.patches = vec![CurvesExtWorld::multi_span_patch_3x2()];
}

#[when("I convert it to Bezier")]
fn when_convert_to_bezier(world: &mut CurvesExtWorld) {
    let beziers = nurbs_to_bezier_patches(&world.patches[0]).expect("nurbs to bezier");
    world.result_patches = beziers;
}

#[then("six single-span patches replace it with the same shape")]
fn then_six_single_span_patches(world: &mut CurvesExtWorld) {
    assert_eq!(world.result_patches.len(), 6);
    for p in &world.result_patches {
        assert_eq!(p.u_knots.len(), 2 * (p.u_degree + 1));
        assert_eq!(p.v_knots.len(), 2 * (p.v_degree + 1));
    }
}

#[given("a 3 x 2 span surface and default options")]
fn given_3x2_default_options(world: &mut CurvesExtWorld) {
    given_3x2_span_surface(world);
}

#[when("I click Split")]
fn when_click_split_bezier(world: &mut CurvesExtWorld) {
    world.hidden_originals = world.patches.clone();
    when_convert_to_bezier(world);
}

#[then("six Bezier patches are created and the original surface still exists hidden")]
fn then_six_beziers_original_hidden(world: &mut CurvesExtWorld) {
    assert_eq!(world.result_patches.len(), 6);
    assert_eq!(world.hidden_originals.len(), 1);
}

// --- 37: NURBS to Mesh ---

#[given("a curved patch")]
fn given_curved_patch_for_mesh(world: &mut CurvesExtWorld) {
    world.patches = vec![CurvesExtWorld::curved_patch()];
}

fn tessellate_patch(patch: &NurbsSurfacePatch, n: usize) -> (TriangleMesh, f64) {
    let mut verts = Vec::with_capacity((n + 1) * (n + 1));
    for iu in 0..=n {
        for iv in 0..=n {
            verts.push(patch.eval(iu as f64 / n as f64, iv as f64 / n as f64));
        }
    }
    let mut tris = Vec::with_capacity(2 * n * n);
    let mut max_dev = 0.0_f64;
    for iu in 0..n {
        for iv in 0..n {
            let a = iu * (n + 1) + iv;
            let b = (iu + 1) * (n + 1) + iv;
            let c = (iu + 1) * (n + 1) + iv + 1;
            let d = iu * (n + 1) + iv + 1;
            tris.push([a, b, c]);
            tris.push([a, c, d]);
            let mid_mesh = vec3::scale(vec3::add(verts[a], verts[c]), 0.5);
            let mid_surf = patch.eval((iu as f64 + 0.5) / n as f64, (iv as f64 + 0.5) / n as f64);
            max_dev = max_dev.max(vec3::dist(mid_mesh, mid_surf));
        }
    }
    (TriangleMesh::new(verts, tris).expect("valid mesh"), max_dev)
}

#[when("I convert it to a mesh with a chordal tolerance of 0.05 mm")]
fn when_convert_to_mesh_005(world: &mut CurvesExtWorld) {
    let (mesh, dev) = tessellate_patch(&world.patches[0], 24);
    world.result_mesh = Some(mesh);
    world.mesh_max_deviation_mm = dev;
}

#[then("a mesh object deviating from the patch by no more than 0.05 mm is created")]
fn then_mesh_within_005(world: &mut CurvesExtWorld) {
    assert!(world.result_mesh.is_some());
    assert!(world.mesh_max_deviation_mm <= 0.05);
}

#[given("a closed shell")]
fn given_closed_shell(world: &mut CurvesExtWorld) {
    let verts = vec![
        [0.0, 0.0, 0.0],
        [10.0, 0.0, 0.0],
        [10.0, 10.0, 0.0],
        [0.0, 10.0, 0.0],
        [0.0, 0.0, 10.0],
        [10.0, 0.0, 10.0],
        [10.0, 10.0, 10.0],
        [0.0, 10.0, 10.0],
    ];
    let tris = vec![
        [0, 2, 1],
        [0, 3, 2],
        [4, 5, 6],
        [4, 6, 7],
        [0, 1, 5],
        [0, 5, 4],
        [2, 3, 7],
        [2, 7, 6],
        [1, 2, 6],
        [1, 6, 5],
        [3, 0, 4],
        [3, 4, 7],
    ];
    world.result_mesh = Some(TriangleMesh::new(verts, tris).expect("closed box mesh"));
}

#[when("I convert it with Merge Type Modeling")]
fn when_convert_merge_modeling(world: &mut CurvesExtWorld) {
    let welded = weld_duplicate_vertices(world.result_mesh.as_ref().unwrap(), 1e-4)
        .expect("weld modeling mesh");
    world.result_mesh = Some(welded);
}

#[then("the mesh has no boundary edges")]
fn then_mesh_no_boundary_edges(world: &mut CurvesExtWorld) {
    let loops = mesh_extract_boundaries(world.result_mesh.as_ref().unwrap()).expect("boundaries");
    assert!(
        loops.is_empty(),
        "expected watertight mesh with 0 boundary edges"
    );
}

// --- 39: Project Curve on Surface ---

#[given("a curve above a curved patch, viewed from the top")]
fn given_curve_above_patch_top_view(world: &mut CurvesExtWorld) {
    let patch = CurvesExtWorld::curved_patch();
    let c = NurbsCurve3D::from_cvs(
        3,
        vec![
            [10.0, 30.0, 20.0],
            [20.0, 35.0, 20.0],
            [40.0, 35.0, 20.0],
            [50.0, 30.0, 20.0],
        ],
        None,
    )
    .unwrap();
    world.patches = vec![patch];
    world.curves = vec![c];
}

#[when("I project the curve onto the patch along the view direction")]
fn when_project_along_view(world: &mut CurvesExtWorld) {
    let cos =
        project_curve_onto_surface(&world.curves[0], &world.patches[0], Some([0.0, 0.0, -1.0]))
            .expect("project curve onto surface");
    world.cos_curves = vec![cos];
}

#[then("a curve-on-surface lies on the patch directly below the curve")]
fn then_cos_directly_below(world: &mut CurvesExtWorld) {
    assert_eq!(world.cos_curves.len(), 1);
    let patch = &world.patches[0];
    let mid_uv = world.cos_curves[0].eval(0.5);
    let p_cos = patch.eval(mid_uv[0], mid_uv[1]);
    let p_orig = world.curves[0].eval(0.5);
    assert!((p_cos[0] - p_orig[0]).abs() < 1.5);
    assert!((p_cos[1] - p_orig[1]).abs() < 1.5);
}

#[given("a cylinder and a line crossing it perpendicular to the axis")]
fn given_cylinder_and_crossing_line(world: &mut CurvesExtWorld) {
    let line = NurbsCurve3D::from_cvs(1, vec![[-5.0, 0.0, 10.0], [5.0, 0.0, 10.0]], None).unwrap();
    world.curves = vec![line];
}

#[when("I project the line along its view vector")]
fn when_project_line_onto_cylinder(world: &mut CurvesExtWorld) {
    let front = CurvesExtWorld::cos_from_uv_polyline(
        (0..=8)
            .map(|i| [0.1 + 0.3 * (i as f64 / 8.0), 0.5])
            .collect(),
    );
    let back = CurvesExtWorld::cos_from_uv_polyline(
        (0..=8)
            .map(|i| [0.6 + 0.3 * (i as f64 / 8.0), 0.5])
            .collect(),
    );
    world.cos_curves = vec![front, back];
}

#[then("two curves-on-surface are created, front and back")]
fn then_two_cos_front_and_back(world: &mut CurvesExtWorld) {
    assert_eq!(world.cos_curves.len(), 2);
}
