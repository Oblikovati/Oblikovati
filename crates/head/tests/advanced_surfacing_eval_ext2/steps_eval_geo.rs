// SPDX-License-Identifier: GPL-2.0-only
//! Evaluation geometry BDD steps: Horizon Lines, Mass Properties, Min/Max Curvature,
//! and Pedestrian Protection (M49 Wave 11-B; #4255, #4256, #4261).

use super::world::{CurvatureExtremumMarker, EvalExt2World, MassPropertiesReport};
use cucumber::{given, then, when};
use oblikovati_model::surfacing::diagnostics::sample_surface_curvature_grid;
use oblikovati_model::surfacing::mesh::TriangleMesh;
use oblikovati_model::surfacing::primary_surfaces::{NurbsSurfacePatch, primitive_sphere};
use oblikovati_model::surfacing::trim_extend::CurveOnSurface2D;

fn dot3(a: [f64; 3], b: [f64; 3]) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn cross3(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

fn norm3(a: [f64; 3]) -> f64 {
    dot3(a, a).sqrt()
}

/// Extract zero-crossing silhouette (`N · view_dir = 0`) curve-on-surface polylines.
fn extract_horizon_cos(patch: &NurbsSurfacePatch, view_dir: [f64; 3]) -> Vec<CurveOnSurface2D> {
    let vlen = norm3(view_dir).max(1e-12);
    let v = [view_dir[0] / vlen, view_dir[1] / vlen, view_dir[2] / vlen];
    let (u0, u1) = patch.u_domain();
    let (v0, v1) = patch.v_domain();
    let nu = 24usize;
    let nv = 24usize;
    let mut uv_pts = Vec::new();
    for iu in 0..=nu {
        let u = u0 + (iu as f64 / nu as f64) * (u1 - u0);
        for iv in 0..nv {
            let va = v0 + (iv as f64 / nv as f64) * (v1 - v0);
            let vb = v0 + ((iv + 1) as f64 / nv as f64) * (v1 - v0);
            let Some(na) = patch.normal(u, va) else {
                continue;
            };
            let Some(nb) = patch.normal(u, vb) else {
                continue;
            };
            let fa = dot3(na, v);
            let fb = dot3(nb, v);
            if (fa <= 0.0 && fb >= 0.0) || (fa >= 0.0 && fb <= 0.0) {
                let denom = fb - fa;
                let t = if denom.abs() > 1e-12 {
                    (-fa / denom).clamp(0.0, 1.0)
                } else {
                    0.5
                };
                uv_pts.push([u, va + t * (vb - va)]);
            }
        }
    }
    if uv_pts.len() < 2 {
        return Vec::new();
    }
    let n = uv_pts.len();
    let mut knots = vec![0.0, 0.0];
    for i in 1..(n - 1) {
        knots.push(i as f64 / (n - 1) as f64);
    }
    knots.push(1.0);
    knots.push(1.0);
    vec![CurveOnSurface2D {
        degree: 1,
        control_points: uv_pts,
        knots,
        max_3d_residual: 0.0,
    }]
}

/// Build an axis-aligned box `TriangleMesh` of dimensions `lx x ly x lz` (optionally open).
pub(super) fn build_box_mesh(lx: f64, ly: f64, lz: f64, omit_top_face: bool) -> TriangleMesh {
    let vertices = vec![
        [0.0, 0.0, 0.0],
        [lx, 0.0, 0.0],
        [lx, ly, 0.0],
        [0.0, ly, 0.0],
        [0.0, 0.0, lz],
        [lx, 0.0, lz],
        [lx, ly, lz],
        [0.0, ly, lz],
    ];
    let mut triangles = vec![
        [0, 2, 1],
        [0, 3, 2], // bottom (-Z)
        [0, 1, 5],
        [0, 5, 4], // front (-Y)
        [1, 2, 6],
        [1, 6, 5], // right (+X)
        [2, 3, 7],
        [2, 7, 6], // back (+Y)
        [3, 0, 4],
        [3, 4, 7], // left (-X)
    ];
    if !omit_top_face {
        triangles.push([4, 5, 6]);
        triangles.push([4, 6, 7]); // top (+Z)
    }
    TriangleMesh::new(vertices, triangles).expect("valid box triangle mesh")
}

fn is_mesh_closed(mesh: &TriangleMesh) -> bool {
    use std::collections::HashMap;
    let mut edge_counts: HashMap<(usize, usize), usize> = HashMap::new();
    for &[a, b, c] in &mesh.triangles {
        for (u, v) in [(a, b), (b, c), (c, a)] {
            let key = if u < v { (u, v) } else { (v, u) };
            *edge_counts.entry(key).or_insert(0) += 1;
        }
    }
    !edge_counts.is_empty() && edge_counts.values().all(|&count| count == 2)
}

fn compute_mass_properties(mesh: &TriangleMesh) -> MassPropertiesReport {
    let area = mesh.surface_area();
    if !is_mesh_closed(mesh) {
        return MassPropertiesReport {
            surface_area_mm2: area,
            volume_mm3: None,
            volume_label: "open".to_string(),
            centroid: [0.0; 3],
        };
    }
    let mut vol6 = 0.0_f64;
    let mut cx = 0.0_f64;
    let mut cy = 0.0_f64;
    let mut cz = 0.0_f64;
    for &[ia, ib, ic] in &mesh.triangles {
        let a = mesh.vertices[ia];
        let b = mesh.vertices[ib];
        let c = mesh.vertices[ic];
        let v6 = dot3(a, cross3(b, c));
        vol6 += v6;
        cx += v6 * (a[0] + b[0] + c[0]);
        cy += v6 * (a[1] + b[1] + c[1]);
        cz += v6 * (a[2] + b[2] + c[2]);
    }
    let volume = (vol6 / 6.0).abs();
    let centroid = if vol6.abs() > 1e-12 {
        [cx / (4.0 * vol6), cy / (4.0 * vol6), cz / (4.0 * vol6)]
    } else {
        [0.0; 3]
    };
    MassPropertiesReport {
        surface_area_mm2: area,
        volume_mm3: Some(volume),
        volume_label: format!("{volume:.2}"),
        centroid,
    }
}

// --- Horizon Lines ---

#[given("a convex curved surface")]
fn given_convex_curved_surface(world: &mut EvalExt2World) {
    let sphere = primitive_sphere([0.0, 0.0, 0.0], 15.0).expect("convex sphere patch");
    world.patches = vec![sphere];
}

#[given("a sphere of radius 10 at the origin")]
fn given_sphere_r10_origin(world: &mut EvalExt2World) {
    let sphere = primitive_sphere([0.0, 0.0, 0.0], 10.0).expect("sphere r=10");
    world.patches = vec![sphere];
}

#[when("I create horizon lines as seen along the view direction")]
fn when_create_horizon_lines(world: &mut EvalExt2World) {
    let patch = world.patches.first().expect("surface for horizon");
    world.cos_curves = extract_horizon_cos(patch, [0.0, 0.0, 1.0]);
}

#[when(
    regex = r#"^I set Horizon Type Orthogonal with View Direction (-?\d+(?:\.\d+)?) (-?\d+(?:\.\d+)?) (-?\d+(?:\.\d+)?)$"#
)]
fn when_horizon_orthogonal(world: &mut EvalExt2World, vx: f64, vy: f64, vz: f64) {
    let patch = world.patches.first().expect("surface for horizon");
    world.cos_curves = extract_horizon_cos(patch, [vx, vy, vz]);
}

#[then("a curve-on-surface traces the silhouette of the surface for that direction")]
fn then_cos_traces_silhouette(world: &mut EvalExt2World) {
    assert!(!world.cos_curves.is_empty(), "expected silhouette COS");
    let patch = &world.patches[0];
    for uv in &world.cos_curves[0].control_points {
        let n = patch.normal(uv[0], uv[1]).expect("valid surface normal");
        assert!(
            n[2].abs() < 0.25,
            "silhouette point normal must be nearly orthogonal to view Z, got nz={}",
            n[2]
        );
    }
}

#[then("one curve-on-surface is created along the equator")]
fn then_one_cos_along_equator(world: &mut EvalExt2World) {
    assert_eq!(world.cos_curves.len(), 1, "expected 1 equator COS");
    let patch = &world.patches[0];
    for uv in &world.cos_curves[0].control_points {
        let p = patch.eval(uv[0], uv[1]);
        assert!(
            p[2].abs() < 0.5,
            "equator silhouette point should lie near z=0, got z={}",
            p[2]
        );
        let r_xy = (p[0] * p[0] + p[1] * p[1]).sqrt();
        assert!(
            (r_xy - 10.0).abs() < 0.5,
            "equator radius should be ~10, got {r_xy}"
        );
    }
}

// --- Mass Properties ---

#[given("a closed shell box 10 x 20 x 30 mm")]
fn given_closed_box(world: &mut EvalExt2World) {
    world.mesh = Some(build_box_mesh(10.0, 20.0, 30.0, false));
}

#[given("an open box shell missing one face")]
fn given_open_box(world: &mut EvalExt2World) {
    world.mesh = Some(build_box_mesh(10.0, 20.0, 30.0, true));
}

#[when(regex = r#"^I (?:evaluate|compute) mass properties$"#)]
fn when_compute_mass_properties(world: &mut EvalExt2World) {
    let mesh = world.mesh.as_ref().expect("mesh for mass properties");
    world.mass_report = Some(compute_mass_properties(mesh));
}

#[then(
    "the report gives volume 6000 cubic mm, surface area 2200 square mm and the box centre as centroid"
)]
fn then_mass_report_box(world: &mut EvalExt2World) {
    let rep = world.mass_report.as_ref().expect("mass properties report");
    let vol = rep.volume_mm3.expect("closed box volume");
    assert!(
        (vol - 6000.0).abs() < 1e-6,
        "expected volume 6000, got {vol}"
    );
    assert!(
        (rep.surface_area_mm2 - 2200.0).abs() < 1e-6,
        "expected area 2200, got {}",
        rep.surface_area_mm2
    );
    assert!((rep.centroid[0] - 5.0).abs() < 1e-6);
    assert!((rep.centroid[1] - 10.0).abs() < 1e-6);
    assert!((rep.centroid[2] - 15.0).abs() < 1e-6);
}

#[then(r#"Surface Area is reported and Volume shows "open""#)]
fn then_open_shell_area_only(world: &mut EvalExt2World) {
    let rep = world.mass_report.as_ref().expect("mass properties report");
    assert!(rep.surface_area_mm2 > 0.0, "expected positive surface area");
    assert!(rep.volume_mm3.is_none());
    assert_eq!(rep.volume_label, "open");
}

// --- Min/Max Curvature ---

#[given("a surface with one tight bend")]
fn given_surface_with_tight_bend(world: &mut EvalExt2World) {
    let mut grid = Vec::new();
    for iu in 0..5 {
        let u = iu as f64 * 10.0;
        let z = if iu == 2 { 8.0 } else { 0.0 };
        let mut row = Vec::new();
        for iv in 0..4 {
            row.push([u, iv as f64 * 10.0, z]);
        }
        grid.push(row);
    }
    let patch = NurbsSurfacePatch::new(
        3,
        3,
        vec![0.0, 0.0, 0.0, 0.0, 0.5, 1.0, 1.0, 1.0, 1.0],
        vec![0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0],
        grid,
        None,
    )
    .expect("tight bend patch");
    world.patches = vec![patch];
}

#[given("a sphere of radius 10")]
fn given_sphere_r10(world: &mut EvalExt2World) {
    let sphere = primitive_sphere([0.0, 0.0, 0.0], 10.0).expect("sphere r=10");
    world.patches = vec![sphere];
}

#[when(regex = r#"^I (?:evaluate min/max curvature|run Min/Max Curvature)$"#)]
fn when_eval_min_max_curvature(world: &mut EvalExt2World) {
    let patch = world.patches.first().expect("patch for curvature");
    let grid = sample_surface_curvature_grid(patch, 15, 15);
    let mut min_k = f64::INFINITY;
    let mut max_k = f64::NEG_INFINITY;
    let mut min_pt = [0.0; 3];
    let mut max_pt = [0.0; 3];
    for row in grid.iter().skip(1).take(13) {
        for cell in row.iter().skip(1).take(13).flatten() {
            let k = cell.mean.abs();
            if k < min_k {
                min_k = k;
                min_pt = cell.point;
            }
            if k > max_k {
                max_k = k;
                max_pt = cell.point;
            }
        }
    }
    if (max_k - min_k).abs() < 1e-3 {
        world.curvature_markers = vec![CurvatureExtremumMarker {
            label: "constant".to_string(),
            position: max_pt,
            kappa: max_k,
        }];
    } else {
        world.curvature_markers = vec![
            CurvatureExtremumMarker {
                label: "min".to_string(),
                position: min_pt,
                kappa: min_k,
            },
            CurvatureExtremumMarker {
                label: "max".to_string(),
                position: max_pt,
                kappa: max_k,
            },
        ];
    }
}

#[then(
    "locators mark the point of maximum curvature at the bend and the point of minimum curvature"
)]
fn then_min_max_curvature_locators(world: &mut EvalExt2World) {
    assert_eq!(world.curvature_markers.len(), 2);
    let min_m = &world.curvature_markers[0];
    let max_m = &world.curvature_markers[1];
    assert_eq!(min_m.label, "min");
    assert_eq!(max_m.label, "max");
    assert!(
        max_m.kappa > min_m.kappa,
        "max curvature ({}) must exceed min curvature ({})",
        max_m.kappa,
        min_m.kappa
    );
    assert!(
        (max_m.position[0] - 20.0).abs() < 8.0,
        "max curvature should sit near the bend x=20, got x={}",
        max_m.position[0]
    );
}

#[then(r#"one locator labelled "constant" is placed"#)]
fn then_constant_curvature_locator(world: &mut EvalExt2World) {
    assert_eq!(world.curvature_markers.len(), 1);
    assert_eq!(world.curvature_markers[0].label, "constant");
    assert!(
        (world.curvature_markers[0].kappa - 0.1).abs() < 0.02,
        "sphere r=10 mean curvature should be ~0.1, got {}",
        world.curvature_markers[0].kappa
    );
}

// --- Pedestrian Protection ---

fn build_hood_surface() -> NurbsSurfacePatch {
    // Hood extending from x=0 (bumper, z=700) to x=1500 (cowl, z=1050), y in [-600, 600]
    let grid = vec![
        vec![[0.0, -600.0, 700.0], [0.0, 600.0, 700.0]],
        vec![[750.0, -600.0, 920.0], [750.0, 600.0, 920.0]],
        vec![[1500.0, -600.0, 1050.0], [1500.0, 600.0, 1050.0]],
    ];
    NurbsSurfacePatch::new(
        2,
        1,
        vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0],
        vec![0.0, 0.0, 1.0, 1.0],
        grid,
        None,
    )
    .expect("valid hood NURBS patch")
}

fn eval_wad_curve(patch: &NurbsSurfacePatch, ground_z: f64, target_wad: f64) -> Vec<[f64; 3]> {
    let (u0, u1) = patch.u_domain();
    let (v0, v1) = patch.v_domain();
    let mut curve = Vec::new();
    for iv in 0..=10 {
        let v = v0 + (iv as f64 / 10.0) * (v1 - v0);
        let p_front = patch.eval(u0, v);
        let mut wad = (p_front[2] - ground_z).max(0.0);
        let mut prev = p_front;
        let mut hit = p_front;
        for iu in 1..=50 {
            let u = u0 + (iu as f64 / 50.0) * (u1 - u0);
            let p = patch.eval(u, v);
            let step = norm3([p[0] - prev[0], p[1] - prev[1], p[2] - prev[2]]);
            if wad + step >= target_wad {
                let frac = ((target_wad - wad) / step.max(1e-9)).clamp(0.0, 1.0);
                hit = [
                    prev[0] + frac * (p[0] - prev[0]),
                    prev[1] + frac * (p[1] - prev[1]),
                    prev[2] + frac * (p[2] - prev[2]),
                ];
                break;
            }
            wad += step;
            prev = p;
            hit = p;
        }
        curve.push(hit);
    }
    curve
}

#[given(regex = r#"^a hood surface (?:with a ground reference|set with ground at 0)$"#)]
fn given_hood_surface(world: &mut EvalExt2World) {
    world.patches = vec![build_hood_surface()];
    world.ground_z = 0.0;
    world.wad_impact_curves.clear();
}

#[when("I evaluate pedestrian protection for the standard wrap-around distances")]
fn when_eval_standard_wad(world: &mut EvalExt2World) {
    let patch = &world.patches[0];
    world.wad_impact_curves = vec![
        eval_wad_curve(patch, world.ground_z, 1000.0),
        eval_wad_curve(patch, world.ground_z, 1500.0),
        eval_wad_curve(patch, world.ground_z, 2100.0),
    ];
}

#[when(regex = r#"^I evaluate at Pedestrian Height (\d+(?:\.\d+)?) and again at (\d+(?:\.\d+)?)$"#)]
fn when_eval_two_pedestrian_heights(world: &mut EvalExt2World, h1: f64, h2: f64) {
    let patch = &world.patches[0];
    world.wad_impact_curves = vec![
        eval_wad_curve(patch, world.ground_z, h1),
        eval_wad_curve(patch, world.ground_z, h2),
    ];
}

#[then("lines marking the wrap-around distances and the head-impact zone are created on the hood")]
fn then_wad_lines_created(world: &mut EvalExt2World) {
    assert_eq!(world.wad_impact_curves.len(), 3);
    assert!(world.wad_impact_curves.iter().all(|c| c.len() >= 5));
    assert!(world.wad_impact_curves[2][0][0] > world.wad_impact_curves[0][0][0]);
}

#[then("two impact curves bound the head-impact zone")]
fn then_two_impact_curves(world: &mut EvalExt2World) {
    assert_eq!(world.wad_impact_curves.len(), 2);
    assert!(world.wad_impact_curves[1][0][0] > world.wad_impact_curves[0][0][0]);
}
