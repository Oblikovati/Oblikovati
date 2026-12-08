// SPDX-License-Identifier: GPL-2.0-only
//! Cucumber step definitions for `dynamic-section/dynamic-section.feature` (#4256, #4261).

use super::SurfacingStudioWorld;
use super::harness::{default_bicubic_patch, patch_bbox_cm, tessellate_patch_to_scene};
use cucumber::{given, then, when};
use oblikovati_model::surfacing::locators::{
    LocatorDefinition, LocatorGeometryContext, SectionSliceConfig, sample_surface_section_curves,
    sample_surface_section_curves_with_samples,
};
use oblikovati_model::surfacing::primary_surfaces::primitive_plane;
use oblikovati_viewport::{SectionClipMode, SectionClipPlane, clip_scene_with_section};

#[given("Dynamic Section is active with 5 planes, step 10 mm and Curvature Samples 50")]
fn given_dynamic_section_5_planes_10_mm_50_samples(world: &mut SurfacingStudioWorld) {
    let patch = world.patches.first().expect("fixture patch must be loaded");
    let (min, max) = patch_bbox_cm(patch, 15);
    let span_x = max[0] - min[0];
    // Step 10 mm = 1.0 cm in database units. Place 5 planes starting comfortably inside X span.
    let step_cm = 1.0;
    let total_span = 4.0 * step_cm;
    assert!(
        span_x > total_span + 0.5,
        "fixture patch X span ({span_x} cm) must accommodate 5 planes at 1.0 cm spacing"
    );
    let start_x = min[0] + 0.5 * (span_x - total_span) - 0.25;
    let mid_y = 0.5 * (min[1] + max[1]);
    let mid_z = 0.5 * (min[2] + max[2]);
    let config = SectionSliceConfig {
        plane_origin: [start_x, mid_y, mid_z],
        plane_normal: [1.0, 0.0, 0.0],
        spacing: step_cm,
        count: 5,
    };
    let id = world.locators.add(
        "Dynamic-Section",
        LocatorDefinition::SectionCurvature {
            surface_id: "noisy-patch".into(),
            config,
        },
    );
    let mut ctx = LocatorGeometryContext::new();
    ctx.insert_surface("noisy-patch", patch);
    assert_eq!(world.locators.reevaluate_all(&ctx), 1);
    assert!(world.locators.get(&id).is_some());
    world.section_config = Some(config);
    world.section_curvature_samples = 50;
}

#[when("I drag the section plane through the surface")]
fn when_drag_section_plane_through_surface(world: &mut SurfacingStudioWorld) {
    let patch = world.patches.first().expect("fixture patch must be loaded");
    let base_cfg = world.section_config.expect("section config");
    let samples = world.section_curvature_samples;
    world.section_drag_history.clear();
    // Simulate continuous drag through 3 positions along +X (+0.0, +0.2, +0.4 cm).
    for step_idx in 0..3 {
        let mut cfg = base_cfg;
        cfg.plane_origin[0] += (step_idx as f64) * 0.2;
        let slices = sample_surface_section_curves_with_samples(patch, &cfg, samples)
            .expect("sample_surface_section_curves_with_samples");
        world.section_drag_history.push(slices);
    }
}

#[then("five section curves update continuously, each with a 50-quill curvature comb")]
fn then_five_section_curves_update_with_50_quills(world: &mut SurfacingStudioWorld) {
    assert_eq!(
        world.section_drag_history.len(),
        3,
        "expected 3 drag positions"
    );
    for (pos_idx, slices) in world.section_drag_history.iter().enumerate() {
        assert_eq!(
            slices.len(),
            5,
            "drag position {pos_idx} must produce 5 section curves"
        );
        for slice in slices {
            assert_eq!(
                slice.samples.len(),
                50,
                "each section curve must carry a 50-quill curvature comb"
            );
            for sample in &slice.samples {
                assert!(sample.point.iter().all(|c| c.is_finite()));
                assert!(sample.curvature.is_finite() && sample.curvature >= 0.0);
            }
        }
    }
    // Confirm the section curves actually moved between drag positions 0, 1, and 2.
    let x0 = world.section_drag_history[0][0].samples[0].point[0];
    let x1 = world.section_drag_history[1][0].samples[0].point[0];
    let x2 = world.section_drag_history[2][0].samples[0].point[0];
    assert!(
        (x1 - x0 - 0.2).abs() < 1e-4 && (x2 - x1 - 0.2).abs() < 1e-4,
        "section curves must track plane drag continuously: x0={x0}, x1={x1}, x2={x2}"
    );
}

#[given("dynamic sections are displayed")]
fn given_dynamic_sections_displayed(world: &mut SurfacingStudioWorld) {
    let patch = default_bicubic_patch();
    let cfg = SectionSliceConfig {
        plane_origin: [3.0, 5.0, 0.0],
        plane_normal: [1.0, 0.0, 0.0],
        spacing: 1.0,
        count: 5,
    };
    let slices = sample_surface_section_curves(&patch, &cfg).expect("dynamic sections");
    assert_eq!(slices.len(), 5);
    let scene = tessellate_patch_to_scene(&patch, 12);
    assert!(!scene.triangles.is_empty());
    world.section_scene = Some(scene);
    world.section_clip_plane = Some(SectionClipPlane {
        origin: [5.0, 5.0, 0.0],
        normal: [1.0, 0.0, 0.0],
        u_axis: [0.0, 1.0, 0.0],
    });
    world.patches = vec![patch];
}

#[when("I enable Visual Clip")]
fn when_enable_visual_clip(world: &mut SurfacingStudioWorld) {
    let scene = world.section_scene.as_ref().expect("section scene");
    let plane = world.section_clip_plane.expect("section clip plane");
    let clipped = clip_scene_with_section(scene, SectionClipMode::Half, &[plane]);
    world.section_clipped_scene = Some(clipped);
}

#[then("only the part of the model on one side of the section plane is displayed")]
fn then_only_one_side_of_section_plane_displayed(world: &mut SurfacingStudioWorld) {
    let original = world.section_scene.as_ref().expect("original scene");
    let clipped = world.section_clipped_scene.as_ref().expect("clipped scene");
    let plane = world.section_clip_plane.expect("clip plane");
    assert!(
        !clipped.triangles.is_empty(),
        "clipped scene must retain geometry on the kept side"
    );
    // Original scene had vertices on both sides of x = 5.0; clipped scene must only have x <= 5.0.
    let had_removed_side = original
        .triangles
        .iter()
        .flat_map(|t| t.positions.iter())
        .any(|p| f64::from(p[0]) > plane.origin[0] + 0.5);
    assert!(
        had_removed_side,
        "original scene must span both sides of clip plane"
    );
    for tri in &clipped.triangles {
        for v in &tri.positions {
            let signed = (f64::from(v[0]) - plane.origin[0]) * plane.normal[0]
                + (f64::from(v[1]) - plane.origin[1]) * plane.normal[1]
                + (f64::from(v[2]) - plane.origin[2]) * plane.normal[2];
            assert!(
                signed <= 1e-4,
                "clipped vertex {v:?} leaked to removed side (signed_dist={signed})"
            );
        }
    }
}

#[given("Number of Planes 5 and Step Size 10")]
fn given_5_planes_step_size_10(world: &mut SurfacingStudioWorld) {
    let patch = primitive_plane([0.0; 3], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0], 10.0, 10.0)
        .expect("100 mm x 100 mm plane");
    let cfg = SectionSliceConfig {
        plane_origin: [2.0, 5.0, 0.0],
        plane_normal: [1.0, 0.0, 0.0],
        spacing: 1.0, // 10 mm = 1.0 cm
        count: 5,
    };
    let slices = sample_surface_section_curves(&patch, &cfg).expect("5 section slices");
    world.section_config = Some(cfg);
    world.section_drag_history = vec![slices];
}

#[then("the planes are 10 mm apart")]
fn then_planes_are_10_mm_apart(world: &mut SurfacingStudioWorld) {
    let slices = world.section_drag_history.first().expect("section slices");
    assert_eq!(slices.len(), 5, "expected 5 section planes");
    for pair in slices.windows(2) {
        let offset_delta_mm = (pair[1].plane_offset - pair[0].plane_offset) * 10.0;
        assert!(
            (offset_delta_mm - 10.0).abs() < 1e-9,
            "expected 10.0 mm plane offset spacing, got {offset_delta_mm} mm"
        );
        let dx = pair[1].plane_origin[0] - pair[0].plane_origin[0];
        let dy = pair[1].plane_origin[1] - pair[0].plane_origin[1];
        let dz = pair[1].plane_origin[2] - pair[0].plane_origin[2];
        let origin_dist_mm = (dx * dx + dy * dy + dz * dz).sqrt() * 10.0;
        assert!(
            (origin_dist_mm - 10.0).abs() < 1e-9,
            "expected 10.0 mm physical plane spacing, got {origin_dist_mm} mm"
        );
    }
}
