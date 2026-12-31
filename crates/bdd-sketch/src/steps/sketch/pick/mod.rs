// SPDX-License-Identifier: GPL-2.0-only
//! Real pointer input on the curves of the active sketch (#4401).
//!
//! A step that says "clicks the line" must move the pointer to the line. These functions find
//! the place from the entities, the sketch plane, and the camera. A step fails if the sketch
//! does not have the thing that the step names.

pub(crate) use oblikovati_bdd_core::steps::sketch::pick::{
    Target, clear_place, click, hidden_by_menu_on, hover, locate, pixel_at, pixels_at, places_on,
    right_click, rounded, screen_sketch,
};
mod beside_menu;
mod chooser;
mod framing;
mod glyph;
mod ink;
mod seed;
pub(crate) use oblikovati_bdd_core::steps::sketch::pick::shapes;
mod tint;

pub(super) use beside_menu::{look_beside_its_menu, look_past_open_menu};
pub(super) use chooser::{candidate_count, click_chooser_area, cue_is_shown};
pub(crate) use chooser::{
    choose_candidate, choose_row, chooser_closed, chooser_lists, chooser_open,
};
pub(super) use framing::{
    from_view, look_above_menu, look_at_area, look_at_curves, look_at_curves_by, look_at_scale,
    look_at_sketch, look_beside_menu, look_closer, look_far_above_menu, to_view,
};
pub(super) use glyph::{
    click_former_lower_glyph, click_glyph, click_other_horizontal_glyph, click_other_top_glyph,
    click_same_glyph, hide_glyph, right_click_clearest_glyph, right_click_glyph,
    right_click_glyph_near,
};
pub(super) use ink::{
    has_selection_color, newest_point_is_cross, pixel_has_selection_color, pixel_is_green,
    pixel_is_selected, point_is_cross, target_has_selection_color, target_is_green,
};
pub(super) use seed::{
    DRAWN_TOP, dimension_top_side, draw_rectangle, seed_circle, seed_crossed_rectangle,
    seed_dimensioned_arc, seed_dimensioned_arc_at, seed_level_ellipse, seed_rectangle,
    seed_separate_line,
};
pub(super) use shapes::Side;
pub(super) use tint::{has_selection_tint, note_background};

use crate::world::BddWorld;

/// The places on the screen of the four sides of the rectangle, in the order of [`Side`]: the height
/// of a level side, and the distance from the left for an upright side.
///
/// # Example
/// `pick::sides_on_screen(world)[Side::Top as usize]`
pub(super) fn sides_on_screen(world: &BddWorld) -> [f64; 4] {
    let shapes = screen_sketch(world).0;
    let place = |side: Side, axis: usize| {
        let edge = shapes.edge(side);
        edge.unwrap_or_else(|cause| panic!("side {side:?}: {cause}"))[axis]
    };
    [
        (Side::Top, 1),
        (Side::Left, 0),
        (Side::Right, 0),
        (Side::Bottom, 1),
    ]
    .map(|(side, axis)| place(side, axis))
}

/// # Example
/// `pick::double_click(world, Target::DimensionText)`
pub(super) fn double_click(world: &mut BddWorld, target: Target) {
    let at = locate(world, target);
    world
        .double_click_at(at)
        .expect("double-click on the sketch");
}

/// Click two different empty places, such as the ends of a new line.
///
/// # Example
/// `pick::click_two_places(world)`
pub(super) fn click_two_places(world: &mut BddWorld) {
    let (shapes, view) = screen_sketch(world);
    let first = shapes.empty_place(view.window(), &[]);
    let second = shapes.empty_place(view.window(), &[first]);
    for place in [first, second] {
        world.click_at(rounded(place)).expect("click on the sketch");
    }
}
