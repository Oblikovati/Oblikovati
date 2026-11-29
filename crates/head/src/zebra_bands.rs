// SPDX-License-Identifier: GPL-2.0-only
//! Subdivide solid scene triangles into alternating black and white zebra analysis bands.
use oblikovati_viewport::{ViewportScene, ViewportTriangle};

const ZEBRA_BLACK: [f32; 4] = [0.002, 0.002, 0.002, 1.0];
const ZEBRA_WHITE: [f32; 4] = [1.0, 1.0, 1.0, 1.0];
const TARGET_BAND_COUNT: f32 = 10.0;
const MAX_BANDS_PER_TRIANGLE: i64 = 64;

#[derive(Clone, Copy)]
struct BandVertex {
    pos: [f32; 3],
    norm: Option<[f32; 3]>,
    coord: f32,
}

/// Replace solid triangle colors with alternating black and white zebra analysis stripes.
/// Example: `apply_zebra_bands(&mut scene);`.
pub(crate) fn apply_zebra_bands(scene: &mut ViewportScene) {
    let source = std::mem::take(&mut scene.triangles);
    let stripe_width = adaptive_stripe_width(&source);
    let mut output = Vec::with_capacity(source.len().saturating_mul(4));
    for tri in source {
        slice_triangle(&tri, stripe_width, &mut output);
    }
    scene.triangles = output;
}

fn adaptive_stripe_width(triangles: &[ViewportTriangle]) -> f32 {
    let mut min_p = f32::INFINITY;
    let mut max_p = f32::NEG_INFINITY;
    for tri in triangles {
        for pos in tri.positions {
            let p = pos[0] + pos[1] + pos[2];
            if p.is_finite() {
                min_p = min_p.min(p);
                max_p = max_p.max(p);
            }
        }
    }
    let span = max_p - min_p;
    if span.is_finite() && span > 1e-6 {
        span / TARGET_BAND_COUNT
    } else {
        1.0
    }
}

fn stripe_coord(pos: [f32; 3], stripe_width: f32) -> f32 {
    (pos[0] + pos[1] + pos[2]) / stripe_width
}

fn slice_triangle(tri: &ViewportTriangle, stripe_width: f32, out: &mut Vec<ViewportTriangle>) {
    let verts = [0, 1, 2].map(|i| BandVertex {
        pos: tri.positions[i],
        norm: tri.normals.map(|ns| ns[i]),
        coord: stripe_coord(tri.positions[i], stripe_width),
    });
    let min_s = verts[0].coord.min(verts[1].coord).min(verts[2].coord);
    let max_s = verts[0].coord.max(verts[1].coord).max(verts[2].coord);
    if !min_s.is_finite() || !max_s.is_finite() {
        out.push(*tri);
        return;
    }
    let band_min = min_s.floor() as i64;
    let band_max = max_s.floor() as i64;
    if band_max - band_min > MAX_BANDS_PER_TRIANGLE {
        let color = band_color(band_min);
        out.push(ViewportTriangle { color, ..*tri });
        return;
    }
    for band in band_min..=band_max {
        let lo = band as f32;
        let hi = (band + 1) as f32;
        let clipped_lo = clip_polygon(&verts, |v| v.coord >= lo, lo);
        if clipped_lo.len() < 3 {
            continue;
        }
        let clipped = clip_polygon(&clipped_lo, |v| v.coord <= hi, hi);
        if clipped.len() < 3 {
            continue;
        }
        let color = band_color(band);
        emit_fan(&clipped, color, tri.face_index, out);
    }
}

fn band_color(band: i64) -> [f32; 4] {
    if band.rem_euclid(2) == 0 {
        ZEBRA_BLACK
    } else {
        ZEBRA_WHITE
    }
}

fn clip_polygon(
    poly: &[BandVertex],
    inside: impl Fn(BandVertex) -> bool,
    plane: f32,
) -> Vec<BandVertex> {
    let mut out = Vec::with_capacity(poly.len() + 1);
    let Some(&last) = poly.last() else {
        return out;
    };
    let mut prev = last;
    let mut prev_in = inside(prev);
    for &curr in poly {
        let curr_in = inside(curr);
        if curr_in != prev_in {
            out.push(lerp_vertex(prev, curr, plane));
        }
        if curr_in {
            out.push(curr);
        }
        prev = curr;
        prev_in = curr_in;
    }
    out
}

fn lerp_vertex(a: BandVertex, b: BandVertex, plane: f32) -> BandVertex {
    let denom = b.coord - a.coord;
    let t = if denom.abs() > 1e-6 {
        ((plane - a.coord) / denom).clamp(0.0, 1.0)
    } else {
        0.5
    };
    let pos = std::array::from_fn(|i| a.pos[i] + (b.pos[i] - a.pos[i]) * t);
    let norm = a
        .norm
        .zip(b.norm)
        .map(|(na, nb)| std::array::from_fn(|i| na[i] + (nb[i] - na[i]) * t));
    BandVertex {
        pos,
        norm,
        coord: plane,
    }
}

fn emit_fan(
    poly: &[BandVertex],
    color: [f32; 4],
    face_index: Option<usize>,
    out: &mut Vec<ViewportTriangle>,
) {
    let anchor = poly[0];
    for pair in poly[1..].windows(2) {
        let normals = anchor
            .norm
            .zip(pair[0].norm)
            .zip(pair[1].norm)
            .map(|((n0, n1), n2)| [n0, n1, n2]);
        out.push(ViewportTriangle {
            positions: [anchor.pos, pair[0].pos, pair[1].pos],
            normals,
            color,
            face_index,
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn subdivides_face_into_alternating_black_and_white_bands() {
        let mut scene = ViewportScene {
            background: [0.0, 0.0, 1.0],
            triangles: vec![ViewportTriangle {
                positions: [[0.0, 0.0, 0.0], [20.0, 0.0, 0.0], [20.0, 20.0, 0.0]],
                normals: Some([[0.0, 0.0, 1.0]; 3]),
                color: [0.6, 0.6, 0.6, 1.0],
                face_index: Some(0),
            }],
        };
        apply_zebra_bands(&mut scene);
        assert!(scene.triangles.len() >= 4);
        assert!(scene.triangles.iter().any(|t| t.color == ZEBRA_BLACK));
        assert!(scene.triangles.iter().any(|t| t.color == ZEBRA_WHITE));
    }
}
