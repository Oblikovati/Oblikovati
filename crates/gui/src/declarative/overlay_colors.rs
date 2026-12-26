// SPDX-License-Identifier: GPL-2.0-only
//! The colors of the semantic 3D overlay roles, for the dark and the light theme (#4261).

use oblikovati_api::types::{
    OVERLAY_ROLE_DOMAIN, OVERLAY_ROLE_LOAD, OVERLAY_ROLE_STOCK, OVERLAY_ROLE_SUPPORT,
    OVERLAY_ROLE_TOOLPATH_FEED, OVERLAY_ROLE_TOOLPATH_LEAD, OVERLAY_ROLE_TOOLPATH_RAPID,
    OVERLAY_ROLE_TOOLPATH_RETRACT, OverlayColorRole, THEME_LIGHT, ThemeKind,
};

struct RoleColor {
    role: OverlayColorRole,
    dark: [u8; 3],
    light: [u8; 3],
}

const fn color(role: OverlayColorRole, dark: u32, light: u32) -> RoleColor {
    let [_, r, g, b] = dark.to_be_bytes();
    let dark = [r, g, b];
    let [_, r, g, b] = light.to_be_bytes();
    let light = [r, g, b];
    RoleColor { role, dark, light }
}

const COLORS: [RoleColor; 8] = [
    color(OVERLAY_ROLE_SUPPORT, 0x14b8a6, 0x0d9488),
    color(OVERLAY_ROLE_LOAD, 0xf43f5e, 0xe11d48),
    color(OVERLAY_ROLE_DOMAIN, 0xf59e0b, 0xd97706),
    color(OVERLAY_ROLE_TOOLPATH_RETRACT, 0xf59e0b, 0xd97706),
    color(OVERLAY_ROLE_TOOLPATH_FEED, 0x22c55e, 0x16a34a),
    color(OVERLAY_ROLE_TOOLPATH_LEAD, 0x38bdf8, 0x0284c7),
    color(OVERLAY_ROLE_TOOLPATH_RAPID, 0x7c8496, 0x636b7e),
    color(OVERLAY_ROLE_STOCK, 0xb4bcc8, 0xc8d0dc),
];

/// Resolve the calibrated Dark or Light RGBA color for a semantic 3D `OverlayColorRole`.
/// Example: `let rgba = overlay_role_rgba(&OVERLAY_ROLE_SUPPORT, THEME_DARK)?;`.
pub fn overlay_role_rgba(role: &OverlayColorRole, theme_kind: ThemeKind) -> Option<[f32; 4]> {
    let found = COLORS.into_iter().find(|it| it.role == *role)?;
    let rgb = match theme_kind == THEME_LIGHT {
        true => found.light,
        false => found.dark,
    };
    let [r, g, b] = rgb.map(|part| f32::from(part) / 255.);
    Some([r, g, b, 1.])
}
