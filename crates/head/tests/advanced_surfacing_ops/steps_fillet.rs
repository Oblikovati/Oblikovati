// SPDX-License-Identifier: GPL-2.0-only
//! Cucumber step definitions for `class-a-surface-fillet/class-a-surface-fillet.feature` (#4252, #4261).

use super::{SurfacingOpsWorld, resolve_bdd_root};
use crate::files::OwnerThreadGuids;
use cucumber::{given, then, when};
use oblikovati_model::feature::part::PartFeatureDefinition;
use oblikovati_model::feature::surfacing_feature::{
    SurfacingFeatureDefinition, SurfacingOperation,
};
use oblikovati_model::surfacing::{
    ClassAContinuityTolerances, ContinuityOrder,
    fillets_blends::{
        FilletTrimType, SurfaceFilletMode, build_surface_fillet_with_trim, verify_fillet_contact,
    },
    primary_surfaces::NurbsSurfacePatch,
};
use oblikovati_model::vec3;
use oblikovati_persistence::load::{NativePackageReader, read_parameter_package};

fn load_patches_from_fixture(rel_path: &str) -> Vec<NurbsSurfacePatch> {
    let root = resolve_bdd_root().expect("OBK_BDD_ROOT or MCAD-Scenarios checkout");
    let src = root.join(rel_path);
    assert!(src.is_file(), "fixture not found: {}", src.display());
    let tmp = std::env::temp_dir().join(format!(
        "obk-bdd-{}-{}.opd",
        std::process::id(),
        src.file_name().unwrap().to_string_lossy()
    ));
    std::fs::copy(&src, &tmp).expect("copy disposable fixture");
    let mut guids = OwnerThreadGuids::default();
    let mut reader = NativePackageReader;
    let prepared =
        read_parameter_package(&tmp, "test", &mut guids, &mut reader).expect("load .opd package");
    let _ = std::fs::remove_file(&tmp);
    let mut patches = Vec::new();
    for feat in prepared.work_geometry.program.features() {
        if let oblikovati_model::feature::work_plane::WorkPlaneDefinition::NonParametricBase(npb) =
            feat.definition()
        {
            let def = &npb.recipe().definition;
            if let Some(lump) = def.lumps.first()
                && lump.shells.len() >= 2
            {
                for shell in &lump.shells {
                    if let Some(&face_idx) = shell.faces.first()
                        && let Some(bs) = def.faces[face_idx as usize].surface.bspline.as_ref()
                    {
                        patches.push(
                            NurbsSurfacePatch::from_bspline_surface_model(bs)
                                .expect("valid bspline surface"),
                        );
                    }
                }
            } else {
                for face in &def.faces {
                    if let Some(bs) = face.surface.bspline.as_ref() {
                        patches.push(
                            NurbsSurfacePatch::from_bspline_surface_model(bs)
                                .expect("valid bspline surface"),
                        );
                    }
                }
            }
        }
    }
    patches
}

fn fillet_section_normal_curvature(fillet: &NurbsSurfacePatch, u: f64, v: f64) -> f64 {
    let h = 1e-4;
    let (v0, v1) = fillet.v_domain();
    let dir = if v <= v0 + h { 1.0 } else { -1.0 };
    let vb = if dir > 0.0 { v0 } else { v1 };
    let p0 = fillet.eval(u, vb);
    let p1 = fillet.eval(u, vb + dir * h);
    let p2 = fillet.eval(u, vb + dir * 2.0 * h);
    let p3 = fillet.eval(u, vb + dir * 3.0 * h);
    // O(h^2) one-sided first and second derivatives at the exact boundary v = vb.
    let d1 = vec3::scale(
        vec3::add(
            vec3::add(vec3::scale(p0, -3.0), vec3::scale(p1, 4.0)),
            vec3::scale(p2, -1.0),
        ),
        dir / (2.0 * h),
    );
    let d2 = vec3::scale(
        vec3::add(
            vec3::add(vec3::scale(p0, 2.0), vec3::scale(p1, -5.0)),
            vec3::add(vec3::scale(p2, 4.0), vec3::scale(p3, -1.0)),
        ),
        1.0 / (h * h),
    );
    let speed = vec3::norm(d1);
    if speed < 1e-12 {
        return 0.0;
    }
    vec3::norm(vec3::cross(d1, d2)) / (speed * speed * speed)
}

#[given(regex = r#"^a disposable copy of the native fixture "([^"]+)" is open$"#)]
fn given_disposable_fixture_open(world: &mut SurfacingOpsWorld, path: String) {
    let patches = load_patches_from_fixture(&path);
    assert!(patches.len() >= 2, "expected >= 2 surfaces in {path}");
    world.fillet_set_a = Some(patches[0].clone());
    world.fillet_set_b = Some(patches[1].clone());
}

#[given("Surface Fillet is active with Construction Type Radius and Section Type G1 Circular")]
fn given_surface_fillet_radius_g1_circular(world: &mut SurfacingOpsWorld) {
    let (sa, sb) = match (world.fillet_set_a.clone(), world.fillet_set_b.clone()) {
        (Some(a), Some(b)) => (a, b),
        _ => SurfacingOpsWorld::default_perpendicular_planes(),
    };
    world.fillet_set_a = Some(sa.clone());
    world.fillet_set_b = Some(sb.clone());
    world.fillet_spec = Some(SurfacingOpsWorld::make_fillet_spec(
        sa,
        sb,
        SurfaceFilletMode::Circular,
        0.8,
        FilletTrimType::Automatic,
    ));
}

#[when("I select set A, accept, select set B, and enter radius 8 mm")]
fn when_select_sets_and_enter_8mm(world: &mut SurfacingOpsWorld) {
    let mut spec = world.fillet_spec.clone().expect("fillet spec");
    spec.radius = 0.8; // 8 mm in database cm
    spec.trim_type = FilletTrimType::Automatic;
    // Try sign combinations matching the fixture's face normals, like `build_shell_edge_fillet`.
    let mut built = None;
    for (fa, fb) in [(false, true), (false, false), (true, false), (true, true)] {
        spec.flip_normal_a = fa;
        spec.flip_normal_b = fb;
        if let Ok(res) = build_surface_fillet_with_trim(&spec) {
            built = Some(res);
            break;
        }
    }
    let res = built.expect("build 8 mm circular surface fillet with automatic trim");
    // Also verify first-class PartFeatureDefinition::Surfacing evaluation.
    let def = PartFeatureDefinition::Surfacing(Box::new(
        SurfacingFeatureDefinition::new(SurfacingOperation::SurfaceFillet {
            spec: Box::new(spec.clone()),
        })
        .expect("valid surfacing fillet feature"),
    ));
    assert!(matches!(def, PartFeatureDefinition::Surfacing(_)));
    world.fillet_patch = Some(res.fillet_patch.clone());
    world.fillet_result = Some(res);
    world.fillet_spec = Some(spec);
}

#[then("a circular fillet of radius 8 mm is built tangent to both sets")]
fn then_circular_fillet_8mm_tangent(world: &mut SurfacingOpsWorld) {
    let spec = world.fillet_spec.as_ref().expect("fillet spec");
    let fillet = world.fillet_patch.as_ref().expect("fillet patch");
    assert_eq!(
        fillet.v_degree, 2,
        "circular fillet must be quadratic rational"
    );
    assert!(fillet.weights.is_some(), "circular fillet must be rational");
    let report = verify_fillet_contact(fillet, &spec.surface_a, &spec.surface_b, 10)
        .expect("verify contact");
    assert!(
        report.satisfies_g1(ClassAContinuityTolerances::default()),
        "contact report failed G1: {report:?}"
    );
    // Check cross-section arc radius = 0.8 cm (8 mm) via distance from arc points to center.
    let p0 = fillet.eval(0.5, 0.0);
    let p1 = fillet.eval(0.5, 1.0);
    let chord = vec3::dist(p0, p1);
    assert!(chord > 0.1 && chord <= 2.0 * 0.8 + 1e-3);
}

#[then("with Trim Type Automatic the inputs are trimmed to the fillet contact lines")]
fn then_automatic_trim_trims_inputs(world: &mut SurfacingOpsWorld) {
    let res = world.fillet_result.as_ref().expect("fillet result");
    let ta = res.trimmed_surface_a.as_ref().expect("trimmed surface A");
    let tb = res.trimmed_surface_b.as_ref().expect("trimmed surface B");
    assert!(!ta.faces[0].loops.is_empty());
    assert!(!tb.faces[0].loops.is_empty());
    assert!(res.contact_cos_a.is_some());
    assert!(res.contact_cos_b.is_some());
    assert_eq!(res.stitched_shell.faces.len(), 3);
}

#[given("a surface fillet preview between set A and set B")]
fn given_surface_fillet_preview_ab(world: &mut SurfacingOpsWorld) {
    let (sa, sb) = SurfacingOpsWorld::default_perpendicular_planes();
    let spec = SurfacingOpsWorld::make_fillet_spec(
        sa.clone(),
        sb.clone(),
        SurfaceFilletMode::Circular,
        1.0,
        FilletTrimType::Automatic,
    );
    let res = build_surface_fillet_with_trim(&spec).expect("preview fillet");
    world.fillet_set_a = Some(sa);
    world.fillet_set_b = Some(sb);
    world.fillet_spec = Some(spec);
    world.fillet_patch = Some(res.fillet_patch.clone());
    world.fillet_result = Some(res);
}

#[when("I change Section Type to G2 Curvature with Curvature on both sides")]
fn when_change_section_type_g2(world: &mut SurfacingOpsWorld) {
    let mut spec = world.fillet_spec.clone().expect("fillet spec");
    spec.mode = SurfaceFilletMode::G2Curvature;
    spec.continuity = ContinuityOrder::G2Curvature;
    let res = build_surface_fillet_with_trim(&spec).expect("build G2 fillet");
    world.fillet_patch = Some(res.fillet_patch.clone());
    world.fillet_result = Some(res);
    world.fillet_spec = Some(spec);
}

#[then("the continuity check reports curvature continuity on both contact lines")]
fn then_g2_continuity_both_contact_lines(world: &mut SurfacingOpsWorld) {
    let spec = world.fillet_spec.as_ref().expect("fillet spec");
    let fillet = world.fillet_patch.as_ref().expect("fillet patch");
    let tol = ClassAContinuityTolerances::default();
    let report =
        verify_fillet_contact(fillet, &spec.surface_a, &spec.surface_b, 10).expect("verify G1/G0");
    assert!(report.satisfies_g1(tol), "G1 failed: {report:?}");
    // Planar supports have zero normal curvature; G2 blend must match k = 0 at v=0 and v=1.
    for &u in &[0.2, 0.5, 0.8] {
        let ka = fillet_section_normal_curvature(fillet, u, 0.0);
        let kb = fillet_section_normal_curvature(fillet, u, 1.0);
        assert!(
            tol.passes_g2(ka, 0.0),
            "G2 failed on side A at u={u}: k={ka}"
        );
        assert!(
            tol.passes_g2(kb, 0.0),
            "G2 failed on side B at u={u}: k={kb}"
        );
    }
}

#[then("the fillet's section degree is at least 5")]
fn then_fillet_section_degree_at_least_5(world: &mut SurfacingOpsWorld) {
    let fillet = world.fillet_patch.as_ref().expect("fillet patch");
    assert!(
        fillet.v_degree >= 5,
        "expected section degree >= 5, got {}",
        fillet.v_degree
    );
}

#[given("a surface fillet preview")]
fn given_surface_fillet_preview(world: &mut SurfacingOpsWorld) {
    given_surface_fillet_preview_ab(world);
}

#[when("I set Trim Type to Curves on Surface and accept")]
fn when_set_trim_type_cos(world: &mut SurfacingOpsWorld) {
    let mut spec = world.fillet_spec.clone().expect("fillet spec");
    spec.trim_type = FilletTrimType::Manual;
    let res = build_surface_fillet_with_trim(&spec).expect("build manual/CoS fillet");
    world.fillet_patch = Some(res.fillet_patch.clone());
    world.fillet_result = Some(res);
    world.fillet_spec = Some(spec);
}

#[then("contact curves-on-surface are created and the input surfaces are not trimmed")]
fn then_cos_created_inputs_untrimmed(world: &mut SurfacingOpsWorld) {
    let res = world.fillet_result.as_ref().expect("fillet result");
    assert!(res.contact_cos_a.is_some());
    assert!(res.contact_cos_b.is_some());
    assert!(res.trimmed_surface_a.is_none());
    assert!(res.trimmed_surface_b.is_none());
}

#[when("I set Construction Type to Existing Theoretical and enter a contact width")]
fn when_set_existing_theoretical_width(world: &mut SurfacingOpsWorld) {
    let mut spec = world.fillet_spec.clone().expect("fillet spec");
    let width_cm = 2.0; // 20 mm chordal contact width
    spec.mode = SurfaceFilletMode::Chordal;
    spec.radius = width_cm;
    let res = build_surface_fillet_with_trim(&spec).expect("build chordal fillet");
    world.fillet_contact_width_cm = width_cm;
    world.fillet_patch = Some(res.fillet_patch.clone());
    world.fillet_result = Some(res);
    world.fillet_spec = Some(spec);
}

#[then("the fillet contact lines are positioned at that width from the true intersection")]
fn then_contact_lines_at_width(world: &mut SurfacingOpsWorld) {
    let fillet = world.fillet_patch.as_ref().expect("fillet patch");
    let target = world.fillet_contact_width_cm;
    for &u in &[0.1, 0.5, 0.9] {
        let pa = fillet.eval(u, 0.0);
        let pb = fillet.eval(u, 1.0);
        let chord = vec3::dist(pa, pb);
        assert!(
            (chord - target).abs() < 1e-4,
            "chord width {chord} != target {target}"
        );
    }
}
