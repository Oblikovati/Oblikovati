// SPDX-License-Identifier: GPL-2.0-only
//! 2D Class-A sketch paint canvas layer, brush/airbrush/eraser raster operations,
//! editable text annotations, and 2D layer transforms (M49 P4, #4259, #4261).

use serde::{Deserialize, Serialize};
use std::ops::RangeInclusive;

/// An editable text annotation placed on a 2D sketch canvas layer.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CanvasTextItem {
    pub text: String,
    pub position: [f64; 2],
    pub font: String,
    pub color_rgba: [f32; 4],
    pub style: String,
    pub editable: bool,
}

/// 2D affine transform applied to a sketch canvas layer.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LayerTransform2D {
    pub translate_x: f64,
    pub translate_y: f64,
    pub rotate_deg: f64,
    pub scale_x: f64,
    pub scale_y: f64,
}

impl Default for LayerTransform2D {
    fn default() -> Self {
        Self {
            translate_x: 0.0,
            translate_y: 0.0,
            rotate_deg: 0.0,
            scale_x: 1.0,
            scale_y: 1.0,
        }
    }
}

impl LayerTransform2D {
    /// Return `true` when the transform equals the identity transform within `tol`.
    pub fn is_identity(&self, tol: f64) -> bool {
        self.translate_x.abs() < tol
            && self.translate_y.abs() < tol
            && self.rotate_deg.abs() < tol
            && (self.scale_x - 1.0).abs() < tol
            && (self.scale_y - 1.0).abs() < tol
    }
}

/// RGBA raster pixel buffer representing an active 2D sketch canvas layer with
/// paint strokes, text annotations, and a 2D layer transform.
#[derive(Clone, Debug, PartialEq)]
pub struct SketchCanvasLayer {
    pub width: usize,
    pub height: usize,
    pub pixels: Vec<[f32; 4]>,
    pub has_image: bool,
    pub transform: LayerTransform2D,
    pub text_items: Vec<CanvasTextItem>,
    pub strokes: Vec<Vec<[f64; 2]>>,
}

impl SketchCanvasLayer {
    /// Allocate a fully transparent `width × height` sketch canvas layer.
    pub fn new_transparent(width: usize, height: usize) -> Self {
        Self {
            width,
            height,
            pixels: vec![[0.0, 0.0, 0.0, 0.0]; width * height],
            has_image: false,
            transform: LayerTransform2D::default(),
            text_items: Vec::new(),
            strokes: Vec::new(),
        }
    }

    /// Read the RGBA pixel at `(x, y)`.
    pub fn pixel(&self, x: usize, y: usize) -> [f32; 4] {
        self.pixels[y * self.width + x]
    }

    /// Porter-Duff source-over alpha composite of `color` onto pixel `(x, y)`.
    pub fn blend_over(&mut self, x: usize, y: usize, color: [f32; 4]) {
        if x >= self.width || y >= self.height {
            return;
        }
        let dst = self.pixels[y * self.width + x];
        let sa = color[3].clamp(0.0, 1.0);
        let da = dst[3].clamp(0.0, 1.0);
        let out_a = sa + da * (1.0 - sa);
        if out_a <= 1e-6 {
            self.pixels[y * self.width + x] = [0.0; 4];
            return;
        }
        let mut out = [0.0; 4];
        for c in 0..3 {
            out[c] = (color[c] * sa + dst[c] * da * (1.0 - sa)) / out_a;
        }
        out[3] = out_a;
        self.pixels[y * self.width + x] = out;
    }

    /// Reduce alpha at `(x, y)` by `strength` in `[0, 1]`, clearing to transparent when <= 1e-6.
    pub fn erase_pixel(&mut self, x: usize, y: usize, strength: f32) {
        if x >= self.width || y >= self.height {
            return;
        }
        let dst = &mut self.pixels[y * self.width + x];
        let remain = (1.0 - strength.clamp(0.0, 1.0)).clamp(0.0, 1.0);
        dst[3] *= remain;
        if dst[3] <= 1e-6 {
            *dst = [0.0, 0.0, 0.0, 0.0];
        }
    }

    /// Stamp a soft radial airbrush dab centered at `(cx, cy)` with `radius` and `max_alpha`.
    pub fn stamp_soft_dab(
        &mut self,
        cx: usize,
        cy: usize,
        radius: f32,
        rgb: [f32; 3],
        max_alpha: f32,
    ) {
        let r_ceil = radius.ceil() as isize;
        for dy in -r_ceil..=r_ceil {
            for dx in -r_ceil..=r_ceil {
                let x = cx as isize + dx;
                let y = cy as isize + dy;
                if x < 0 || y < 0 || x >= self.width as isize || y >= self.height as isize {
                    continue;
                }
                let dist = ((dx * dx + dy * dy) as f32).sqrt();
                if dist <= radius {
                    let falloff = (1.0 - dist / radius).powf(1.5);
                    self.blend_over(
                        x as usize,
                        y as usize,
                        [rgb[0], rgb[1], rgb[2], max_alpha * falloff],
                    );
                }
            }
        }
    }

    /// Paint a horizontal solid brush stroke of `radius` with a 1-pixel antialiased edge.
    /// Returns `(stroke_width_px, antialiased_edge_px)`.
    pub fn paint_antialiased_brush_stroke(
        &mut self,
        x_range: RangeInclusive<usize>,
        cy: usize,
        radius: usize,
        rgb: [f32; 3],
    ) -> (usize, usize) {
        let cy_i = cy as isize;
        let r_i = radius as isize;
        for x in x_range {
            for dy in -r_i..=r_i {
                let y = cy_i + dy;
                if y < 0 || y >= self.height as isize {
                    continue;
                }
                let dist = dy.unsigned_abs();
                if dist < radius {
                    self.blend_over(x, y as usize, [rgb[0], rgb[1], rgb[2], 1.0]);
                } else if dist == radius {
                    self.blend_over(x, y as usize, [rgb[0], rgb[1], rgb[2], 0.5]);
                }
            }
        }
        (radius * 2, 1)
    }

    /// Paint a horizontal 1px stroke constrained to constant `y` and record it in `strokes`.
    pub fn paint_horizontal_stroke(
        &mut self,
        x_range: RangeInclusive<usize>,
        y: usize,
        color: [f32; 4],
    ) {
        let mut pts = Vec::new();
        for x in x_range {
            self.blend_over(x, y, color);
            pts.push([x as f64, y as f64]);
        }
        self.strokes.push(pts);
    }

    /// Paint a vertical 1px stroke constrained to constant `x` and record it in `strokes`.
    pub fn paint_vertical_stroke(
        &mut self,
        x: usize,
        y_range: RangeInclusive<usize>,
        color: [f32; 4],
    ) {
        let mut pts = Vec::new();
        for y in y_range {
            self.blend_over(x, y, color);
            pts.push([x as f64, y as f64]);
        }
        self.strokes.push(pts);
    }

    /// Erase a rectangular pixel region with `strength` (`1.0` = hard eraser, `< 1.0` = soft eraser).
    pub fn erase_rect(
        &mut self,
        x_range: RangeInclusive<usize>,
        y_range: RangeInclusive<usize>,
        strength: f32,
    ) {
        for x in x_range {
            for y in y_range.clone() {
                self.erase_pixel(x, y, strength);
            }
        }
    }

    /// Add a non-empty editable text item to the canvas layer.
    pub fn add_text(&mut self, item: CanvasTextItem) -> bool {
        if item.text.trim().is_empty() {
            return false;
        }
        self.text_items.push(item);
        true
    }

    /// Reset this layer's 2D transform back to identity.
    pub fn reset_transform(&mut self) {
        self.transform = LayerTransform2D::default();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn airbrush_builds_up_with_soft_falloff() {
        let mut canvas = SketchCanvasLayer::new_transparent(64, 64);
        canvas.stamp_soft_dab(32, 32, 12.0, [0.1, 0.1, 0.1], 0.25);
        let a1 = canvas.pixel(32, 32)[3];
        canvas.stamp_soft_dab(32, 32, 12.0, [0.1, 0.1, 0.1], 0.25);
        let a2 = canvas.pixel(32, 32)[3];
        assert!(a2 > a1);
        assert!(canvas.pixel(42, 32)[3] > 0.0 && canvas.pixel(42, 32)[3] < a2);
    }

    #[test]
    fn hard_and_soft_eraser_modify_alpha() {
        let mut canvas = SketchCanvasLayer::new_transparent(64, 64);
        let (w, edge) = canvas.paint_antialiased_brush_stroke(10..=50, 32, 8, [0.2, 0.2, 0.2]);
        assert_eq!((w, edge), (16, 1));
        assert!((canvas.pixel(30, 32)[3] - 1.0).abs() < 1e-6);
        assert!((canvas.pixel(30, 40)[3] - 0.5).abs() < 1e-6);

        canvas.erase_rect(20..=25, 28..=36, 0.35);
        let faded = canvas.pixel(22, 32)[3];
        assert!(faded > 0.5 && faded < 0.7);

        canvas.erase_rect(30..=35, 28..=36, 1.0);
        assert_eq!(canvas.pixel(32, 32), [0.0, 0.0, 0.0, 0.0]);
    }

    #[test]
    fn text_and_transform_reset() {
        let mut canvas = SketchCanvasLayer::new_transparent(32, 32);
        assert!(!canvas.add_text(CanvasTextItem {
            text: "   ".into(),
            position: [5.0, 5.0],
            font: "Sans".into(),
            color_rgba: [0.0, 0.0, 0.0, 1.0],
            style: "Bold".into(),
            editable: true,
        }));
        assert!(canvas.add_text(CanvasTextItem {
            text: "Rev A".into(),
            position: [5.0, 5.0],
            font: "Sans".into(),
            color_rgba: [0.0, 0.0, 0.0, 1.0],
            style: "Bold".into(),
            editable: true,
        }));
        canvas.transform.translate_x = 12.0;
        canvas.transform.rotate_deg = 45.0;
        assert!(!canvas.transform.is_identity(1e-9));
        canvas.reset_transform();
        assert!(canvas.transform.is_identity(1e-9));
    }
}
