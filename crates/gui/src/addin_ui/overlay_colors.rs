// SPDX-License-Identifier: GPL-2.0-only
//! The colors of the semantic 3D overlay roles, for the dark and the light theme (#4261).

use oblikovati_api::types::{
    OVERLAY_ROLE_DOMAIN, OVERLAY_ROLE_LOAD, OVERLAY_ROLE_STOCK, OVERLAY_ROLE_SUPPORT,
    OVERLAY_ROLE_TOOLPATH_FEED, OVERLAY_ROLE_TOOLPATH_LEAD, OVERLAY_ROLE_TOOLPATH_RAPID,
    OVERLAY_ROLE_TOOLPATH_RETRACT, OverlayColorRole, THEME_LIGHT, ThemeKind,
};

/// Resolve the calibrated Dark or Light RGBA color for a semantic 3D `OverlayColorRole`.
/// Example: `let rgba = overlay_role_rgba(&OVERLAY_ROLE_SUPPORT, THEME_DARK)?;`.
pub fn overlay_role_rgba(role: &OverlayColorRole, theme_kind: ThemeKind) -> Option<[f32; 4]> {
    let light = theme_kind == THEME_LIGHT;
    let rgb = if *role == OVERLAY_ROLE_SUPPORT {
        if light {
            [0x0d, 0x94, 0x88]
        } else {
            [0x14, 0xb8, 0xa6]
        }
    } else if *role == OVERLAY_ROLE_LOAD {
        if light {
            [0xe1, 0x1d, 0x48]
        } else {
            [0xf4, 0x3f, 0x5e]
        }
    } else if *role == OVERLAY_ROLE_DOMAIN || *role == OVERLAY_ROLE_TOOLPATH_RETRACT {
        if light {
            [0xd9, 0x77, 0x06]
        } else {
            [0xf5, 0x9e, 0x0b]
        }
    } else if *role == OVERLAY_ROLE_TOOLPATH_FEED {
        if light {
            [0x16, 0xa3, 0x4a]
        } else {
            [0x22, 0xc5, 0x5e]
        }
    } else if *role == OVERLAY_ROLE_TOOLPATH_LEAD {
        if light {
            [0x02, 0x84, 0xc7]
        } else {
            [0x38, 0xbd, 0xf8]
        }
    } else if *role == OVERLAY_ROLE_TOOLPATH_RAPID {
        if light {
            [0x63, 0x6b, 0x7e]
        } else {
            [0x7c, 0x84, 0x96]
        }
    } else if *role == OVERLAY_ROLE_STOCK {
        if light {
            [0xc8, 0xd0, 0xdc]
        } else {
            [0xb4, 0xbc, 0xc8]
        }
    } else {
        return None;
    };
    Some([
        rgb[0] as f32 / 255.0,
        rgb[1] as f32 / 255.0,
        rgb[2] as f32 / 255.0,
        1.0,
    ])
}
