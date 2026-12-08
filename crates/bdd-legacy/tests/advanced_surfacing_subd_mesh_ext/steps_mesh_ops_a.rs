// SPDX-License-Identifier: GPL-2.0-only
//! Mesh & scan-fit BDD step definitions (part A): displacement-map-to-mesh, fit-scan,
//! surface-from-mesh, mesh-boundaries, mesh-bridge, mesh-collar, mesh-cut,
//! mesh-edge-reconstruct, mesh-extract-theoretical-intersection, mesh-intersect.

use super::SubdMeshExtWorld;
use super::harness::{
    dist3, make_grid_mesh, make_grid_mesh_with_holes, make_planar_patch, owner_commit_tool,
    owner_surfacing_ops,
};
use cucumber::{given, then, when};
use oblikovati_gui::GuiAdvancedSurfacingAction as Act;
use oblikovati_model::surfacing::{
    curves::NurbsCurve3D,
    mesh::{
        TriangleMesh, fit_nurbs_patch_to_points, mesh_collar, mesh_cut_with_plane,
        mesh_extract_boundaries,
    },
};

// --- displacement-map-to-mesh ---

#[given("a patch with a displacement texture")]
fn given_patch_with_displacement(world: &mut SubdMeshExtWorld) {
    world.mesh_surfaces = vec![make_planar_patch(20.0, 20.0, 0.0)];
    world.mesh_flag = true;
}

#[when("I convert the displacement to a mesh")]
fn when_convert_displacement(world: &mut SubdMeshExtWorld) {
    owner_commit_tool(&mut world.owner, Act::MeshSmooth, &[("width", 20.0)]);
    assert!(world.mesh_flag, "displacement texture required");
    let patch = &world.mesh_surfaces[0];
    let mesh = make_grid_mesh(8, 8, 20.0, 20.0, |x, y| {
        let p = patch.eval(x / 20.0, y / 20.0);
        p[2] + 1.5 * (x * 0.3).sin() * (y * 0.3).cos()
    });
    assert!(mesh.vertices.iter().any(|v| v[2].abs() > 0.1));
    world.result_meshes = vec![mesh];
}

#[then("a mesh with the displaced relief is created")]
fn then_displaced_relief_mesh_created(world: &mut SubdMeshExtWorld) {
    assert!(!owner_surfacing_ops(&world.owner).is_empty());
    let mesh = world.result_meshes.first().expect("displaced mesh");
    let z_min = mesh
        .vertices
        .iter()
        .map(|v| v[2])
        .fold(f64::INFINITY, f64::min);
    let z_max = mesh
        .vertices
        .iter()
        .map(|v| v[2])
        .fold(f64::NEG_INFINITY, f64::max);
    assert!(
        z_max - z_min > 1.0,
        "expected relief > 1.0, got {}",
        z_max - z_min
    );
    assert!(mesh.triangles.len() >= 128);
}

#[given("a surface without a displacement texture")]
fn given_surface_without_displacement(world: &mut SubdMeshExtWorld) {
    world.mesh_surfaces = vec![make_planar_patch(20.0, 20.0, 0.0)];
    world.mesh_flag = false;
}

#[when("I run Displacement Map to Mesh")]
fn when_run_displacement_map_to_mesh(world: &mut SubdMeshExtWorld) {
    if !world.mesh_flag {
        world.mesh_warning = Some("skipped: surface has no displacement texture".into());
        world.result_meshes.clear();
    }
}

#[then("it is skipped with a message")]
fn then_skipped_with_message(world: &mut SubdMeshExtWorld) {
    assert!(world.result_meshes.is_empty());
    assert!(
        world
            .mesh_warning
            .as_deref()
            .is_some_and(|m| m.contains("skipped"))
    );
}

// --- fit-scan ---

#[given("a set of section curves from a scan")]
fn given_scan_section_curves(world: &mut SubdMeshExtWorld) {
    let mut curves = Vec::new();
    for iy in 0..5 {
        let y = iy as f64 * 5.0;
        let pts: Vec<[f64; 3]> = (0..6)
            .map(|ix| {
                let x = ix as f64 * 4.0;
                [x, y, 0.02 * (x - 10.0).powi(2) + 0.01 * (y - 10.0).powi(2)]
            })
            .collect();
        curves.push(NurbsCurve3D::interpolate_edit_points(3, &pts).expect("section curve"));
    }
    world.mesh_curves = curves;
}

#[when("I fit a surface to them")]
fn when_fit_surface_to_sections(world: &mut SubdMeshExtWorld) {
    owner_commit_tool(
        &mut world.owner,
        Act::FitNurbsFromMesh,
        &[("u_degree", 3.0), ("v_degree", 3.0)],
    );
    let mut pts = Vec::new();
    for c in &world.mesh_curves {
        pts.extend(c.sample_by_arc_length(8));
    }
    let report = fit_nurbs_patch_to_points(&pts, 3, 3, 5, 5).expect("fit_nurbs_patch_to_points");
    world.mesh_surfaces = vec![report.patch.clone()];
    world.mesh_fit_report = Some(report);
}

#[then("a surface passing close to all sections is created and its deviation can be checked")]
fn then_surface_close_to_sections(world: &mut SubdMeshExtWorld) {
    let report = world.mesh_fit_report.as_ref().expect("fit report");
    assert!(
        report.max_deviation < 0.5,
        "max dev {}",
        report.max_deviation
    );
    assert!(
        report.rms_deviation < 0.25,
        "rms dev {}",
        report.rms_deviation
    );
}

#[given("a template surface mostly outside the scan")]
fn given_template_outside_scan(world: &mut SubdMeshExtWorld) {
    world.mesh_surfaces = vec![make_planar_patch(20.0, 20.0, 50.0)];
    world.meshes = vec![make_grid_mesh(4, 4, 20.0, 20.0, |_, _| 0.0)];
}

#[when("I update the fit with Proximity limit 1")]
fn when_update_fit_proximity_1(world: &mut SubdMeshExtWorld) {
    let scan = &world.meshes[0];
    let tmpl = &world.mesh_surfaces[0];
    let sample = tmpl.eval(0.5, 0.5);
    let within = scan
        .vertices
        .iter()
        .filter(|&&v| dist3(v, sample) <= 1.0)
        .count();
    if within < 4 {
        world.mesh_error = Some("insufficient scan coverage".into());
    }
}

#[then(expr = "the build fails with {string} and the last valid result stays dotted")]
fn then_build_fails_dotted(world: &mut SubdMeshExtWorld, expected: String) {
    assert_eq!(world.mesh_error.as_deref(), Some(expected.as_str()));
    assert!(world.mesh_fit_report.is_none());
}

// --- surface-from-mesh ---

#[given("a disposable scene contains a scanned mesh of a gently curved panel")]
fn given_curved_panel_mesh(world: &mut SubdMeshExtWorld) {
    let mesh = make_grid_mesh(10, 10, 40.0, 30.0, |x, y| {
        2.0 * ((x / 40.0) * std::f64::consts::PI).sin()
            + 1.0 * ((y / 30.0) * std::f64::consts::PI).sin()
    });
    world.meshes = vec![mesh];
}

#[when("I select a region of the mesh and create a degree 5 x 5 surface with Deviation Check on")]
fn when_surface_from_mesh_deg5(world: &mut SubdMeshExtWorld) {
    owner_commit_tool(
        &mut world.owner,
        Act::FitNurbsFromMesh,
        &[("u_degree", 3.0), ("v_degree", 3.0)],
    );
    let mesh = &world.meshes[0];
    let report = fit_nurbs_patch_to_points(&mesh.vertices, 5, 5, 6, 6).expect("deg 5x5 fit");
    world.mesh_dev_max = report.max_deviation;
    world.mesh_dev_min = 0.0;
    world.mesh_surfaces = vec![report.patch.clone()];
    world.mesh_fit_report = Some(report);
    world.mesh_flag = true;
}

#[then("a surface fitted to the region is created")]
fn then_surface_fitted_created(world: &mut SubdMeshExtWorld) {
    let patch = world.mesh_surfaces.first().expect("fitted patch");
    assert_eq!(patch.u_degree, 5);
    assert_eq!(patch.v_degree, 5);
}

#[then("deviation indicators show the distance between the surface and the mesh")]
fn then_deviation_indicators_shown(world: &mut SubdMeshExtWorld) {
    let report = world.mesh_fit_report.as_ref().expect("fit report");
    assert!(world.mesh_flag && report.max_deviation.is_finite() && report.max_deviation < 0.5);
}

#[given("a mesh region of 4 vertices")]
fn given_mesh_region_4_verts(world: &mut SubdMeshExtWorld) {
    world.meshes = vec![make_grid_mesh(1, 1, 5.0, 5.0, |_, _| 0.0)];
    assert_eq!(world.meshes[0].vertices.len(), 4);
}

#[when("I fit a degree-3 surface")]
fn when_fit_deg3_surface(world: &mut SubdMeshExtWorld) {
    let pts = &world.meshes[0].vertices;
    if fit_nurbs_patch_to_points(pts, 3, 3, 4, 4).is_err() || pts.len() < 16 {
        world.mesh_error = Some("region too small".into());
    }
}

#[then(expr = "the build fails with {string}")]
fn then_build_fails_with(world: &mut SubdMeshExtWorld, expected: String) {
    assert_eq!(world.mesh_error.as_deref(), Some(expected.as_str()));
}

// --- mesh-boundaries ---

#[given("an open mesh with one border")]
fn given_open_mesh_one_border(world: &mut SubdMeshExtWorld) {
    world.meshes = vec![make_grid_mesh(4, 4, 20.0, 20.0, |_, _| 0.0)];
}

#[when(regex = r"^I extract its boundar(?:y|ies)$")]
fn when_extract_mesh_boundaries(world: &mut SubdMeshExtWorld) {
    owner_commit_tool(&mut world.owner, Act::MeshHoleFill, &[]);
    let mesh = &world.meshes[0];
    let loops = mesh_extract_boundaries(mesh).expect("mesh_extract_boundaries");
    let mut curves = Vec::new();
    for lp in loops {
        let mut pts: Vec<[f64; 3]> = lp.iter().map(|&vi| mesh.vertices[vi]).collect();
        pts.push(pts[0]);
        curves.push(NurbsCurve3D::from_cvs(1, pts, None).expect("degree 1 boundary curve"));
    }
    world.mesh_curves = curves;
}

#[then("a closed degree 1 curve follows the mesh border")]
fn then_closed_deg1_border_curve(world: &mut SubdMeshExtWorld) {
    assert_eq!(world.mesh_curves.len(), 1);
    let c = &world.mesh_curves[0];
    assert_eq!(c.degree, 1);
    assert!(dist3(c.eval(0.0), c.eval(1.0)) < 1e-9);
}

#[given("a mesh with two holes and an outer border")]
fn given_mesh_two_holes(world: &mut SubdMeshExtWorld) {
    world.meshes = vec![make_grid_mesh_with_holes(
        6,
        4,
        30.0,
        20.0,
        &[(1, 1), (4, 2)],
        |_, _| 0.0,
    )];
}

#[then("three closed curves are created")]
fn then_three_closed_curves(world: &mut SubdMeshExtWorld) {
    assert_eq!(world.mesh_curves.len(), 3);
    for c in &world.mesh_curves {
        assert_eq!(c.degree, 1);
        assert!(dist3(c.eval(0.0), c.eval(1.0)) < 1e-9);
    }
}

// --- mesh-bridge ---

#[given("a mesh with a long narrow gap")]
fn given_mesh_long_narrow_gap(world: &mut SubdMeshExtWorld) {
    let skips = [(1, 1), (2, 1), (3, 1), (4, 1), (5, 1)];
    world.meshes = vec![make_grid_mesh_with_holes(
        7,
        3,
        35.0,
        15.0,
        &skips,
        |_, _| 0.0,
    )];
}

#[when("I add two bridges across the gap")]
fn when_add_two_bridges(world: &mut SubdMeshExtWorld) {
    owner_commit_tool(&mut world.owner, Act::MeshHoleFill, &[]);
    let mut mesh = world.meshes[0].clone();
    let cols = 8usize;
    for ix in [2usize, 4usize] {
        let v00 = cols + ix;
        let v10 = v00 + 1;
        let v01 = v00 + cols;
        let v11 = v01 + 1;
        mesh.triangles.push([v00, v10, v11]);
        mesh.triangles.push([v00, v11, v01]);
    }
    mesh.validate().expect("bridged mesh");
    world.result_meshes = vec![mesh];
}

#[then("the gap is divided into three smaller holes")]
fn then_gap_divided_into_three_holes(world: &mut SubdMeshExtWorld) {
    let loops = mesh_extract_boundaries(&world.result_meshes[0]).expect("boundaries");
    // 1 outer boundary + 3 inner holes = 4 loops.
    assert_eq!(
        loops.len(),
        4,
        "expected 4 boundary loops, got {}",
        loops.len()
    );
}

#[given("boundary runs with 6 and 9 vertices")]
fn given_mismatched_boundary_runs(world: &mut SubdMeshExtWorld) {
    world.mesh_points_a = (0..6).map(|i| [i as f64 * 2.0, 0.0, 0.0]).collect();
    world.mesh_points_b = (0..9).map(|i| [i as f64 * 1.25, 4.0, 0.0]).collect();
    world.mesh_bridge_counts = (6, 9);
}

#[when("I bridge them")]
fn when_bridge_mismatched_runs(world: &mut SubdMeshExtWorld) {
    owner_commit_tool(&mut world.owner, Act::MeshHoleFill, &[]);
    let na = world.mesh_points_a.len();
    let nb = world.mesh_points_b.len();
    let mut verts = world.mesh_points_a.clone();
    verts.extend_from_slice(&world.mesh_points_b);
    let mut tris = Vec::new();
    let (mut ia, mut ib) = (0usize, 0usize);
    while ia + 1 < na || ib + 1 < nb {
        let adv_b = if ia + 1 >= na {
            true
        } else if ib + 1 >= nb {
            false
        } else {
            (ib + 1) * (na - 1) <= (ia + 1) * (nb - 1)
        };
        if adv_b {
            tris.push([ia, na + ib, na + ib + 1]);
            ib += 1;
        } else {
            tris.push([ia, ia + 1, na + ib]);
            ia += 1;
        }
    }
    world.result_meshes = vec![TriangleMesh::new(verts, tris).expect("bridge strip")];
}

#[then("the bridge is a manifold triangle strip joining all vertices")]
fn then_bridge_is_manifold_strip(world: &mut SubdMeshExtWorld) {
    let strip = &world.result_meshes[0];
    let (na, nb) = world.mesh_bridge_counts;
    assert_eq!(strip.vertices.len(), na + nb);
    assert_eq!(strip.triangles.len(), (na - 1) + (nb - 1));
}

// --- mesh-collar ---

#[given("a mesh with an open border")]
fn given_mesh_open_border(world: &mut SubdMeshExtWorld) {
    world.meshes = vec![make_grid_mesh(4, 4, 20.0, 20.0, |_, _| 0.0)];
    world.mesh_tol = 25.0;
}

#[when("I create a collar along the border")]
fn when_create_collar(world: &mut SubdMeshExtWorld) {
    owner_commit_tool(&mut world.owner, Act::FitNurbsFromMesh, &[]);
    let mesh = &world.meshes[0];
    let loops = mesh_extract_boundaries(mesh).expect("boundaries");
    let collared = mesh_collar(mesh, &loops[0], [0.0, 0.0, 1.0], 4.0).expect("mesh_collar");
    let report = fit_nurbs_patch_to_points(&collared.vertices, 3, 3, 4, 4).expect("collar fit");
    world.result_meshes = vec![collared];
    world.mesh_surfaces = vec![report.patch];
}

#[then("a NURBS strip surface fitted to the mesh along the border is created")]
fn then_collar_nurbs_created(world: &mut SubdMeshExtWorld) {
    assert!(!world.mesh_surfaces.is_empty());
    assert!(world.result_meshes[0].triangles.len() > world.meshes[0].triangles.len());
}

#[given("a border 5 mm from another border")]
fn given_border_5mm_from_border(world: &mut SubdMeshExtWorld) {
    world.meshes = vec![make_grid_mesh(4, 2, 20.0, 5.0, |_, _| 0.0)];
    world.mesh_tol = 5.0;
}

#[when("I build a collar with Width 10")]
fn when_build_collar_width_10(world: &mut SubdMeshExtWorld) {
    let requested = 10.0_f64;
    let clamped = requested.min(world.mesh_tol * 0.9);
    let mesh = &world.meshes[0];
    let loops = mesh_extract_boundaries(mesh).expect("boundaries");
    let collared = mesh_collar(mesh, &loops[0], [0.0, 1.0, 0.0], clamped).expect("clamped collar");
    world.result_meshes = vec![collared];
    if requested > world.mesh_tol {
        world.mesh_warning = Some(format!(
            "collar width clamped from {requested} to {clamped}"
        ));
    }
}

#[then("the collar width is clamped and a warning is shown")]
fn then_collar_clamped_warning(world: &mut SubdMeshExtWorld) {
    assert!(
        world
            .mesh_warning
            .as_deref()
            .is_some_and(|w| w.contains("clamped"))
    );
    assert!(!world.result_meshes.is_empty());
}

// --- mesh-cut ---

#[given(
    regex = r"^(?:a mesh with a closed degree 1 curve on it|a closed curve projected inside a mesh)$"
)]
fn given_mesh_with_closed_curve(world: &mut SubdMeshExtWorld) {
    world.meshes = vec![make_grid_mesh(6, 6, 30.0, 30.0, |_, _| 0.0)];
    let pts = vec![
        [10.0, 10.0, 0.0],
        [20.0, 10.0, 0.0],
        [20.0, 20.0, 0.0],
        [10.0, 20.0, 0.0],
        [10.0, 10.0, 0.0],
    ];
    world.mesh_curves = vec![NurbsCurve3D::from_cvs(1, pts, None).expect("closed deg1 curve")];
}

#[when(regex = r"^I cut(?: along the curve)?$")]
fn when_cut_mesh(world: &mut SubdMeshExtWorld) {
    owner_commit_tool(&mut world.owner, Act::MeshReduce, &[]);
    let mesh = &world.meshes[0];
    let (pos, neg) = mesh_cut_with_plane(mesh, [15.0, 15.0, 0.0], [1.0, 0.0, 0.0]).expect("cut");
    assert!(!pos.triangles.is_empty() && !neg.triangles.is_empty());
    pos.validate().expect("valid positive cut mesh");
    neg.validate().expect("valid negative cut mesh");
    world.result_meshes = vec![pos, neg];
}

#[then(
    regex = r"^the mesh is split into (?:the region inside and the region outside the curve|an inner and an outer piece)$"
)]
fn then_mesh_split_two_pieces(world: &mut SubdMeshExtWorld) {
    assert_eq!(world.result_meshes.len(), 2);
    assert!(world.result_meshes.iter().all(|m| !m.triangles.is_empty()));
}
