// SPDX-License-Identifier: GPL-2.0-only
//! Freeform control-cage synthesis (`freeform.getCage`) (`Oblikovati.API v0.169.0`, #4258).

use super::freeform_api::FreeformCageState;
use oblikovati_api::wire::{FreeformCageEdge, FreeformCageFace, FreeformGetCageResult};
use oblikovati_model::feature::freeform::{
    FreeformBoxDirection, FreeformCylinderDirection, FreeformDefinition, FreeformPrimitive,
};
use std::f64::consts::TAU;

pub(super) fn build_get_cage_result(
    id: u64,
    def: &FreeformDefinition,
    state: Option<&FreeformCageState>,
) -> FreeformGetCageResult {
    let (mut vertices, faces) = build_cage_geometry(def);
    let mut creased_edges = Vec::new();
    let level = state.map(|s| s.level).unwrap_or(0);
    if let Some(st) = state {
        for (&idx, &delta) in &st.vertex_offsets {
            if let Ok(u) = usize::try_from(idx)
                && let Some(v) = vertices.get_mut(u)
            {
                v[0] += delta[0];
                v[1] += delta[1];
                v[2] += delta[2];
            }
        }
        for (&[a, b], &sharpness) in &st.edge_creases {
            creased_edges.push(FreeformCageEdge { a, b, sharpness });
        }
    }
    FreeformGetCageResult {
        id,
        level,
        vertices: Some(vertices),
        faces: Some(faces),
        creased_edges: (!creased_edges.is_empty()).then_some(creased_edges),
    }
}

pub(super) fn build_cage_geometry(
    def: &FreeformDefinition,
) -> (Vec<[f64; 3]>, Vec<FreeformCageFace>) {
    let mut verts: Vec<[f64; 3]> = Vec::new();
    let mut faces: Vec<FreeformCageFace> = Vec::new();
    for prim in def.primitives() {
        let base = verts.len() as i64;
        match prim {
            FreeformPrimitive::Box(s) => {
                let (z0, z1) = match s.direction {
                    FreeformBoxDirection::OneSide => (0.0, s.height_cm),
                    FreeformBoxDirection::Symmetric => (-s.height_cm * 0.5, s.height_cm * 0.5),
                };
                push_box_cage(
                    &mut verts,
                    &mut faces,
                    base,
                    s.center_cm,
                    s.length_cm * 0.5,
                    s.width_cm * 0.5,
                    z0,
                    z1,
                );
            }
            FreeformPrimitive::Plane(s) => {
                let nx = s.length_faces.max(1) as usize;
                let ny = s.width_faces.max(1) as usize;
                let (cx, cy) = (s.center_cm[0], s.center_cm[1]);
                let (hx, hy) = (s.length_cm * 0.5, s.width_cm * 0.5);
                for j in 0..=ny {
                    let y = cy - hy + (j as f64 / ny as f64) * s.width_cm;
                    for i in 0..=nx {
                        let x = cx - hx + (i as f64 / nx as f64) * s.length_cm;
                        verts.push([x, y, 0.0]);
                    }
                }
                let stride = (nx + 1) as i64;
                for j in 0..ny as i64 {
                    for i in 0..nx as i64 {
                        let v00 = base + j * stride + i;
                        faces.push(FreeformCageFace {
                            vertices: Some(vec![v00, v00 + 1, v00 + stride + 1, v00 + stride]),
                        });
                    }
                }
            }
            FreeformPrimitive::Cylinder(s) => {
                let n = s.diameter_faces.max(3) as usize;
                let h = s.height_faces.max(1) as usize;
                let (z0, z1) = match s.direction {
                    FreeformCylinderDirection::OneSide => (0.0, s.height_cm),
                    FreeformCylinderDirection::Symmetric => (-s.height_cm * 0.5, s.height_cm * 0.5),
                };
                let (cx, cy) = (s.center_cm[0], s.center_cm[1]);
                for j in 0..=h {
                    let z = z0 + (j as f64 / h as f64) * (z1 - z0);
                    for i in 0..n {
                        let ang = TAU * (i as f64 / n as f64);
                        verts.push([
                            cx + s.radius_cm * ang.cos(),
                            cy + s.radius_cm * ang.sin(),
                            z,
                        ]);
                    }
                }
                let ni = n as i64;
                for j in 0..h as i64 {
                    for i in 0..ni {
                        let i_next = (i + 1) % ni;
                        let r0 = base + j * ni;
                        let r1 = base + (j + 1) * ni;
                        faces.push(FreeformCageFace {
                            vertices: Some(vec![r0 + i, r0 + i_next, r1 + i_next, r1 + i]),
                        });
                    }
                }
            }
            FreeformPrimitive::Sphere(s) => {
                let lon = s.longitude.max(3) as usize;
                let lat = s.latitude.max(2) as usize;
                let (cx, cy, r) = (s.center_cm[0], s.center_cm[1], s.radius_cm);
                verts.push([cx, cy, -r]);
                for j in 1..lat {
                    let phi = -std::f64::consts::FRAC_PI_2
                        + std::f64::consts::PI * (j as f64 / lat as f64);
                    let (sp, cp) = (phi.sin(), phi.cos());
                    for i in 0..lon {
                        let th = TAU * (i as f64 / lon as f64);
                        verts.push([cx + r * cp * th.cos(), cy + r * cp * th.sin(), r * sp]);
                    }
                }
                verts.push([cx, cy, r]);
                let lon_i = lon as i64;
                let north = base + 1 + ((lat - 1) * lon) as i64;
                for i in 0..lon_i {
                    let i_next = (i + 1) % lon_i;
                    faces.push(FreeformCageFace {
                        vertices: Some(vec![base, base + 1 + i_next, base + 1 + i]),
                    });
                    for j in 0..(lat as i64 - 2) {
                        let r0 = base + 1 + j * lon_i;
                        let r1 = r0 + lon_i;
                        faces.push(FreeformCageFace {
                            vertices: Some(vec![r0 + i, r0 + i_next, r1 + i_next, r1 + i]),
                        });
                    }
                    let top_ring = base + 1 + (lat as i64 - 2) * lon_i;
                    faces.push(FreeformCageFace {
                        vertices: Some(vec![top_ring + i, top_ring + i_next, north]),
                    });
                }
            }
            FreeformPrimitive::Torus(s) => {
                let n1 = s.radius_faces.max(3) as usize;
                let n2 = s.ring_faces.max(3) as usize;
                let (cx, cy) = (s.center_cm[0], s.center_cm[1]);
                for i in 0..n1 {
                    let u = TAU * (i as f64 / n1 as f64);
                    for j in 0..n2 {
                        let v = TAU * (j as f64 / n2 as f64);
                        let rr = s.radius_cm + s.ring_cm * v.cos();
                        verts.push([cx + rr * u.cos(), cy + rr * u.sin(), s.ring_cm * v.sin()]);
                    }
                }
                let (n1i, n2i) = (n1 as i64, n2 as i64);
                for i in 0..n1i {
                    let inx = (i + 1) % n1i;
                    for j in 0..n2i {
                        let jnx = (j + 1) % n2i;
                        faces.push(FreeformCageFace {
                            vertices: Some(vec![
                                base + i * n2i + j,
                                base + inx * n2i + j,
                                base + inx * n2i + jnx,
                                base + i * n2i + jnx,
                            ]),
                        });
                    }
                }
            }
            FreeformPrimitive::Quadball(s) => {
                let a = s.radius_cm / 3.0_f64.sqrt();
                push_box_cage(&mut verts, &mut faces, base, s.center_cm, a, a, -a, a);
            }
        }
    }
    (verts, faces)
}

#[allow(clippy::too_many_arguments)]
fn push_box_cage(
    verts: &mut Vec<[f64; 3]>,
    faces: &mut Vec<FreeformCageFace>,
    base: i64,
    center: [f64; 2],
    hx: f64,
    hy: f64,
    z0: f64,
    z1: f64,
) {
    let (cx, cy) = (center[0], center[1]);
    verts.extend_from_slice(&[
        [cx - hx, cy - hy, z0],
        [cx + hx, cy - hy, z0],
        [cx + hx, cy + hy, z0],
        [cx - hx, cy + hy, z0],
        [cx - hx, cy - hy, z1],
        [cx + hx, cy - hy, z1],
        [cx + hx, cy + hy, z1],
        [cx - hx, cy + hy, z1],
    ]);
    for quad in [
        [0, 3, 2, 1],
        [4, 5, 6, 7],
        [0, 1, 5, 4],
        [1, 2, 6, 5],
        [2, 3, 7, 6],
        [3, 0, 4, 7],
    ] {
        faces.push(FreeformCageFace {
            vertices: Some(quad.into_iter().map(|i| base + i).collect()),
        });
    }
}
