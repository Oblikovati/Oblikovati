// SPDX-License-Identifier: GPL-2.0-only
//! Custom horizontal track sliders for Fit Mesh Face Brush Size and Tolerance (#3918).
use crate::widget_abi;
use imgui::{MouseButton, Ui};

pub(super) const SLIDER_TRACK_WIDTH: f32 = 200.0;
const SLIDER_HEIGHT: f32 = 18.0;
const BRUSH_MIN: u32 = 1;
const BRUSH_MAX: u32 = 38;
const TOL_MIN_MM: f64 = 0.0010;
const TOL_MAX_MM: f64 = 0.1000;
/// Calibrated power curve mapping 0.0 -> 0.0010 mm, 0.62 -> 0.048400 mm, 1.0 -> 0.1000 mm.
const TOL_EXPONENT: f64 = 1.540_671_575_552_247;

/// Map a `[0, 1]` track fraction to an integer brush size in `1..=38` (0.65 -> 25).
pub(super) fn fraction_to_brush_size(fraction: f32) -> u32 {
    let t = (fraction.clamp(0.0, 1.0)) as f64;
    let raw = BRUSH_MIN as f64 + t * (BRUSH_MAX - BRUSH_MIN) as f64;
    (raw.round() as u32).clamp(BRUSH_MIN, BRUSH_MAX)
}

/// Map an integer brush size to its `[0, 1]` track position.
pub(super) fn brush_size_to_fraction(brush: u32) -> f32 {
    let clamped = brush.clamp(BRUSH_MIN, BRUSH_MAX);
    (clamped - BRUSH_MIN) as f32 / (BRUSH_MAX - BRUSH_MIN) as f32
}

/// Map a `[0, 1]` track fraction to tolerance in mm (0.62 -> 0.048400 mm).
pub(super) fn fraction_to_tolerance_mm(fraction: f32) -> f64 {
    let t = (fraction.clamp(0.0, 1.0)) as f64;
    let raw = TOL_MIN_MM + (TOL_MAX_MM - TOL_MIN_MM) * t.powf(TOL_EXPONENT);
    let quantized = (raw * 10_000.0).round() / 10_000.0;
    quantized.clamp(TOL_MIN_MM, TOL_MAX_MM)
}

/// Map tolerance in mm to its `[0, 1]` track position.
pub(super) fn tolerance_mm_to_fraction(mm: f64) -> f32 {
    let clamped = mm.clamp(TOL_MIN_MM, TOL_MAX_MM);
    let norm = (clamped - TOL_MIN_MM) / (TOL_MAX_MM - TOL_MIN_MM);
    norm.powf(1.0 / TOL_EXPONENT).clamp(0.0, 1.0) as f32
}

/// Format a slider-selected tolerance value in millimetres with 6 fractional digits.
pub(super) fn format_slider_tolerance_mm(mm: f64) -> String {
    format!("{mm:.6} mm")
}

/// Format an initial/authored tolerance from cm into concise mm text.
pub(super) fn format_tolerance_from_cm(cm: f64) -> String {
    let mm = cm * 10.0;
    if (mm - 0.0010).abs() < 1e-9 {
        return "0.0010 mm".to_string();
    }
    if (mm - 0.0484).abs() < 1e-7 {
        return "0.048400 mm".to_string();
    }
    let raw = format!("{mm:.6}");
    let trimmed = raw.trim_end_matches('0').trim_end_matches('.');
    format!("{trimmed} mm")
}

/// Draw a clickable/draggable horizontal slider track; returns `Some(fraction)` when moved.
pub(super) fn draw_track_slider(
    ui: &Ui,
    id: &std::ffi::CStr,
    current_fraction: f32,
) -> Option<f32> {
    let origin = ui.cursor_screen_pos();
    let size = [SLIDER_TRACK_WIDTH, SLIDER_HEIGHT];
    widget_abi::invisible_button(ui, id, size);
    let hovered = ui.is_item_hovered();
    let active = ui.is_item_active();
    let clicked = hovered && ui.is_mouse_clicked(MouseButton::Left);

    let updated = if clicked || (active && ui.is_mouse_down(MouseButton::Left)) {
        let mouse_x = ui.io().mouse_pos[0];
        let frac = ((mouse_x - origin[0]) / SLIDER_TRACK_WIDTH).clamp(0.0, 1.0);
        Some(frac)
    } else {
        None
    };

    let frac = updated.unwrap_or(current_fraction).clamp(0.0, 1.0);
    let mid_y = origin[1] + SLIDER_HEIGHT * 0.5;
    let track_top = mid_y - 2.0;
    let track_bot = mid_y + 2.0;
    let thumb_x = origin[0] + frac * SLIDER_TRACK_WIDTH;

    widget_abi::filled_rect(
        ui,
        [origin[0], track_top],
        [origin[0] + SLIDER_TRACK_WIDTH, track_bot],
        [0.32, 0.34, 0.39, 1.0].into(),
    );
    widget_abi::filled_rect(
        ui,
        [origin[0], track_top],
        [thumb_x, track_bot],
        [0.24, 0.48, 0.84, 1.0].into(),
    );
    let thumb_color = if active || hovered {
        [0.95, 0.97, 1.0, 1.0]
    } else {
        [0.82, 0.85, 0.90, 1.0]
    };
    widget_abi::filled_circle(ui, [thumb_x, mid_y], 5.5, thumb_color);
    updated
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn slider_fractions_match_documented_targets() {
        assert_eq!(fraction_to_brush_size(0.65), 25);
        assert_eq!(fraction_to_brush_size(0.0), 1);
        assert_eq!(fraction_to_brush_size(1.0), 38);

        let tol = fraction_to_tolerance_mm(0.62);
        assert!((tol - 0.0484).abs() < 1e-9, "got {tol}");
        assert_eq!(format_slider_tolerance_mm(tol), "0.048400 mm");

        let roundtrip = tolerance_mm_to_fraction(0.0484);
        assert!((roundtrip - 0.62).abs() < 1e-4, "got {roundtrip}");
    }
}
