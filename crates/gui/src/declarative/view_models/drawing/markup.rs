// SPDX-License-Identifier: GPL-2.0-only
//! Pre-projected drawing markup presentation structs for ImGui sheet overlays (#4308).

use std::f64::consts::PI;

const CLOUD_SCALLOP_MM: f64 = 6.0;
const CLOUD_SEGMENTS_PER_SCALLOP: usize = 6;

#[derive(Clone, Debug, PartialEq)]
pub struct GuiSurfaceTexturePresentation {
    pub roughness: String,
    pub text_center_mm: [f64; 2],
    pub segments_mm: Vec<[[f64; 2]; 2]>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct GuiDatumFeaturePresentation {
    pub letter: String,
    pub text_center_mm: [f64; 2],
    pub frame_and_stem_mm: [[[f64; 2]; 2]; 5],
    pub triangle_mm: [[f64; 2]; 3],
}

#[derive(Clone, Debug, PartialEq)]
pub struct GuiNotePresentation {
    pub text: String,
    pub anchor_mm: [f64; 2],
    pub leader_segments_mm: Vec<[[f64; 2]; 2]>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct GuiRevisionTagPresentation {
    pub text: String,
    pub text_center_mm: [f64; 2],
    pub segments_mm: [[[f64; 2]; 2]; 3],
}

#[derive(Clone, Debug, PartialEq)]
pub struct GuiRevisionCloudPresentation {
    pub origin_mm: [f64; 2],
    pub size_mm: [f64; 2],
    pub tag: String,
}

impl GuiRevisionCloudPresentation {
    pub fn label_center_mm(&self) -> [f64; 2] {
        [
            self.origin_mm[0] + self.size_mm[0] * 0.5,
            self.origin_mm[1] + self.size_mm[1] + 6.0,
        ]
    }

    pub fn visible_segments(&self, sheet_mm: [f64; 2], mm_per_pixel: f64) -> Vec<[[f64; 2]; 2]> {
        let [x, y] = self.origin_mm;
        let [w, h] = self.size_mm;
        let corners = [[x, y], [x + w, y], [x + w, y + h], [x, y + h]];
        let mut out = Vec::new();
        for idx in 0..4 {
            let axis = idx % 2;
            let dir = if idx < 2 { 1.0 } else { -1.0 };
            let len = self.size_mm[axis];
            let start = corners[idx];
            let end = corners[(idx + 1) % 4];
            let count = (len / CLOUD_SCALLOP_MM).round().max(1.0);
            let step = len / count;
            if step < mm_per_pixel {
                out.push([start, end]);
                continue;
            }
            let proj = |coord: f64| dir * (coord - start[axis]);
            let (a, b) = (proj(0.0), proj(sheet_mm[axis]));
            let lo = (a.min(b) / step).floor().clamp(0.0, count) as usize;
            let hi = (a.max(b) / step).ceil().clamp(0.0, count) as usize;
            let normal = if axis == 0 { -dir } else { dir };
            let sample = |sc: usize, k: usize| {
                let theta = PI * k as f64 / CLOUD_SEGMENTS_PER_SCALLOP as f64;
                let r = 0.5 * step;
                let dist = sc as f64 * step + r * (1.0 - theta.cos());
                let mut pt = start;
                pt[axis] += dir * dist;
                pt[1 - axis] += normal * r * theta.sin();
                pt
            };
            for sc in lo..hi {
                let mut prev = sample(sc, 0);
                for k in 1..=CLOUD_SEGMENTS_PER_SCALLOP {
                    let cur = sample(sc, k);
                    out.push([prev, cur]);
                    prev = cur;
                }
            }
        }
        out
    }
}
