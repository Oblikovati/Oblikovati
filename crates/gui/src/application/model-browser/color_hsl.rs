// SPDX-License-Identifier: GPL-2.0-only
//! Win32-compatible 0..240 HLS <-> 0..255 RGB conversions for the shared Color dialog.

pub(crate) const HLS_MAX: i32 = 240;
pub(crate) const HUE_MAX: i32 = 239;
pub(crate) const RGB_MAX: i32 = 255;

/// Convert sRGB `[0..=255; 3]` to `[Hue (0..=239), Saturation (0..=240), Luminance (0..=240)]`.
pub(crate) fn hsl_of_rgb([red, green, blue]: [u8; 3]) -> [i32; 3] {
    let (r, g, b) = (i32::from(red), i32::from(green), i32::from(blue));
    let cmax = r.max(g).max(b);
    let cmin = r.min(g).min(b);
    let sum = cmax + cmin;
    let delta = cmax - cmin;
    let lum = (sum * HLS_MAX + RGB_MAX) / (2 * RGB_MAX);
    if delta == 0 {
        return [0, 0, lum];
    }
    let sat = if lum <= HLS_MAX / 2 {
        (delta * HLS_MAX + sum / 2) / sum
    } else {
        let denom = 2 * RGB_MAX - sum;
        (delta * HLS_MAX + denom / 2) / denom
    };
    let sixth = HLS_MAX / 6;
    let rdelta = ((cmax - r) * sixth + delta / 2) / delta;
    let gdelta = ((cmax - g) * sixth + delta / 2) / delta;
    let bdelta = ((cmax - b) * sixth + delta / 2) / delta;
    let mut hue = if r == cmax {
        bdelta - gdelta
    } else if g == cmax {
        (HLS_MAX / 3) + rdelta - bdelta
    } else {
        ((2 * HLS_MAX) / 3) + gdelta - rdelta
    };
    if hue < 0 {
        hue += HLS_MAX;
    }
    if hue >= HLS_MAX {
        hue -= HLS_MAX;
    }
    [
        hue.clamp(0, HUE_MAX),
        sat.clamp(0, HLS_MAX),
        lum.clamp(0, HLS_MAX),
    ]
}

/// Convert `[Hue (0..=239), Saturation (0..=240), Luminance (0..=240)]` to sRGB `[0..=255; 3]`.
pub(crate) fn rgb_of_hsl([hue, saturation, luminance]: [i32; 3]) -> [u8; 3] {
    let h = hue.rem_euclid(HLS_MAX);
    let s = saturation.clamp(0, HLS_MAX);
    let l = luminance.clamp(0, HLS_MAX);
    if s == 0 {
        let gray = ((l * RGB_MAX + HLS_MAX / 2) / HLS_MAX).clamp(0, RGB_MAX) as u8;
        return [gray, gray, gray];
    }
    let magic2 = if l <= HLS_MAX / 2 {
        (l * (HLS_MAX + s) + HLS_MAX / 2) / HLS_MAX
    } else {
        l + s - ((l * s + HLS_MAX / 2) / HLS_MAX)
    };
    let magic1 = 2 * l - magic2;
    let r = (hue_to_rgb(magic1, magic2, h + HLS_MAX / 3) * RGB_MAX + HLS_MAX / 2) / HLS_MAX;
    let g = (hue_to_rgb(magic1, magic2, h) * RGB_MAX + HLS_MAX / 2) / HLS_MAX;
    let b = (hue_to_rgb(magic1, magic2, h - HLS_MAX / 3) * RGB_MAX + HLS_MAX / 2) / HLS_MAX;
    [
        r.clamp(0, RGB_MAX) as u8,
        g.clamp(0, RGB_MAX) as u8,
        b.clamp(0, RGB_MAX) as u8,
    ]
}

fn hue_to_rgb(n1: i32, n2: i32, mut hue: i32) -> i32 {
    if hue < 0 {
        hue += HLS_MAX;
    }
    if hue > HLS_MAX {
        hue -= HLS_MAX;
    }
    if hue < HLS_MAX / 6 {
        n1 + (((n2 - n1) * hue + HLS_MAX / 12) / (HLS_MAX / 6))
    } else if hue < HLS_MAX / 2 {
        n2
    } else if hue < (HLS_MAX * 2) / 3 {
        n1 + (((n2 - n1) * ((HLS_MAX * 2) / 3 - hue) + HLS_MAX / 12) / (HLS_MAX / 6))
    } else {
        n1
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn win32_hsl_matches_primaries_and_scenario_reference_colors() {
        assert_eq!(hsl_of_rgb([255, 0, 0]), [0, 240, 120]);
        assert_eq!(hsl_of_rgb([0, 255, 0]), [80, 240, 120]);
        assert_eq!(hsl_of_rgb([0, 0, 255]), [160, 240, 120]);
        assert_eq!(hsl_of_rgb([128, 128, 128]), [0, 0, 120]);
        assert_eq!(rgb_of_hsl([43, 174, 123]), [207, 221, 40]);
        assert_eq!(hsl_of_rgb([12, 234, 56]), [88, 217, 116]);
        assert_eq!(rgb_of_hsl([0, 217, 116]), [235, 12, 12]);
        for color in [
            [0, 0, 0],
            [255, 0, 0],
            [0, 255, 0],
            [0, 0, 255],
            [255, 255, 0],
            [255, 255, 255],
        ] {
            assert_eq!(rgb_of_hsl(hsl_of_rgb(color)), color);
        }
    }
}
