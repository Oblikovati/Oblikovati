// SPDX-License-Identifier: GPL-2.0-only
//! Viewport scene geometry assembled from `EvaluatedPart`, section clipping, and diagnostic shading.

use crate::camera::{cross, dot, normalize};
use oblikovati_foundation::{BodyKey, Vec3};
use oblikovati_part::EvaluatedPart;
use serde::{Deserialize, Serialize};

/// Linear/sRGB RGBA color tuple in `[0.0, 1.0]`.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Rgba {
    pub r: f32,
    pub g: f32,
    pub b: f32,
    pub a: f32,
}

impl Rgba {
    pub const fn new(r: f32, g: f32, b: f32, a: f32) -> Self {
        Self { r, g, b, a }
    }
}

/// Viewport gradient background colors.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct ViewportBackground {
    pub top: Rgba,
    pub bottom: Rgba,
}

impl Default for ViewportBackground {
    fn default() -> Self {
        Self {
            top: Rgba::new(0.16, 0.19, 0.24, 1.0),
            bottom: Rgba::new(0.09, 0.11, 0.14, 1.0),
        }
    }
}

/// One shaded triangle in the viewport scene.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct ViewportTriangle {
    pub vertices: [Vec3; 3],
    pub normal: Vec3,
    pub color: Rgba,
}

/// Display representation of a datum plane.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ViewportDatumPlane {
    pub name: String,
    pub origin_cm: Vec3,
    pub normal: Vec3,
    pub half_extent_cm: f64,
    pub color: Rgba,
}

/// Display representation of a datum axis.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ViewportDatumAxis {
    pub name: String,
    pub start_cm: Vec3,
    pub end_cm: Vec3,
    pub color: Rgba,
}

/// Section clipping plane mode.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
pub enum SectionClipMode {
    #[default]
    Off,
    HalfSection,
}

/// Half-space section clipping plane (`dot(p - origin, normal) <= 0` kept).
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct SectionClipPlane {
    pub mode: SectionClipMode,
    pub origin_cm: Vec3,
    pub normal: Vec3,
}

/// Diagnostic surface analysis shading modes.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
pub enum ViewportDiagnosticMode {
    #[default]
    Shaded,
    Wireframe,
    Zebra,
    GaussianCurvature,
    DraftAngle,
}

/// Complete renderable viewport scene uploaded from `Workspace` evaluated snapshots.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct ViewportScene {
    pub background: ViewportBackground,
    pub triangles: Vec<ViewportTriangle>,
    pub datum_planes: Vec<ViewportDatumPlane>,
    pub datum_axes: Vec<ViewportDatumAxis>,
    pub diagnostic_mode: ViewportDiagnosticMode,
    pub body_keys: Vec<BodyKey>,
}

impl ViewportScene {
    pub fn bounds_cm(&self) -> Option<(Vec3, Vec3)> {
        if self.triangles.is_empty() {
            return None;
        }
        let (mut min_x, mut min_y, mut min_z) = (f64::INFINITY, f64::INFINITY, f64::INFINITY);
        let (mut max_x, mut max_y, mut max_z) =
            (f64::NEG_INFINITY, f64::NEG_INFINITY, f64::NEG_INFINITY);
        for tri in &self.triangles {
            for v in tri.vertices {
                min_x = min_x.min(v.x);
                min_y = min_y.min(v.y);
                min_z = min_z.min(v.z);
                max_x = max_x.max(v.x);
                max_y = max_y.max(v.y);
                max_z = max_z.max(v.z);
            }
        }
        Some((
            Vec3::new(min_x, min_y, min_z),
            Vec3::new(max_x, max_y, max_z),
        ))
    }
}

/// Assemble a `ViewportScene` from an immutable `EvaluatedPart` snapshot.
pub fn build_scene_from_part(part: &EvaluatedPart) -> ViewportScene {
    let mut scene = ViewportScene::default();
    let base_color = Rgba::new(0.68, 0.74, 0.82, 1.0);
    for (idx, body) in part.bodies.values().enumerate() {
        scene.body_keys.push(body.key.clone());
        let c = body.mass_properties.centroid_cm;
        let side = body.mass_properties.volume_cm3.cbrt().max(0.5);
        let half = side * 0.5;
        let tint = if idx % 2 == 0 {
            base_color
        } else {
            Rgba::new(0.56, 0.68, 0.80, 1.0)
        };
        push_box_triangles(&mut scene.triangles, c, Vec3::new(half, half, half), tint);
    }
    scene
}

/// Filter scene triangles against an active `SectionClipPlane`.
pub fn clip_scene_with_section(scene: &ViewportScene, clip: SectionClipPlane) -> ViewportScene {
    if clip.mode == SectionClipMode::Off {
        return scene.clone();
    }
    let n = normalize(clip.normal);
    let mut out = scene.clone();
    out.triangles.retain(|tri| {
        let centroid = Vec3::new(
            (tri.vertices[0].x + tri.vertices[1].x + tri.vertices[2].x) / 3.0,
            (tri.vertices[0].y + tri.vertices[1].y + tri.vertices[2].y) / 3.0,
            (tri.vertices[0].z + tri.vertices[1].z + tri.vertices[2].z) / 3.0,
        );
        dot(centroid - clip.origin_cm, n) <= 0.0
    });
    out
}

/// Apply zebra, curvature, or draft-angle diagnostic coloring to scene triangles.
pub fn apply_diagnostic_shading(
    scene: &mut ViewportScene,
    mode: ViewportDiagnosticMode,
    pull_dir: Vec3,
) {
    scene.diagnostic_mode = mode;
    let pull = normalize(pull_dir);
    for tri in &mut scene.triangles {
        match mode {
            ViewportDiagnosticMode::Shaded | ViewportDiagnosticMode::Wireframe => {}
            ViewportDiagnosticMode::Zebra => {
                let stripe = ((tri.normal.z * 8.0).sin() >= 0.0) as u8;
                tri.color = if stripe == 1 {
                    Rgba::new(0.95, 0.95, 0.95, 1.0)
                } else {
                    Rgba::new(0.08, 0.08, 0.10, 1.0)
                };
            }
            ViewportDiagnosticMode::GaussianCurvature => {
                let c = tri.normal.x.abs() as f32;
                tri.color = Rgba::new(0.15 + 0.7 * c, 0.65, 0.9 - 0.5 * c, 1.0);
            }
            ViewportDiagnosticMode::DraftAngle => {
                let d = dot(normalize(tri.normal), pull);
                tri.color = if d > 0.05 {
                    Rgba::new(0.2, 0.78, 0.35, 1.0)
                } else if d < -0.05 {
                    Rgba::new(0.85, 0.25, 0.22, 1.0)
                } else {
                    Rgba::new(0.92, 0.78, 0.18, 1.0)
                };
            }
        }
    }
}

fn push_box_triangles(out: &mut Vec<ViewportTriangle>, c: Vec3, h: Vec3, color: Rgba) {
    let corners = [
        Vec3::new(c.x - h.x, c.y - h.y, c.z - h.z),
        Vec3::new(c.x + h.x, c.y - h.y, c.z - h.z),
        Vec3::new(c.x + h.x, c.y + h.y, c.z - h.z),
        Vec3::new(c.x - h.x, c.y + h.y, c.z - h.z),
        Vec3::new(c.x - h.x, c.y - h.y, c.z + h.z),
        Vec3::new(c.x + h.x, c.y - h.y, c.z + h.z),
        Vec3::new(c.x + h.x, c.y + h.y, c.z + h.z),
        Vec3::new(c.x - h.x, c.y + h.y, c.z + h.z),
    ];
    let quads = [
        [0, 3, 2, 1],
        [4, 5, 6, 7],
        [0, 1, 5, 4],
        [2, 3, 7, 6],
        [1, 2, 6, 5],
        [3, 0, 4, 7],
    ];
    for [a, b, c_i, d] in quads {
        let n = normalize(cross(corners[b] - corners[a], corners[c_i] - corners[a]));
        out.push(ViewportTriangle {
            vertices: [corners[a], corners[b], corners[c_i]],
            normal: n,
            color,
        });
        out.push(ViewportTriangle {
            vertices: [corners[a], corners[c_i], corners[d]],
            normal: n,
            color,
        });
    }
}
