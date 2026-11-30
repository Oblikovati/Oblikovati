// SPDX-License-Identifier: GPL-2.0-only
//! Browser device pixel ratio normalization and logical/physical display metrics.

use oblikovati_viewport::{WebResizeEvent, translate_web_resize};

/// Physical backing store size, logical CSS display size, and backing scale for a browser canvas.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WebDisplayMetrics {
    pub physical_extent: [u32; 2],
    pub logical_size: [f32; 2],
    pub backing_scale: f32,
}

/// Normalize a browser `window.devicePixelRatio`, falling back to `1.0` when non-finite or `<= 0`.
/// Example: `assert_eq!(normalize_device_pixel_ratio(1.5), 1.5);`.
pub fn normalize_device_pixel_ratio(device_pixel_ratio: f64) -> f64 {
    if device_pixel_ratio.is_finite() && device_pixel_ratio > 0.0 {
        device_pixel_ratio
    } else {
        1.0
    }
}

/// Compute physical backing store dimensions, backing scale, and logical display size from CSS size and DPR.
/// Example: `let metrics = compute_display_metrics(1440.0, 900.0, 1.5)?;`.
pub fn compute_display_metrics(
    css_width: f64,
    css_height: f64,
    device_pixel_ratio: f64,
) -> Result<WebDisplayMetrics, String> {
    let dpr = normalize_device_pixel_ratio(device_pixel_ratio);
    let physical_extent = translate_web_resize(WebResizeEvent {
        css_width,
        css_height,
        device_pixel_ratio: dpr,
    })?;
    let backing_scale = dpr as f32;
    let logical_size = [
        physical_extent[0] as f32 / backing_scale,
        physical_extent[1] as f32 / backing_scale,
    ];
    Ok(WebDisplayMetrics {
        physical_extent,
        logical_size,
        backing_scale,
    })
}

#[cfg(test)]
mod tests {
    use super::{compute_display_metrics, normalize_device_pixel_ratio};
    use oblikovati_viewport::{
        ViewportButton, ViewportEvent, ViewportInput, WebModifiers, WebPointerEvent,
        WebPointerKind, WebWheelEvent, translate_web_pointer, translate_web_wheel,
    };

    #[test]
    fn computes_metrics_and_pointer_mapping_at_1_5x_and_2x_dpr() {
        let metrics_15 = compute_display_metrics(1440.0, 900.0, 1.5).unwrap();
        assert_eq!(metrics_15.physical_extent, [2160, 1350]);
        assert_eq!(metrics_15.backing_scale, 1.5);
        assert_eq!(metrics_15.logical_size, [1440.0, 900.0]);

        let down_15 = translate_web_pointer(
            WebPointerEvent {
                kind: WebPointerKind::Down,
                css_x: 100.0,
                css_y: 230.0,
                button: 0,
                modifiers: WebModifiers::default(),
            },
            f64::from(metrics_15.backing_scale),
        )
        .unwrap();
        assert_eq!(
            down_15,
            ViewportEvent::Input(ViewportInput::Button {
                button: ViewportButton::Left,
                pressed: true,
                position: [150, 345],
                modifiers: Default::default(),
            })
        );
        // Dividing physical pointer by backing_scale recovers exact logical ImGui coordinates.
        assert_eq!(150.0 / metrics_15.backing_scale, 100.0);
        assert_eq!(345.0 / metrics_15.backing_scale, 230.0);

        let metrics_20 = compute_display_metrics(1280.0, 720.0, 2.0).unwrap();
        assert_eq!(metrics_20.physical_extent, [2560, 1440]);
        assert_eq!(metrics_20.backing_scale, 2.0);
        assert_eq!(metrics_20.logical_size, [1280.0, 720.0]);

        let wheel_20 = translate_web_wheel(
            WebWheelEvent {
                css_x: 64.5,
                css_y: 32.0,
                delta_y: -120.0,
                delta_mode: 0,
            },
            f64::from(metrics_20.backing_scale),
        )
        .unwrap();
        assert_eq!(
            wheel_20,
            ViewportEvent::Input(ViewportInput::Wheel {
                notches: 1,
                position: [129, 64],
            })
        );
        assert_eq!(129.0 / metrics_20.backing_scale, 64.5);
        assert_eq!(64.0 / metrics_20.backing_scale, 32.0);
    }

    #[test]
    fn invalid_and_zero_dpr_fall_back_to_one() {
        for invalid in [0.0, -1.5, f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
            assert_eq!(normalize_device_pixel_ratio(invalid), 1.0);
            let metrics = compute_display_metrics(1440.0, 900.0, invalid).unwrap();
            assert_eq!(metrics.physical_extent, [1440, 900]);
            assert_eq!(metrics.backing_scale, 1.0);
            assert_eq!(metrics.logical_size, [1440.0, 900.0]);

            let moved = translate_web_pointer(
                WebPointerEvent {
                    kind: WebPointerKind::Move,
                    css_x: 80.0,
                    css_y: 45.0,
                    button: 0,
                    modifiers: WebModifiers::default(),
                },
                invalid,
            )
            .unwrap();
            assert_eq!(
                moved,
                ViewportEvent::Input(ViewportInput::Motion {
                    position: [80, 45],
                    modifiers: Default::default(),
                })
            );
        }
    }
}
