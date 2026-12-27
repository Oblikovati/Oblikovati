// SPDX-License-Identifier: GPL-2.0-only
use super::gamma::GAMMA_BITS;
use oblikovati_api::types::Color3;
pub(super) fn linear_hex_color(hex: &str) -> Result<Color3, String> {
    let body = hex.strip_prefix('#').unwrap_or_default();
    if !matches!(body.len(), 6 | 8) || !body.bytes().all(|value| value.is_ascii_hexdigit()) {
        return Err(format!(
            "legacy color {hex:?}: expected #RRGGBB or #RRGGBBAA"
        ));
    }
    Ok(Color3 {
        r: hex_channel(hex, &body[0..2])?,
        g: hex_channel(hex, &body[2..4])?,
        b: hex_channel(hex, &body[4..6])?,
    })
}

fn hex_channel(hex: &str, pair: &str) -> Result<f32, String> {
    u8::from_str_radix(pair, 16)
        .map(|channel| f32::from_bits(GAMMA_BITS[channel as usize]))
        .map_err(|cause| {
            format!("legacy color {hex:?}: expected hexadecimal byte channels: {cause}")
        })
}
/// The linear light of one byte of a display color.
pub(crate) fn linear_channel(byte: u8) -> f32 {
    f32::from_bits(GAMMA_BITS[usize::from(byte)])
}
/// The byte of a display color whose linear light is nearest to `light`.
pub(crate) fn display_channel(light: f32) -> u8 {
    let above = GAMMA_BITS.partition_point(|bits| f32::from_bits(*bits) < light);
    let above = above.min(GAMMA_BITS.len() - 1);
    let below = above.saturating_sub(1);
    let distance = |index: usize| (f32::from_bits(GAMMA_BITS[index]) - light).abs();
    let nearest = if distance(below) < distance(above) {
        below
    } else {
        above
    };
    nearest as u8
}
pub(super) fn emission_split(color: Color3) -> (f32, Color3) {
    let luminance = color.r.max(color.g).max(color.b);
    if luminance <= 0. {
        return (0., Color3::default());
    }
    (
        luminance,
        Color3 {
            r: color.r / luminance,
            g: color.g / luminance,
            b: color.b / luminance,
        },
    )
}
