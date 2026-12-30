// SPDX-License-Identifier: GPL-2.0-only
//! The icons of the options of a choice field.

use imgui::{StyleColor, Ui};

/// A box of an icon in shares of its side: left, top, right, bottom, and if it is filled.
type IconBox = ([f32; 4], bool);
type Icon = &'static [IconBox];

const fn body(place: [f32; 4]) -> IconBox {
    (place, true)
}

const fn outline(place: [f32; 4]) -> IconBox {
    (place, false)
}

/// A filled box in the middle, with this half of its width.
const fn level(half_width: f32, top: f32, bottom: f32) -> IconBox {
    body([0.5 - half_width, top, 0.5 + half_width, bottom])
}

/// The sketch plane is the line in the middle of a direction icon; material is filled.
const PLANE: IconBox = level(0.45, 0.47, 0.53);
const FIRST: [f32; 4] = [0.05, 0.05, 0.65, 0.65];
const SECOND: [f32; 4] = [0.35, 0.35, 0.95, 0.95];

const JOIN: Icon = &[body(FIRST), body(SECOND)];
const CUT: Icon = &[body(FIRST), outline(SECOND)];
const INTERSECT: Icon = &[outline(FIRST), body([0.35, 0.35, 0.65, 0.65])];
const NEW_SOLID: Icon = &[
    body([0.05, 0.05, 0.45, 0.45]),
    body([0.55, 0.55, 0.95, 0.95]),
];
const DEFAULT: Icon = &[PLANE, level(0.2, 0.05, 0.5)];
const FLIPPED: Icon = &[PLANE, level(0.2, 0.5, 0.95)];
const SYMMETRIC: Icon = &[PLANE, level(0.2, 0.2, 0.8)];
const ASYMMETRIC: Icon = &[PLANE, level(0.2, 0.05, 0.7)];

// A section that turns with its path, and one that stays parallel to the first one.
const FOLLOW_PATH: Icon = &[
    body([0.05, 0.75, 0.35, 0.85]),
    body([0.4, 0.4, 0.55, 0.6]),
    body([0.8, 0.05, 0.9, 0.35]),
];
const FIXED: Icon = &[
    body([0.05, 0.75, 0.35, 0.85]),
    body([0.35, 0.45, 0.65, 0.55]),
    body([0.65, 0.15, 0.95, 0.25]),
];
// A path below, and the rail beside it that turns the section.
const GUIDE: Icon = &[
    body([0.05, 0.85, 0.95, 0.95]),
    body([0.05, 0.35, 0.35, 0.45]),
    body([0.35, 0.2, 0.65, 0.3]),
    body([0.65, 0.05, 0.95, 0.15]),
    outline([0.4, 0.45, 0.6, 0.75]),
];

// A hole, seen from the side.
const BORE: Icon = &[level(0.12, 0.05, 0.95)];
const CLEARANCE: Icon = &[outline([0.25, 0.05, 0.75, 0.95]), level(0.1, 0.05, 0.95)];
const TAPPED: Icon = &[
    level(0.12, 0.05, 0.95),
    level(0.25, 0.2, 0.27),
    level(0.25, 0.45, 0.52),
    level(0.25, 0.7, 0.77),
];
const TAPER_TAPPED: Icon = &[
    level(0.34, 0.05, 0.3),
    level(0.25, 0.3, 0.6),
    level(0.16, 0.6, 0.95),
];
const COUNTERBORE: Icon = &[level(0.4, 0.05, 0.35), level(0.12, 0.35, 0.95)];
const SPOTFACE: Icon = &[level(0.45, 0.05, 0.13), level(0.12, 0.13, 0.95)];
const COUNTERSINK: Icon = &[
    level(0.4, 0.05, 0.15),
    level(0.3, 0.15, 0.25),
    level(0.2, 0.25, 0.35),
    level(0.12, 0.35, 0.95),
];
const DRILL_POINT: Icon = &[
    level(0.12, 0.05, 0.75),
    level(0.08, 0.75, 0.85),
    level(0.04, 0.85, 0.95),
];

// The size circle and the shape in it, and the shape around the size circle.
const INSCRIBED: Icon = &[
    outline([0.05, 0.05, 0.95, 0.95]),
    body([0.25, 0.25, 0.75, 0.75]),
];
const CIRCUMSCRIBED: Icon = &[
    body([0.05, 0.05, 0.95, 0.2]),
    body([0.05, 0.8, 0.95, 0.95]),
    body([0.05, 0.05, 0.2, 0.95]),
    body([0.8, 0.05, 0.95, 0.95]),
    outline([0.3, 0.3, 0.7, 0.7]),
];

/// The icon of an option. An option without one makes the complete row a row of texts.
pub(super) fn icon(option: &str) -> Option<Icon> {
    Some(match option {
        "Join" => JOIN,
        "Cut" => CUT,
        "Intersect" => INTERSECT,
        "New Solid" => NEW_SOLID,
        "Default" => DEFAULT,
        "Flipped" => FLIPPED,
        "Symmetric" => SYMMETRIC,
        "Asymmetric" => ASYMMETRIC,
        "Follow Path" => FOLLOW_PATH,
        "Fixed" => FIXED,
        "Guide" => GUIDE,
        "Inscribed" => INSCRIBED,
        "Circumscribed" => CIRCUMSCRIBED,
        _ => return hole_icon(option),
    })
}

fn hole_icon(option: &str) -> Option<Icon> {
    Some(match option {
        "Simple" | "None" | "Flat" => BORE,
        "Clearance" => CLEARANCE,
        "Tapped" => TAPPED,
        "Taper Tapped" => TAPER_TAPPED,
        "Counterbore" => COUNTERBORE,
        "Spotface" => SPOTFACE,
        "Countersink" => COUNTERSINK,
        "Angle" => DRILL_POINT,
        _ => return None,
    })
}

pub(super) fn draw_icon(ui: &Ui, boxes: &[IconBox]) {
    let side = ui.frame_height();
    let [x, y] = ui.cursor_screen_pos();
    ui.dummy([side; 2]);
    ui.same_line_with_spacing(0., ui.clone_style().item_inner_spacing[0]);
    let ink = ui.style_color(StyleColor::Text);
    let list = ui.get_window_draw_list();
    for &([left, top, right, bottom], is_filled) in boxes {
        let corner = |across: f32, down: f32| [x + side * across, y + side * down];
        let shape = list.add_rect(corner(left, top), corner(right, bottom), ink);
        shape.filled(is_filled).build();
    }
}

#[cfg(test)]
#[path = "icons_tests.rs"]
mod tests;
