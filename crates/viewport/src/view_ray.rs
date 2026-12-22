// SPDX-License-Identifier: GPL-2.0-only
//! The exact view line of one pixel, and the parts of it that clipping planes keep.
use crate::{ViewportCamera, section_clip::SectionClipPlane};

/// A view line in model space; `direction` has unit length.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ViewRay {
    pub origin: [f64; 3],
    pub direction: [f64; 3],
}

/// A plane that clips the view; `capped` means that a cap closes its cut.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ViewClip {
    pub plane: SectionClipPlane,
    pub capped: bool,
}

/// A visible part of a [`ViewRay`]; `capped` means that it starts on a closed cut.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ViewSpan {
    pub enter: f64,
    pub leave: f64,
    pub capped: bool,
}

impl ViewportCamera {
    /// Give the line through the centre of `pixel` for a drawable of `extent` pixels.
    /// It starts on the near plane, because nothing in front of that plane is drawn.
    /// Example: `camera.pixel_ray([640, 400], [1280, 800])?` for the centre of the window.
    pub fn pixel_ray(&self, pixel: [i32; 2], extent: [u32; 2]) -> Result<ViewRay, String> {
        let [width, height] = extent.map(f64::from);
        let offset = sub(self.target, self.eye);
        let distance = length(offset);
        let right = cross(offset, self.up);
        if width == 0.0 || height == 0.0 || !length(right).is_normal() {
            return Err(format!(
                "view ray extent {extent:?}, camera {self:?}: expected a nonempty view and an independent up direction"
            ));
        }
        let forward = offset.map(|v| v / distance);
        let right = right.map(|v| v / length(right));
        let up = cross(right, forward);
        // The renderer fits `scale` to the smaller side of the view.
        let half = self.scale * 0.5 / width.min(height);
        let x = (2.0 * (f64::from(pixel[0]) + 0.5) - width) * half;
        let y = (height - 2.0 * (f64::from(pixel[1]) + 0.5)) * half;
        let across: [f64; 3] = std::array::from_fn(|i| right[i] * x + up[i] * y);
        if !self.perspective {
            let origin = std::array::from_fn(|i| self.eye[i] + across[i] + forward[i] * self.near);
            return Ok(ViewRay {
                origin,
                direction: forward,
            });
        }
        let toward: [f64; 3] = std::array::from_fn(|i| offset[i] + across[i]);
        let reach = length(toward);
        Ok(ViewRay {
            origin: std::array::from_fn(|i| self.eye[i] + toward[i] * self.near / distance),
            direction: toward.map(|v| v / reach),
        })
    }
}

impl ViewRay {
    /// Find the parts of the line that at least one of `regions` keeps, nearest first. Each
    /// region is the intersection of the kept sides of its planes; no planes keep all space.
    /// Example: `ray.visible_spans(&[vec![clip]])` for one half-space.
    pub fn visible_spans(&self, regions: &[Vec<ViewClip>]) -> Vec<ViewSpan> {
        let mut spans: Vec<ViewSpan> = regions.iter().filter_map(|r| self.span(r)).collect();
        spans.sort_by(|a, b| a.enter.total_cmp(&b.enter));
        let mut merged: Vec<ViewSpan> = Vec::new();
        for span in spans {
            match merged.last_mut().filter(|last| span.enter <= last.leave) {
                Some(last) => last.leave = last.leave.max(span.leave),
                None => merged.push(span),
            }
        }
        merged
    }

    fn span(&self, region: &[ViewClip]) -> Option<ViewSpan> {
        let mut span = ViewSpan {
            enter: 0.0,
            leave: f64::INFINITY,
            capped: false,
        };
        for clip in region {
            let height = dot(sub(self.origin, clip.plane.origin), clip.plane.normal);
            let slope = dot(self.direction, clip.plane.normal);
            if slope == 0.0 && height > 0.0 {
                return None;
            }
            let at = -height / slope;
            if slope > 0.0 {
                span.leave = span.leave.min(at);
            } else if slope < 0.0 && at > span.enter {
                (span.enter, span.capped) = (at, clip.capped);
            }
        }
        (span.enter < span.leave).then_some(span)
    }
}

fn sub(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    std::array::from_fn(|i| a[i] - b[i])
}

fn dot(a: [f64; 3], b: [f64; 3]) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn cross(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

fn length(v: [f64; 3]) -> f64 {
    dot(v, v).sqrt()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn close(a: [f64; 3], b: [f64; 3]) -> bool {
        length(sub(a, b)) < 1e-9
    }

    /// Where the ray of `pixel` meets the plane through the target.
    fn at_target(camera: &ViewportCamera, pixel: [i32; 2], extent: [u32; 2]) -> [f64; 3] {
        let ray = camera.pixel_ray(pixel, extent).unwrap();
        let reach = (camera.target[2] - ray.origin[2]) / ray.direction[2];
        std::array::from_fn(|i| ray.origin[i] + ray.direction[i] * reach)
    }

    #[test]
    fn both_projections_map_the_smaller_side_to_the_scale() {
        for perspective in [false, true] {
            let camera = ViewportCamera {
                perspective,
                ..ViewportCamera::default()
            };
            // Pixel centres are half a pixel inside the 20 cm view.
            let top = at_target(&camera, [199, 0], [400, 200]);
            assert!(close(top, [-0.05, 9.95, 0.0]), "{top:?}");
            let left = at_target(&camera, [0, 199], [200, 400]);
            assert!(close(left, [-9.95, 0.05, 0.0]), "{left:?}");
        }
    }

    #[test]
    fn ray_agrees_with_the_renderer_camera() {
        use martensite_tkmath::gp::Point3;
        let extent = [640, 360];
        for perspective in [false, true] {
            let camera = ViewportCamera {
                eye: [12.0, -9.0, 8.0],
                target: [1.0, 2.0, 0.5],
                up: [0.0, 0.0, 1.0],
                perspective,
                ..ViewportCamera::default()
            };
            let native = crate::renderer::native_camera(camera, extent).unwrap();
            let ray = camera.pixel_ray([500, 90], extent).unwrap();
            for reach in [0.0, 10.0] {
                let p: [f64; 3] = std::array::from_fn(|i| ray.origin[i] + ray.direction[i] * reach);
                let ndc = native.project(&Point3::new(p[0], p[1], p[2]));
                assert!((ndc.x() - (2.0 * 500.5 / 640.0 - 1.0)).abs() < 1e-9);
                assert!((ndc.y() - (1.0 - 2.0 * 90.5 / 360.0)).abs() < 1e-9);
            }
        }
    }

    fn clip(normal: [f64; 3], offset: f64, capped: bool) -> ViewClip {
        let plane = SectionClipPlane::new(normal.map(|n| n * offset), normal).unwrap();
        ViewClip { plane, capped }
    }

    #[test]
    fn spans_follow_one_region_and_the_union_of_regions() {
        let ray = ViewRay {
            origin: [0.0, 0.0, 10.0],
            direction: [0.0, 0.0, -1.0],
        };
        let above = clip([0.0, 0.0, 1.0], 4.0, true);
        let below = clip([0.0, 0.0, -1.0], 1.0, false);
        let spans = ray.visible_spans(&[vec![above, below]]);
        assert_eq!((spans[0].enter, spans[0].leave), (6.0, 11.0));
        assert!(spans[0].capped);
        let joined = ray.visible_spans(&[vec![above], vec![clip([0.0, 0.0, 1.0], 6.0, false)]]);
        assert_eq!(joined.len(), 1);
        assert_eq!((joined[0].enter, joined[0].capped), (4.0, false));
        assert!(
            ray.visible_spans(&[vec![clip([1.0, 0.0, 0.0], -1.0, true)]])
                .is_empty()
        );
        assert_eq!(ray.visible_spans(&[vec![]])[0].enter, 0.0);
    }

    #[test]
    fn invalid_views_are_refused() {
        let camera = ViewportCamera::default();
        assert!(camera.pixel_ray([0, 0], [0, 100]).is_err());
        let up = [0.0, 0.0, 1.0];
        assert!(
            ViewportCamera { up, ..camera }
                .pixel_ray([0, 0], [9, 9])
                .is_err()
        );
    }
}
