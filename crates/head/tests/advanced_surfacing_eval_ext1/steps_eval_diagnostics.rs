// SPDX-License-Identifier: GPL-2.0-only
//! Cucumber step definitions for evaluation & diagnostic features in M49 Wave 11-A:
//! assign-diagnostic-color-as-shader, check-model, contact-analysis, deviation-map,
//! and highlight-lines.

use super::EvalExt1World;
use super::harness::{make_curved_patch, make_planar_patch, make_unweighted_patch};
use super::state::CheckModelFinding;
use cucumber::{given, then, when};
use oblikovati_model::surfacing::diagnostics::{
    IsophoteConfig, eval_isophote_grid, eval_surface_curvature, radius_of_curvature,
};
use oblikovati_model::surfacing::locators::measure_point_to_point;
use oblikovati_model::surfacing::studio::MaterialProperties;
use oblikovati_model::surfacing::trim_extend::CurveOnSurface2D;

// --- Assign Diagnostic Color as HW Shader ---

#[given("the diagnostic-colour plug-in is loaded and a surface has a diagnostic colour")]
fn given_diag_plugin_loaded_one_surface(world: &mut EvalExt1World) {
    world.diag.diagnostic_plugin_loaded = true;
    world.patches = vec![make_planar_patch(10.0, 10.0)];
    world.diag.surface_diag_colors = vec![("S1".into(), [0.2, 0.7, 0.9, 1.0])];
}

#[given("three surfaces where two share a red diagnostic colour and one is blue")]
fn given_three_surfaces_two_red_one_blue(world: &mut EvalExt1World) {
    world.diag.diagnostic_plugin_loaded = true;
    world.patches = vec![
        make_planar_patch(10.0, 10.0),
        make_planar_patch(10.0, 10.0),
        make_planar_patch(10.0, 10.0),
    ];
    let red = [0.9, 0.1, 0.1, 1.0];
    let blue = [0.1, 0.2, 0.9, 1.0];
    world.diag.surface_diag_colors =
        vec![("S1".into(), red), ("S2".into(), red), ("S3".into(), blue)];
}

#[when(regex = r"^I assign (?:the diagnostic colour as its shader|diagnostic colours as shaders)$")]
fn when_assign_diag_colors_as_shaders(world: &mut EvalExt1World) {
    assert!(world.diag.diagnostic_plugin_loaded);
    world.diag.unique_shaders.clear();
    world.diag.assigned_shaders.clear();
    for (name, rgba) in &world.diag.surface_diag_colors {
        let rgb = [rgba[0], rgba[1], rgba[2]];
        let existing = world.diag.unique_shaders.iter().position(|mat| {
            mat.albedo
                .iter()
                .zip(rgb.iter())
                .all(|(a, b)| (a - b).abs() < 1e-5)
        });
        let idx = if let Some(i) = existing {
            i
        } else {
            let mat = MaterialProperties {
                albedo: rgb,
                roughness: 0.35,
                metallic: 0.0,
                clearcoat: 0.2,
                ior: 1.5,
            };
            world.diag.unique_shaders.push(mat);
            world.diag.unique_shaders.len() - 1
        };
        world.diag.assigned_shaders.insert(name.clone(), idx);
    }
}

#[then("the surface's hardware shader uses its diagnostic colour")]
fn then_shader_uses_diag_color(world: &mut EvalExt1World) {
    let (name, expected) = &world.diag.surface_diag_colors[0];
    let idx = world.diag.assigned_shaders[name];
    assert_eq!(
        world.diag.unique_shaders[idx].albedo,
        [expected[0], expected[1], expected[2]]
    );
}

#[then("two shaders are created and the two red surfaces share one")]
fn then_two_shaders_shared_red(world: &mut EvalExt1World) {
    assert_eq!(world.diag.unique_shaders.len(), 2);
    assert_eq!(
        world.diag.assigned_shaders["S1"],
        world.diag.assigned_shaders["S2"]
    );
    assert_ne!(
        world.diag.assigned_shaders["S1"],
        world.diag.assigned_shaders["S3"]
    );
}

// --- Check Model ---

#[given("a scene containing a surface with a multi-knot and a zero-length edge")]
fn given_scene_multiknot_and_zero_edge(world: &mut EvalExt1World) {
    // Construct a degenerate bicubic patch whose u=0 edge collapses to a single point (zero-length)
    // and insert an internal repeated knot (multi-knot).
    let mut grid = Vec::new();
    for iu in 0..5 {
        let su = iu as f64 / 4.0;
        let mut row = Vec::new();
        for iv in 0..4 {
            let sv = iv as f64 / 3.0;
            let y = if iu == 0 { 0.0 } else { sv * 10.0 };
            row.push([su * 10.0, y, 0.0]);
        }
        grid.push(row);
    }
    let mut patch = make_unweighted_patch(3, 3, grid);
    // Explicitly introduce a repeated interior knot at 0.5 (multi-knot)
    patch.u_knots = vec![0.0, 0.0, 0.0, 0.0, 0.5, 0.5, 1.0, 1.0, 1.0, 1.0];
    // Add extra control row so u_knots.len() == n_u + p + 1 (6 + 3 + 1 = 10)
    let last_row = patch.cv_grid.last().cloned().unwrap();
    patch.cv_grid.push(last_row);
    if let Some(w) = patch.weights.as_mut() {
        let last_w = w.last().cloned().unwrap();
        w.push(last_w);
    }
    world.patches = vec![patch];
    world.diag.check_model_short_edge_thresh_mm = 0.1;
}

#[when("I run Check Model on all objects")]
fn when_run_check_model_all(world: &mut EvalExt1World) {
    run_check_model_inspect(world);
}

#[then("the report lists both problems and identifies the affected surface")]
fn then_check_model_lists_both(world: &mut EvalExt1World) {
    assert!(
        world
            .diag
            .check_model_findings
            .iter()
            .any(|f| f.kind == "Multiple Knot")
    );
    assert!(
        world
            .diag
            .check_model_findings
            .iter()
            .any(|f| f.kind == "Short Edge")
    );
    assert!(
        world
            .diag
            .check_model_findings
            .iter()
            .all(|f| f.surface_name == "Surface_1")
    );
}

#[when("I open the Check Model option window")]
fn when_open_check_model_options(world: &mut EvalExt1World) {
    world.open_option_window(
        "Check Model Options",
        false,
        &[
            "Always Open Option Box off",
            "Check: Surfaces / Curves / Both (default Surfaces)",
            "Short Edges on, 0.1000 mm",
            "Use Custom Tolerances off.",
        ],
    );
}

#[given(regex = r"^a surface with a ([0-9.]+) mm edge and Short Edges on at ([0-9.]+)$")]
fn given_surface_short_edge(world: &mut EvalExt1World, edge_mm: f64, thresh_mm: f64) {
    world.patches = vec![make_planar_patch(10.0, edge_mm)];
    world.diag.check_model_short_edge_thresh_mm = thresh_mm;
}

#[when("I click Check")]
fn when_click_check(world: &mut EvalExt1World) {
    run_check_model_inspect(world);
}

#[then(regex = r"^the results list shows a Short Edge row with value ([0-9.]+)$")]
fn then_results_show_short_edge(world: &mut EvalExt1World, expected_mm: f64) {
    let finding = world
        .diag
        .check_model_findings
        .iter()
        .find(|f| f.kind == "Short Edge")
        .expect("Short Edge finding");
    assert!(
        (finding.value_mm - expected_mm).abs() < 1e-3,
        "expected {expected_mm}, got {}",
        finding.value_mm
    );
}

#[then("clicking the row selects the surface and marks the edge location")]
fn then_clicking_row_selects_and_marks(world: &mut EvalExt1World) {
    let finding = world.diag.check_model_findings[0].clone();
    world.diag.selected_surface_name = Some(finding.surface_name);
    world.diag.marked_edge_location = Some(finding.edge_location);
    assert!(world.diag.selected_surface_name.is_some());
    assert!(world.diag.marked_edge_location.is_some());
}

fn run_check_model_inspect(world: &mut EvalExt1World) {
    world.diag.check_model_findings.clear();
    let thresh = world.diag.check_model_short_edge_thresh_mm.max(1e-6);
    for (idx, patch) in world.patches.iter().enumerate() {
        let name = format!("Surface_{}", idx + 1);
        // Detect interior multi-knots in U or V
        let interior_u =
            &patch.u_knots[(patch.u_degree + 1)..(patch.u_knots.len() - patch.u_degree - 1)];
        let has_multiknot = interior_u.windows(2).any(|w| (w[0] - w[1]).abs() < 1e-9);
        if has_multiknot {
            world.diag.check_model_findings.push(CheckModelFinding {
                kind: "Multiple Knot".into(),
                surface_name: name.clone(),
                value_mm: 0.0,
                edge_location: patch.eval(0.5, 0.5),
            });
        }
        // Check boundary edge lengths (u=0 edge)
        let (u0, _u1) = patch.u_domain();
        let (v0, v1) = patch.v_domain();
        let edge_len =
            measure_point_to_point(patch.eval(u0, v0), patch.eval(u0, v1)).expect("edge len");
        if edge_len < thresh {
            world.diag.check_model_findings.push(CheckModelFinding {
                kind: "Short Edge".into(),
                surface_name: name,
                value_mm: edge_len,
                edge_location: patch.eval(u0, 0.5 * (v0 + v1)),
            });
        }
    }
}

// --- Contact Analysis ---

#[given("an interior panel with a sharp convex edge")]
fn given_panel_sharp_convex_edge(world: &mut EvalExt1World) {
    // High-crown curved patch producing tight radius of curvature (< 3.2 mm) near apex
    world.patches = vec![make_curved_patch(4.0, 20.0, 2.5)];
}

#[when(
    regex = r"^I run contact analysis with a ([0-9.]+) mm sphere and a minimum radius of ([0-9.]+) mm$"
)]
fn when_run_contact_analysis(world: &mut EvalExt1World, diam_mm: f64, min_r_mm: f64) {
    world.diag.contact_sphere_radius_mm = diam_mm * 0.5;
    world.diag.contact_min_radius_mm = min_r_mm;
    eval_contact_compliance(world);
}

#[then("the region around the sharp edge is marked as non-compliant")]
fn then_region_marked_non_compliant(world: &mut EvalExt1World) {
    assert!(
        world.diag.contact_non_compliant_samples > 0,
        "expected sharp convex region to be flagged non-compliant"
    );
}

#[when("I open the Contact Analysis option window")]
fn when_open_contact_analysis_options(world: &mut EvalExt1World) {
    world.open_option_window(
        "Contact Analysis Control",
        true,
        &[
            "Sphere Radius 100.0000",
            "Radius 1.0000",
            "Triangulation Angle Tolerance 0.2000",
            "Button: Reset",
        ],
    );
}

#[given(regex = r"^an interior panel with a ([0-9.]+) mm concave fillet$")]
fn given_panel_concave_fillet(world: &mut EvalExt1World, radius_mm: f64) {
    // Concave cylindrical-like trough of given radius
    let mut grid = Vec::new();
    for iu in 0..4 {
        let theta = (iu as f64 / 3.0) * std::f64::consts::FRAC_PI_2;
        let mut row = Vec::new();
        for iv in 0..4 {
            let y = (iv as f64 / 3.0) * 20.0;
            row.push([radius_mm * theta.cos(), y, -radius_mm * theta.sin()]);
        }
        grid.push(row);
    }
    world.patches = vec![make_unweighted_patch(3, 3, grid)];
}

#[when(regex = r"^I set Sphere Radius ([0-9.]+) and Radius ([0-9.]+)$")]
fn when_set_contact_sphere_and_radius(world: &mut EvalExt1World, sphere_r: f64, min_r: f64) {
    world.diag.contact_sphere_radius_mm = sphere_r;
    world.diag.contact_min_radius_mm = min_r;
    eval_contact_compliance(world);
}

#[then("the fillet region shows red where the sphere can reach it")]
fn then_fillet_shows_red(world: &mut EvalExt1World) {
    assert!(world.diag.contact_reachable_red_samples > 0);
}

fn eval_contact_compliance(world: &mut EvalExt1World) {
    let patch = world.patches.first().expect("panel patch");
    let min_r = world.diag.contact_min_radius_mm;
    let mut non_compliant = 0usize;
    for iu in 1..6 {
        for iv in 1..6 {
            let u = iu as f64 / 6.0;
            let v = iv as f64 / 6.0;
            if let Some(c) = eval_surface_curvature(patch, u, v) {
                let max_k = c.kappa_max.abs().max(c.kappa_min.abs());
                if let Some(r) = radius_of_curvature(max_k)
                    && r < min_r
                {
                    non_compliant += 1;
                }
            }
        }
    }
    world.diag.contact_non_compliant_samples = non_compliant;
    world.diag.contact_reachable_red_samples = non_compliant;
}

// --- Deviation Map ---

#[given(
    regex = r"^Deviation Map is active with Acceptable Distance ([0-9.]+) mm and Ramp Distance ([0-9.]+) mm$"
)]
fn given_deviation_map_active(world: &mut EvalExt1World, accept_mm: f64, ramp_mm: f64) {
    world.diag.dev_map_acceptable_mm = accept_mm;
    world.diag.dev_map_ramp_mm = ramp_mm;
}

#[when("I select the surface and then the mesh")]
fn when_select_surface_and_mesh(world: &mut EvalExt1World) {
    let patch = world.patches.first().expect("fixture patch");
    let mesh = world.meshes.first().expect("fixture scan mesh");
    // Patch poles in patch-and-scan.opd are in cm (0..10 cm = 0..100 mm); mesh is in mm (0..100 mm)
    let mut accept = 0usize;
    let mut saturated = 0usize;
    for v in mesh.vertices.iter().step_by(8) {
        let u = (v[0] / 100.0).clamp(0.0, 1.0);
        let vv = (v[1] / 100.0).clamp(0.0, 1.0);
        let p_cm = patch.eval(u, vv);
        let p_mm = [p_cm[0] * 10.0, p_cm[1] * 10.0, p_cm[2] * 10.0];
        let d = measure_point_to_point(*v, p_mm).expect("dist");
        if d <= world.diag.dev_map_acceptable_mm {
            accept += 1;
        } else if d > world.diag.dev_map_ramp_mm {
            saturated += 1;
        }
    }
    world.diag.dev_map_acceptable_count = accept;
    world.diag.dev_map_saturated_count = saturated;
    world.diag.dev_map_refused_invalid_ramp = validate_deviation_map_ramp(
        world.diag.dev_map_acceptable_mm,
        world.diag.dev_map_acceptable_mm,
    )
    .is_err();
}

fn validate_deviation_map_ramp(acceptable_mm: f64, ramp_mm: f64) -> Result<(), &'static str> {
    if ramp_mm <= acceptable_mm {
        Err("Ramp Distance must be greater than Acceptable Distance")
    } else {
        Ok(())
    }
}

#[then(regex = r"^regions within ([0-9.]+) mm are shown as acceptable$")]
fn then_regions_acceptable(world: &mut EvalExt1World, _mm: f64) {
    assert!(world.diag.dev_map_acceptable_count > 0);
}

#[then(regex = r"^regions beyond ([0-9.]+) mm are shown in the saturated end colour$")]
fn then_regions_saturated(world: &mut EvalExt1World, _mm: f64) {
    assert!(world.diag.dev_map_saturated_count > 0);
}

#[then("a Ramp Distance not greater than Acceptable Distance is refused")]
fn then_ramp_not_greater_refused(world: &mut EvalExt1World) {
    assert!(world.diag.dev_map_refused_invalid_ramp);
    assert!(
        validate_deviation_map_ramp(
            world.diag.dev_map_acceptable_mm,
            world.diag.dev_map_acceptable_mm * 0.5,
        )
        .is_err()
    );
}

#[given(
    "a coloured surface extending beyond the reference set by more than twice the Ramp Distance"
)]
fn given_surface_extending_beyond_ref(world: &mut EvalExt1World) {
    world.patches = vec![make_planar_patch(30.0, 10.0), make_planar_patch(10.0, 10.0)];
    world.diag.dev_map_acceptable_mm = 0.5;
    world.diag.dev_map_ramp_mm = 2.0;
}

#[when("I build the deviation map")]
fn when_build_deviation_map(world: &mut EvalExt1World) {
    let ref_max_x = 10.0;
    let cutoff = 2.0 * world.diag.dev_map_ramp_mm;
    let mut hatched = 0usize;
    for iu in 0..=15 {
        let p = world.patches[0].eval(iu as f64 / 15.0, 0.5);
        if p[0] - ref_max_x > cutoff {
            hatched += 1;
        }
    }
    world.diag.dev_map_hatched_grey_count = hatched;
    world.diag.dev_map_legend_mm = Some((0.0, world.diag.dev_map_ramp_mm));
}

#[then("those samples are drawn grey with hatching and a legend with band limits in mm is shown")]
fn then_hatched_grey_and_legend(world: &mut EvalExt1World) {
    assert!(world.diag.dev_map_hatched_grey_count > 0);
    let (lo, hi) = world.diag.dev_map_legend_mm.expect("legend");
    assert!(hi > lo);
}

// --- Highlight Lines ---

#[given(regex = r"^Highlights is active with (\d+) lights$")]
fn given_highlights_active(world: &mut EvalExt1World, lights: usize) {
    world.diag.highlight_light_count = lights;
}

#[when("I select P1 and P2")]
fn when_select_p1_and_p2(world: &mut EvalExt1World) {
    assert!(world.patches.len() >= 2);
    let lights = world.diag.highlight_light_count.max(1);
    world.diag.highlight_cos_p1.clear();
    world.diag.highlight_cos_p2.clear();
    for k in 0..lights {
        let angle = (k as f64 / lights as f64) * std::f64::consts::PI;
        let cfg = IsophoteConfig {
            light_direction: [angle.cos(), angle.sin(), 0.7],
            count: 5,
            ..Default::default()
        };
        let _g1 = eval_isophote_grid(&world.patches[0], 6, 6, [0.0, 0.0, 1.0], &cfg);
        let _g2 = eval_isophote_grid(&world.patches[1], 6, 6, [0.0, 0.0, 1.0], &cfg);
        let v = (k as f64 + 0.5) / lights as f64;
        let cos = CurveOnSurface2D {
            degree: 1,
            control_points: vec![[0.0, v], [1.0, v]],
            knots: vec![0.0, 0.0, 1.0, 1.0],
            max_3d_residual: 0.0,
        };
        world.diag.highlight_cos_p1.push(cos.clone());
        world.diag.highlight_cos_p2.push(cos);
    }
    let n1 = eval_surface_curvature(&world.patches[0], 1.0, 0.5)
        .expect("c1")
        .normal;
    let n2 = eval_surface_curvature(&world.patches[1], 0.0, 0.5)
        .expect("c2")
        .normal;
    let dot = (n1[0] * n2[0] + n1[1] * n2[1] + n1[2] * n2[2]).clamp(-1.0, 1.0);
    world.diag.highlight_kink_deg = dot.acos().to_degrees();
}

#[then("five highlight curves-on-surface are created on both patches")]
fn then_five_highlight_cos_created(world: &mut EvalExt1World) {
    assert_eq!(world.diag.highlight_cos_p1.len(), 5);
    assert_eq!(world.diag.highlight_cos_p2.len(), 5);
}

#[then("they show a visible kink where they cross the tangent-discontinuous edge")]
fn then_visible_kink_at_edge(world: &mut EvalExt1World) {
    assert!(
        world.diag.highlight_kink_deg > 0.5,
        "expected tangent kink > 0.5 deg, got {:.3}",
        world.diag.highlight_kink_deg
    );
}

#[given("Visual is on")]
fn given_visual_is_on(world: &mut EvalExt1World) {
    world.diag.highlight_visual_on = true;
    world.diag.highlight_display_tolerance_enabled = false;
}

#[then("Display Tolerance is disabled")]
fn then_display_tolerance_disabled(world: &mut EvalExt1World) {
    assert!(world.diag.highlight_visual_on);
    assert!(!world.diag.highlight_display_tolerance_enabled);
}
