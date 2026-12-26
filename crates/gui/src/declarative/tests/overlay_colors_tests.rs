// SPDX-License-Identifier: GPL-2.0-only
//! Each semantic role has its own color in both themes (#4261).

use crate::overlay_role_rgba;
use oblikovati_api::types::*;

fn bytes(role: &OverlayColorRole, theme: ThemeKind) -> [u8; 3] {
    let [r, g, b, a] = overlay_role_rgba(role, theme).expect("a role with a color");
    assert_eq!(a, 1.);
    [r, g, b].map(|part| (part * 255.).round() as u8)
}

#[test]
fn each_role_has_the_calibrated_color_of_the_theme() {
    let expected = [
        (OVERLAY_ROLE_SUPPORT, [0x14, 0xb8, 0xa6], [0x0d, 0x94, 0x88]),
        (OVERLAY_ROLE_LOAD, [0xf4, 0x3f, 0x5e], [0xe1, 0x1d, 0x48]),
        (OVERLAY_ROLE_DOMAIN, [0xf5, 0x9e, 0x0b], [0xd9, 0x77, 0x06]),
        (
            OVERLAY_ROLE_TOOLPATH_RETRACT,
            [0xf5, 0x9e, 0x0b],
            [0xd9, 0x77, 0x06],
        ),
        (
            OVERLAY_ROLE_TOOLPATH_FEED,
            [0x22, 0xc5, 0x5e],
            [0x16, 0xa3, 0x4a],
        ),
        (
            OVERLAY_ROLE_TOOLPATH_LEAD,
            [0x38, 0xbd, 0xf8],
            [0x02, 0x84, 0xc7],
        ),
        (
            OVERLAY_ROLE_TOOLPATH_RAPID,
            [0x7c, 0x84, 0x96],
            [0x63, 0x6b, 0x7e],
        ),
        (OVERLAY_ROLE_STOCK, [0xb4, 0xbc, 0xc8], [0xc8, 0xd0, 0xdc]),
    ];
    for (role, dark, light) in expected {
        assert_eq!(bytes(&role, THEME_DARK), dark, "{role:?}");
        assert_eq!(bytes(&role, THEME_LIGHT), light, "{role:?}");
    }
}
