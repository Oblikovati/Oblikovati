// SPDX-License-Identifier: GPL-2.0-only
//! Cucumber step bindings for `features/advanced-surfacing/mesh-smooth/mesh-smooth.feature`.

use super::harness::{
    dist3, make_grid_mesh, owner_commit_tool, owner_start_tool, owner_surfacing_ops,
};
use super::{LocatedMeshTool, SubdMeshWorld};
use cucumber::{given, then, when};
use oblikovati_gui::{GuiAdvancedSurfacingAction as Act, GuiSurfacingToolKind};
use oblikovati_model::feature::surfacing_feature::SurfacingOperation;
use oblikovati_model::surfacing::mesh::{
    MeshSmoothOptionWindowState, TriangleMesh, taubin_smooth_mesh,
};

fn build_noisy_scan_patch() -> TriangleMesh {
    let mut mesh = make_grid_mesh(8, 8, 16.0, 16.0, |x, y| {
        0.5 * (x * std::f64::consts::PI / 16.0).sin() * (y * std::f64::consts::PI / 16.0).sin()
    });
    // Add deterministic high-frequency scan noise to interior vertices only.
    for iy in 1..8 {
        for ix in 1..8 {
            let idx = iy * 9 + ix;
            let sign = if (ix + iy) % 2 == 0 { 1.0 } else { -1.0 };
            mesh.vertices[idx][2] += 0.20 * sign;
        }
    }
    mesh
}

fn interior_rms_noise(mesh: &TriangleMesh) -> f64 {
    let mut sum = 0.0;
    let mut count = 0usize;
    for iy in 1..8 {
        for ix in 1..8 {
            let p = mesh.vertices[iy * 9 + ix];
            let exact = 0.5
                * (p[0] * std::f64::consts::PI / 16.0).sin()
                * (p[1] * std::f64::consts::PI / 16.0).sin();
            sum += (p[2] - exact).powi(2);
            count += 1;
        }
    }
    (sum / (count as f64)).sqrt()
}

#[given("a noisy scanned mesh region")]
fn given_noisy_scanned_mesh_region(world: &mut SubdMeshWorld) {
    let mesh = build_noisy_scan_patch();
    assert!(interior_rms_noise(&mesh) > 0.15);
    world.smooth_initial_mesh = Some(mesh.clone());
    world.smooth_current_mesh = Some(mesh);
    world.smooth_applied_iterations = 0;
}

#[when("I smooth it with two iterations")]
fn when_smooth_two_iterations(world: &mut SubdMeshWorld) {
    owner_commit_tool(
        &mut world.owner,
        Some(Act::MeshSmooth),
        &[("width", 16.0), ("iterations", 2.0)],
    )
    .expect("commit MeshSmooth 2 iterations via DesktopOwner");
    let current = world.smooth_current_mesh.as_ref().expect("noisy mesh");
    let smoothed = taubin_smooth_mesh(current, 0.5, -0.53, 2, true).expect("taubin smooth 2");
    world.smooth_current_mesh = Some(smoothed);
    world.smooth_applied_iterations += 2;
}

#[then("the region's noise is visibly reduced")]
fn then_noise_visibly_reduced(world: &mut SubdMeshWorld) {
    assert!(
        owner_surfacing_ops(&world.owner)
            .iter()
            .any(|(_, op)| matches!(op, SurfacingOperation::MeshSurface { .. })),
        "DesktopOwner must contain committed MeshSmooth feature"
    );
    let initial = world.smooth_initial_mesh.as_ref().expect("initial mesh");
    let smoothed = world.smooth_current_mesh.as_ref().expect("smoothed mesh");
    let rms_before = interior_rms_noise(initial);
    let rms_after = interior_rms_noise(smoothed);
    assert!(
        rms_after < rms_before * 0.70,
        "expected RMS noise reduction (< 70%), before={rms_before:.4}, after={rms_after:.4}"
    );
    // Boundary vertices remain fixed when Fix Boundaries is on.
    assert_eq!(smoothed.vertices[0], initial.vertices[0]);
    assert_eq!(smoothed.vertices[8], initial.vertices[8]);
}

#[when("I locate Mesh Smooth in the tool palette")]
fn when_locate_mesh_smooth(world: &mut SubdMeshWorld) {
    owner_start_tool(
        &mut world.owner,
        Act::MeshSmooth,
        GuiSurfacingToolKind::MeshSmooth,
    );
    world.smooth_options = Some(MeshSmoothOptionWindowState::default());
    world.located_mesh_tool = Some(LocatedMeshTool::Smooth);
}

#[given("Iterations 5")]
fn given_iterations_5(world: &mut SubdMeshWorld) {
    let mesh = build_noisy_scan_patch();
    world.smooth_initial_mesh = Some(mesh.clone());
    world.smooth_current_mesh = Some(mesh);
    world.smooth_applied_iterations = 0;
    world.smooth_options = Some(MeshSmoothOptionWindowState {
        number_of_iterations: 5,
        ..Default::default()
    });
}

#[when("I click Smooth twice")]
fn when_click_smooth_twice(world: &mut SubdMeshWorld) {
    let opts = world.smooth_options.as_ref().expect("smooth options");
    let iters = opts.number_of_iterations;
    let lock = opts.fix_boundaries;
    for _ in 0..2 {
        owner_commit_tool(
            &mut world.owner,
            Some(Act::MeshSmooth),
            &[("width", 16.0), ("iterations", iters as f64)],
        )
        .expect("commit MeshSmooth iteration pass via DesktopOwner");
        let cur = world.smooth_current_mesh.as_ref().expect("current mesh");
        let next = taubin_smooth_mesh(cur, 0.5, -0.53, iters, lock).expect("taubin smooth");
        world.smooth_current_mesh = Some(next);
        world.smooth_applied_iterations += iters;
    }
}

#[then("10 iterations have been applied")]
fn then_10_iterations_applied(world: &mut SubdMeshWorld) {
    let mesh_ops = owner_surfacing_ops(&world.owner)
        .into_iter()
        .filter(|(_, op)| matches!(op, SurfacingOperation::MeshSurface { .. }))
        .count();
    assert_eq!(
        mesh_ops, 2,
        "DesktopOwner must record two MeshSmooth passes"
    );
    assert_eq!(world.smooth_applied_iterations, 10);
    let initial = world.smooth_initial_mesh.as_ref().expect("initial mesh");
    let accumulated = world.smooth_current_mesh.as_ref().expect("smoothed mesh");
    let direct_10 =
        taubin_smooth_mesh(initial, 0.5, -0.53, 10, true).expect("direct 10-iteration smooth");

    assert_eq!(accumulated.vertices.len(), direct_10.vertices.len());
    for (a, b) in accumulated.vertices.iter().zip(direct_10.vertices.iter()) {
        assert!(
            dist3(*a, *b) < 1e-12,
            "two 5-iteration smooths must equal one 10-iteration smooth: {a:?} vs {b:?}"
        );
    }
}
