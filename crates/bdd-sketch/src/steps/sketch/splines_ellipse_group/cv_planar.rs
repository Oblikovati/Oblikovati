// SPDX-License-Identifier: GPL-2.0-only
//! Work with a control-vertex spline of a 2D sketch, for the steps that a 3D sketch has too
//! (#4430). The steps in `sketch3d/spline` call these functions when the sketch is planar.

use super::{
    super::{
        format_text_group::curve_format,
        pick::{self, Target},
    },
    spline_draw::{self},
    spline_polygon,
};
use crate::{steps::expect, world::BddWorld};
pub(crate) use oblikovati_bdd_core::steps::sketch::splines_ellipse_group::cv_planar::{
    POLYGON_ROW, Place, click_curve, close_menu, create_four, curve_is_blue, move_pointer_away,
    only_curve_is_selected, open_menu_beside, polygon_is_shown, polygon_row_is_checked,
    ready_with_polygon, right_click_curve,
};

/// The polygon is away, and the curve stays in the view.
pub(crate) fn only_curve_is_shown(world: &mut BddWorld) {
    spline_polygon::curve_is_shown(world);
    spline_polygon::is_shown(world, false);
}

/// The end of the spline is the only selected object, and the curve has its own color.
pub(super) fn only_end_is_selected(world: &mut BddWorld) {
    let end = spline_draw::endpoint_cm(world);
    expect::selected(world, 1);
    spline_draw::point_is_selected(world, end);
    curve_is_blue(world, false);
    pick::has_selection_color(world, end, true);
}

/// The interior vertex is the only selected object, and the curve has its own color.
pub(super) fn only_vertex_is_selected(world: &mut BddWorld) {
    let vertex = spline_draw::middle_point_cm(world);
    expect::selected(world, 1);
    spline_draw::point_is_selected(world, vertex);
    curve_is_blue(world, false);
}

/// Select the curve, and switch the polygon with the row of its menu.
pub(super) fn switch_polygon(world: &mut BddWorld, target: Place, shown: bool) {
    close_menu(world);
    pick::click(world, Target::At(target));
    expect::selected(world, 1);
    curve_format::open_menu(world, Target::At(target));
    if shown {
        curve_format::row_is_unchecked(world, POLYGON_ROW);
    } else {
        curve_format::row_is_checked(world, POLYGON_ROW);
    }
    curve_format::choose_row(world, POLYGON_ROW);
}
