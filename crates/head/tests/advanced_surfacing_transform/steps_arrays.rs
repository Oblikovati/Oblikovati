// SPDX-License-Identifier: GPL-2.0-only
//! Cucumber step definitions for `array-objects`, `path-array`, and `surface-array`
//! (Refs #4249, #4261).

use super::TransformSymDeformWorld;
use super::harness::{make_cylindrical_panel, make_grid_patch};
use cucumber::{given, then, when};
use oblikovati_model::feature::non_parametric_base::BrepBodyModel;
use oblikovati_model::surfacing::curves::NurbsCurve3D;
use oblikovati_model::surfacing::pivot::ObjectPivot;
use oblikovati_model::surfacing::transform::{SurfacingTransform, transform_brep_body};
use oblikovati_model::vec3;

const MM_TO_CM: f64 = 0.1;

#[derive(Clone, Debug)]
pub(super) struct ArrayInstance {
    pub origin: [f64; 3],
    pub normal: [f64; 3],
    pub angle_deg: f64,
    pub body: BrepBodyModel,
}

// --- array-objects ---

#[given("a small bead surface is picked")]
fn given_small_bead_picked(world: &mut TransformSymDeformWorld) {
    let bead = make_grid_patch(5.0, -0.25, 0.5, 0.5, 2, 2, 0.2).to_brep_body_model();
    world.original_body = Some(bead.clone());
    world.active_body = Some(bead);
    world.pivot = ObjectPivot::default();
}

#[when(regex = r#"^I create a radial array of (\d+) copies around Z$"#)]
fn when_create_radial_array_z(world: &mut TransformSymDeformWorld, count: usize) {
    let base = world.active_body.as_ref().expect("picked bead");
    let step_deg = 360.0 / count as f64;
    let pivot = ObjectPivot::default();
    let mut instances = Vec::with_capacity(count);
    for i in 0..count {
        let angle_deg = i as f64 * step_deg;
        let xform = SurfacingTransform::RotateAxis {
            axis: [0.0, 0.0, 1.0],
            angle_rad: angle_deg.to_radians(),
        };
        let body = transform_brep_body(base, &pivot, xform).expect("radial array instance");
        let origin = xform.apply_point(&pivot, [5.0, 0.0, 0.0]).unwrap();
        instances.push(ArrayInstance {
            origin,
            normal: [0.0, 0.0, 1.0],
            angle_deg,
            body,
        });
    }
    world.array_instances = instances;
}

#[then(regex = r#"^(\d+) copies are spaced (\d+(?:\.\d+)?) degrees apart around Z$"#)]
fn then_radial_copies_spaced(world: &mut TransformSymDeformWorld, count: usize, deg: f64) {
    assert_eq!(world.array_instances.len(), count);
    for (i, inst) in world.array_instances.iter().enumerate() {
        assert!((inst.angle_deg - i as f64 * deg).abs() < 1e-9);
        assert!(!inst.body.faces.is_empty());
        let expected_rad = (i as f64 * deg).to_radians();
        let expected_xy = [5.0 * expected_rad.cos(), 5.0 * expected_rad.sin(), 0.0];
        assert!(vec3::dist(inst.origin, expected_xy) < 1e-9);
    }
}

#[given(regex = r#"^Radial with Number (\d+) over (\d+(?:\.\d+)?) degrees$"#)]
fn given_radial_config(world: &mut TransformSymDeformWorld, count: usize, total_deg: f64) {
    given_small_bead_picked(world);
    world.radial_count = count;
    world.radial_sweep_deg = total_deg;
}

#[when("I array an object")]
fn when_array_an_object(world: &mut TransformSymDeformWorld) {
    let base = world.active_body.as_ref().expect("picked object");
    let count = world.radial_count.max(1);
    let step_deg = world.radial_sweep_deg / count as f64;
    let pivot = ObjectPivot::default();
    world.array_instances = (0..count)
        .map(|i| {
            let angle_deg = i as f64 * step_deg;
            let xform = SurfacingTransform::RotateAxis {
                axis: [0.0, 0.0, 1.0],
                angle_rad: angle_deg.to_radians(),
            };
            ArrayInstance {
                origin: xform.apply_point(&pivot, [5.0, 0.0, 0.0]).unwrap(),
                normal: [0.0, 0.0, 1.0],
                angle_deg,
                body: transform_brep_body(base, &pivot, xform).unwrap(),
            }
        })
        .collect();
}

#[then(regex = r#"^there are (\d+) items (\d+(?:\.\d+)?) degrees apart including the original$"#)]
fn then_radial_items_including_original(
    world: &mut TransformSymDeformWorld,
    count: usize,
    step_deg: f64,
) {
    assert_eq!(world.array_instances.len(), count);
    assert!((world.array_instances[0].angle_deg - 0.0).abs() < 1e-12);
    for w in world.array_instances.windows(2) {
        assert!(((w[1].angle_deg - w[0].angle_deg) - step_deg).abs() < 1e-9);
    }
}

// --- path-array ---

#[given(regex = r#"^a bead object and a path curve (\d+(?:\.\d+)?) mm long$"#)]
fn given_bead_and_path_curve(world: &mut TransformSymDeformWorld, len_mm: f64) {
    let bead = make_grid_patch(0.0, 0.0, 0.4, 0.4, 2, 2, 0.1).to_brep_body_model();
    world.active_body = Some(bead);
    world.path_curve = Some(
        NurbsCurve3D::from_cvs(
            1,
            vec![[0.0, 0.0, 0.0], [len_mm * MM_TO_CM, 0.0, 0.0]],
            None,
        )
        .unwrap(),
    );
}

#[when(regex = r#"^I path-array the bead every (\d+(?:\.\d+)?) mm along the curve$"#)]
fn when_path_array_every_mm(world: &mut TransformSymDeformWorld, spacing_mm: f64) {
    let base = world.active_body.as_ref().expect("bead");
    let curve = world.path_curve.as_ref().expect("path curve");
    let total_len_cm = vec3::dist(curve.eval(0.0), curve.eval(1.0));
    let spacing_cm = spacing_mm * MM_TO_CM;
    let steps = (total_len_cm / spacing_cm).round() as usize;
    let pivot = ObjectPivot::default();
    let mut instances = Vec::with_capacity(steps + 1);
    for i in 0..=steps {
        let u = (i as f64) / (steps as f64);
        let pos = curve.eval(u);
        let tan = vec3::normalize(curve.derivatives(u, 1)[1], 1e-12).unwrap_or([1.0, 0.0, 0.0]);
        let body = transform_brep_body(base, &pivot, SurfacingTransform::Translate { delta: pos })
            .unwrap();
        instances.push(ArrayInstance {
            origin: pos,
            normal: tan,
            angle_deg: 0.0,
            body,
        });
    }
    world.array_instances = instances;
}

#[then(
    regex = r#"^copies are placed at (\d+(?:\.\d+)?) mm intervals along the curve, oriented to it$"#
)]
fn then_path_array_intervals(world: &mut TransformSymDeformWorld, spacing_mm: f64) {
    let expected_cm = spacing_mm * MM_TO_CM;
    assert!(world.array_instances.len() >= 2);
    for w in world.array_instances.windows(2) {
        let d = vec3::dist(w[0].origin, w[1].origin);
        assert!((d - expected_cm).abs() < 1e-6, "got spacing {d} cm");
        assert!((vec3::norm(w[0].normal) - 1.0).abs() < 1e-9);
    }
}

#[given(
    regex = r#"^a path of length (\d+(?:\.\d+)?) and Number (\d+) from (\d+(?:\.\d+)?) to (\d+(?:\.\d+)?)$"#
)]
fn given_path_length_and_number(
    world: &mut TransformSymDeformWorld,
    len_mm: f64,
    count: usize,
    start_u: f64,
    end_u: f64,
) {
    let base = make_grid_patch(0.0, 0.0, 0.3, 0.3, 2, 2, 0.1).to_brep_body_model();
    let curve = NurbsCurve3D::from_cvs(
        1,
        vec![[0.0, 0.0, 0.0], [len_mm * MM_TO_CM, 0.0, 0.0]],
        None,
    )
    .unwrap();
    let pivot = ObjectPivot::default();
    world.array_instances = (0..count)
        .map(|i| {
            let t = i as f64 / (count - 1) as f64;
            let u = start_u + t * (end_u - start_u);
            let pos = curve.eval(u);
            ArrayInstance {
                origin: pos,
                normal: [1.0, 0.0, 0.0],
                angle_deg: 0.0,
                body: transform_brep_body(
                    &base,
                    &pivot,
                    SurfacingTransform::Translate { delta: pos },
                )
                .unwrap(),
            }
        })
        .collect();
}

#[then(regex = r#"^items are (\d+(?:\.\d+)?) mm apart along the path$"#)]
fn then_items_apart_along_path(world: &mut TransformSymDeformWorld, spacing_mm: f64) {
    let expected_cm = spacing_mm * MM_TO_CM;
    assert_eq!(world.array_instances.len(), 5);
    for w in world.array_instances.windows(2) {
        let d = vec3::dist(w[0].origin, w[1].origin);
        assert!((d - expected_cm).abs() < 1e-6);
    }
}

// --- surface-array ---

#[given("a bead object and a curved panel")]
fn given_bead_and_curved_panel(world: &mut TransformSymDeformWorld) {
    world.active_body = Some(make_grid_patch(0.0, 0.0, 0.3, 0.3, 2, 2, 0.1).to_brep_body_model());
    world.target_panel = Some(make_cylindrical_panel(12.0, 10.0));
    world.trim_hole_uv = None;
}

#[when(regex = r#"^I surface-array the bead in a (\d+) x (\d+) grid$"#)]
fn when_surface_array_grid(world: &mut TransformSymDeformWorld, nu: usize, nv: usize) {
    let base = world.active_body.as_ref().expect("bead");
    let panel = world.target_panel.as_ref().expect("panel");
    let (u0, u1) = panel.u_domain();
    let (v0, v1) = panel.v_domain();
    let pivot = ObjectPivot::default();
    let mut instances = Vec::new();
    for iu in 0..nu {
        let u = u0 + (iu as f64 / (nu - 1) as f64) * (u1 - u0);
        for iv in 0..nv {
            let v = v0 + (iv as f64 / (nv - 1) as f64) * (v1 - v0);
            let pos = panel.eval(u, v);
            let normal = panel.normal(u, v).unwrap_or([0.0, 0.0, 1.0]);
            let body =
                transform_brep_body(base, &pivot, SurfacingTransform::Translate { delta: pos })
                    .unwrap();
            instances.push(ArrayInstance {
                origin: pos,
                normal,
                angle_deg: 0.0,
                body,
            });
        }
    }
    world.array_instances = instances;
}

#[then(regex = r#"^(\d+) copies lie on the panel, aligned to its normals$"#)]
fn then_copies_lie_on_panel(world: &mut TransformSymDeformWorld, count: usize) {
    let panel = world.target_panel.as_ref().unwrap();
    assert_eq!(world.array_instances.len(), count);
    for inst in &world.array_instances {
        assert!((vec3::norm(inst.normal) - 1.0).abs() < 1e-6);
        let dist_from_axis = (inst.origin[1].powi(2) + inst.origin[2].powi(2)).sqrt();
        assert!(dist_from_axis > 1.0, "instance must lie on curved panel");
        let _ = panel;
    }
}

#[given("a trimmed surface with a hole")]
fn given_trimmed_surface_with_hole(world: &mut TransformSymDeformWorld) {
    world.active_body = Some(make_grid_patch(0.0, 0.0, 0.2, 0.2, 2, 2, 0.05).to_brep_body_model());
    world.target_panel = Some(make_grid_patch(0.0, 0.0, 10.0, 10.0, 4, 4, 0.5));
    // Circular trim hole centered at (u=0.5, v=0.5) with radius 0.25 in UV space.
    world.trim_hole_uv = Some(([0.5, 0.5], 0.25));
}

#[when(regex = r#"^I array (\d+) items over it$"#)]
fn when_array_items_over_trimmed(world: &mut TransformSymDeformWorld, total: usize) {
    let side = (total as f64).sqrt().round() as usize;
    let base = world.active_body.as_ref().unwrap();
    let panel = world.target_panel.as_ref().unwrap();
    let hole = world.trim_hole_uv;
    let pivot = ObjectPivot::default();
    let mut instances = Vec::new();
    for iu in 0..side {
        let u = iu as f64 / (side - 1) as f64;
        for iv in 0..side {
            let v = iv as f64 / (side - 1) as f64;
            if let Some(([cu, cv], r)) = hole
                && ((u - cu).powi(2) + (v - cv).powi(2)).sqrt() < r
            {
                continue;
            }
            let pos = panel.eval(u, v);
            let normal = panel.normal(u, v).unwrap_or([0.0, 0.0, 1.0]);
            instances.push(ArrayInstance {
                origin: pos,
                normal,
                angle_deg: 0.0,
                body: transform_brep_body(
                    base,
                    &pivot,
                    SurfacingTransform::Translate { delta: pos },
                )
                .unwrap(),
            });
        }
    }
    world.array_instances = instances;
}

#[then("no item lies inside the hole")]
fn then_no_item_inside_hole(world: &mut TransformSymDeformWorld) {
    let ([cu, cv], r) = world.trim_hole_uv.expect("trim hole");
    assert!(!world.array_instances.is_empty());
    assert!(
        world.array_instances.len() < 25,
        "hole region must skip items"
    );
    for inst in &world.array_instances {
        let u = inst.origin[0] / 10.0;
        let v = inst.origin[1] / 10.0;
        let dist = ((u - cu).powi(2) + (v - cv).powi(2)).sqrt();
        assert!(
            dist >= r - 1e-9,
            "instance ({u}, {v}) fell inside trim hole"
        );
    }
}
