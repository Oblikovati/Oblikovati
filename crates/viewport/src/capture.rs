// SPDX-License-Identifier: GPL-2.0-only
//! Deterministic offscreen RGBA framebuffer renderer for `DisplayHost` (`viewport.capture`).

use crate::{
    camera::{ViewportCamera, dot, normalize},
    scene::{Rgba, ViewportScene},
};
use oblikovati_foundation::Vec3;

/// Captured RGBA8 framebuffer returned by `DisplayHost` (`METHOD_VIEWPORT_CAPTURE`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ViewportCapture {
    pub width: u32,
    pub height: u32,
    pub rgba: Vec<u8>,
}

/// Deterministically rasterize `ViewportScene` from `ViewportCamera` into an RGBA8 framebuffer.
pub fn render_scene_rgba(
    scene: &ViewportScene,
    camera: &ViewportCamera,
    width: u32,
    height: u32,
) -> ViewportCapture {
    let w = width.max(1) as usize;
    let h = height.max(1) as usize;
    let mut rgba = vec![0u8; w * h * 4];
    let mut depth = vec![f64::INFINITY; w * h];

    // Gradient background fill.
    for y in 0..h {
        let t = y as f32 / (h.saturating_sub(1).max(1)) as f32;
        let bg = lerp_rgba(scene.background.top, scene.background.bottom, t);
        let px = to_u8_rgba(bg);
        for x in 0..w {
            let idx = (y * w + x) * 4;
            rgba[idx..idx + 4].copy_from_slice(&px);
        }
    }

    let fwd = camera.forward();
    let right = camera.right();
    let up = camera.true_up();
    let light_dir = normalize(Vec3::new(0.4, -0.6, 0.8));
    let aspect = w as f64 / h as f64;
    let f = 1.0 / (camera.fov_deg.to_radians() * 0.5).tan().max(1e-3);

    for tri in &scene.triangles {
        let mut pts = [[0.0f64; 3]; 3];
        let mut behind = false;
        for (i, v) in tri.vertices.iter().enumerate() {
            let rel = *v - camera.eye_cm;
            let cx = dot(rel, right);
            let cy = dot(rel, up);
            let cz = dot(rel, fwd);
            if cz <= 0.05 {
                behind = true;
                break;
            }
            let (nx, ny) = if camera.orthographic {
                let scale = 1.0 / camera.distance().max(1.0);
                (cx * scale / aspect, cy * scale)
            } else {
                ((cx * f / cz) / aspect, (cy * f / cz))
            };
            pts[i] = [(nx * 0.5 + 0.5) * w as f64, (0.5 - ny * 0.5) * h as f64, cz];
        }
        if behind {
            continue;
        }
        let lambert = dot(normalize(tri.normal), light_dir).abs() as f32;
        let shade = 0.35 + 0.65 * lambert;
        let shaded = to_u8_rgba(Rgba::new(
            (tri.color.r * shade).clamp(0.0, 1.0),
            (tri.color.g * shade).clamp(0.0, 1.0),
            (tri.color.b * shade).clamp(0.0, 1.0),
            tri.color.a,
        ));
        rasterize_triangle(&mut rgba, &mut depth, w, h, pts, shaded);
    }

    ViewportCapture {
        width: w as u32,
        height: h as u32,
        rgba,
    }
}

fn rasterize_triangle(
    rgba: &mut [u8],
    depth: &mut [f64],
    w: usize,
    h: usize,
    pts: [[f64; 3]; 3],
    color: [u8; 4],
) {
    let min_x = pts[0][0].min(pts[1][0]).min(pts[2][0]).floor().max(0.0) as usize;
    let max_x = pts[0][0]
        .max(pts[1][0])
        .max(pts[2][0])
        .ceil()
        .min((w - 1) as f64) as usize;
    let min_y = pts[0][1].min(pts[1][1]).min(pts[2][1]).floor().max(0.0) as usize;
    let max_y = pts[0][1]
        .max(pts[1][1])
        .max(pts[2][1])
        .ceil()
        .min((h - 1) as f64) as usize;

    let area = edge_fn(pts[0], pts[1], pts[2]);
    if area.abs() < 1e-6 {
        return;
    }
    for y in min_y..=max_y {
        for x in min_x..=max_x {
            let p = [x as f64 + 0.5, y as f64 + 0.5, 0.0];
            let w0 = edge_fn(pts[1], pts[2], p) / area;
            let w1 = edge_fn(pts[2], pts[0], p) / area;
            let w2 = edge_fn(pts[0], pts[1], p) / area;
            if w0 >= 0.0 && w1 >= 0.0 && w2 >= 0.0 {
                let z = w0 * pts[0][2] + w1 * pts[1][2] + w2 * pts[2][2];
                let slot = y * w + x;
                if z < depth[slot] {
                    depth[slot] = z;
                    let idx = slot * 4;
                    rgba[idx..idx + 4].copy_from_slice(&color);
                }
            }
        }
    }
}

fn edge_fn(a: [f64; 3], b: [f64; 3], c: [f64; 3]) -> f64 {
    (c[0] - a[0]) * (b[1] - a[1]) - (c[1] - a[1]) * (b[0] - a[0])
}

fn lerp_rgba(a: Rgba, b: Rgba, t: f32) -> Rgba {
    Rgba::new(
        a.r + (b.r - a.r) * t,
        a.g + (b.g - a.g) * t,
        a.b + (b.b - a.b) * t,
        a.a + (b.a - a.a) * t,
    )
}

fn to_u8_rgba(c: Rgba) -> [u8; 4] {
    [
        (c.r.clamp(0.0, 1.0) * 255.0).round() as u8,
        (c.g.clamp(0.0, 1.0) * 255.0).round() as u8,
        (c.b.clamp(0.0, 1.0) * 255.0).round() as u8,
        (c.a.clamp(0.0, 1.0) * 255.0).round() as u8,
    ]
}
