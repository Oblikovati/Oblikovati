// SPDX-License-Identifier: GPL-2.0-only
//! Win32-compatible 0..240 HLS <-> 0..255 RGB conversions for the shared Color dialog.

pub(crate) const HLS_MAX: i32 = 240;
pub(crate) const HUE_MAX: i32 = 239;
pub(crate) const RGB_MAX: i32 = 255;

const LIGHT: i32 = 216;
const DARK: i32 = 24;
const GRAY_SATURATION: i32 = 24;
/// The end of each color on the circle of hues, from red.
const HUE_NAMES: [(i32, &str); 8] = [
    (12, "Red"),
    (28, "Orange"),
    (46, "Yellow"),
    (106, "Green"),
    (130, "Cyan"),
    (172, "Blue"),
    (196, "Purple"),
    (228, "Magenta"),
];

/// The usual name of a color, for a reader that cannot see it.
pub(crate) fn color_name(rgb: [u8; 3]) -> &'static str {
    let [hue, saturation, luminance] = hsl_of_rgb(rgb);
    if luminance <= DARK {
        return "Black";
    }
    if saturation <= GRAY_SATURATION {
        return if luminance >= LIGHT { "White" } else { "Gray" };
    }
    let named = HUE_NAMES.iter().find(|(end, _)| hue < *end);
    named.map_or("Red", |(_, name)| name)
}

/// Convert sRGB `[0..=255; 3]` to `[Hue (0..=239), Saturation (0..=240), Luminance (0..=240)]`.
pub(crate) fn hsl_of_rgb([red, green, blue]: [u8; 3]) -> [i32; 3] {
    let rgb = [i32::from(red), i32::from(green), i32::from(blue)];
    let (cmax, cmin) = (
        rgb[0].max(rgb[1]).max(rgb[2]),
        rgb[0].min(rgb[1]).min(rgb[2]),
    );
    let (sum, delta) = (cmax + cmin, cmax - cmin);
    let lum = (sum * HLS_MAX + RGB_MAX) / (2 * RGB_MAX);
    if delta == 0 {
        return [0, 0, lum];
    }
    let sat = compute_saturation(lum, sum, delta);
    let hue = compute_hue(rgb, cmax, delta);
    [
        hue.clamp(0, HUE_MAX),
        sat.clamp(0, HLS_MAX),
        lum.clamp(0, HLS_MAX),
    ]
}

fn compute_saturation(lum: i32, sum: i32, delta: i32) -> i32 {
    if lum <= HLS_MAX / 2 {
        (delta * HLS_MAX + sum / 2) / sum
    } else {
        let denom = 2 * RGB_MAX - sum;
        (delta * HLS_MAX + denom / 2) / denom
    }
}

fn compute_hue([r, g, b]: [i32; 3], cmax: i32, delta: i32) -> i32 {
    let sixth = HLS_MAX / 6;
    let d = |c| ((cmax - c) * sixth + delta / 2) / delta;
    let (rd, gd, bd) = (d(r), d(g), d(b));
    let hue = if r == cmax {
        bd - gd
    } else if g == cmax {
        (HLS_MAX / 3) + rd - bd
    } else {
        ((2 * HLS_MAX) / 3) + gd - rd
    };
    hue.rem_euclid(HLS_MAX)
}

/// Convert `[Hue (0..=239), Saturation (0..=240), Luminance (0..=240)]` to sRGB `[0..=255; 3]`.
pub(crate) fn rgb_of_hsl([hue, saturation, luminance]: [i32; 3]) -> [u8; 3] {
    let h = hue.rem_euclid(HLS_MAX);
    let (s, l) = (saturation.clamp(0, HLS_MAX), luminance.clamp(0, HLS_MAX));
    if s == 0 {
        let gray = scale_hls(l);
        return [gray, gray, gray];
    }
    let m2 = hsl_magic2(l, s);
    let m1 = 2 * l - m2;
    let ch = |off| scale_hls(hue_to_rgb(m1, m2, h + off));
    [ch(HLS_MAX / 3), ch(0), ch(-HLS_MAX / 3)]
}

fn hsl_magic2(l: i32, s: i32) -> i32 {
    if l <= HLS_MAX / 2 {
        (l * (HLS_MAX + s) + HLS_MAX / 2) / HLS_MAX
    } else {
        l + s - ((l * s + HLS_MAX / 2) / HLS_MAX)
    }
}

fn scale_hls(value: i32) -> u8 {
    ((value * RGB_MAX + HLS_MAX / 2) / HLS_MAX).clamp(0, RGB_MAX) as u8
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
    fn a_color_has_the_name_of_its_hue() {
        for (color, name) in [
            ([0, 128, 255], "Blue"),
            ([0, 0, 255], "Blue"),
            ([148, 87, 235], "Purple"),
            ([255, 0, 0], "Red"),
            ([255, 0, 20], "Red"),
            ([0, 255, 64], "Green"),
            ([255, 255, 255], "White"),
            ([128, 128, 128], "Gray"),
            ([0, 0, 0], "Black"),
        ] {
            assert_eq!(color_name(color), name, "{color:?}");
        }
    }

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
