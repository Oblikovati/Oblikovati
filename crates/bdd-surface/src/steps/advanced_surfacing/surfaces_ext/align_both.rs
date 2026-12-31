// SPDX-License-Identifier: GPL-2.0-only
//! Align Surface when it changes the two surfaces (#4405).

use super::accel_align::{ALIGN, given_two_patches_g0_only, pick_two_patches};
use crate::{
    steps::{
        advanced_surfacing::{
            assertions::live_bodies,
            edit_panel::{self, set_open_choice},
            joints::assert_smooth_seams,
            tool_picks::{accept, begin, made},
        },
        expect,
        part::panel_scroll::reveal,
    },
    world::BddWorld,
};

const MODIFIED: &str = "Surfaces to Modify";
const INTERSECTION: &str = "Intersection";

/// Open the panel of the alignment with the two patches and Continuity G1.
///
/// # Example
/// `preview_tangent_alignment(world);`
pub(crate) fn preview_tangent_alignment(world: &mut BddWorld) {
    given_two_patches_g0_only(world);
    begin(world, ALIGN);
    pick_two_patches(world);
    set_open_choice(world, "Continuity", "G1");
}

/// Change the two surfaces, and accept the open panel.
///
/// # Example
/// `modify_both(world, "Free");`
pub(crate) fn modify_both(world: &mut BddWorld, intersection: &str) {
    for (field, option) in [(MODIFIED, "Both"), (INTERSECTION, intersection)] {
        reveal(world, field);
        set_open_choice(world, field, option);
    }
    accept(world);
}

/// The alignment has the two surfaces, they are tangent, and its edit panel has the choices.
///
/// # Example
/// `assert_both_modified(world, "Free");`
pub(crate) fn assert_both_modified(world: &mut BddWorld, intersection: &str) {
    let aligned = made(world);
    let bodies = live_bodies(world).into_iter();
    let names: Vec<String> = bodies.map(|body| body.feature_name).collect();
    assert_eq!(names, [aligned.clone(), aligned.clone()]);
    assert_smooth_seams(world, &aligned, false);
    edit_panel::open(world, &aligned);
    for (field, option) in [(MODIFIED, "Both"), (INTERSECTION, intersection)] {
        reveal(world, field);
        expect::field_value(world, field, option);
    }
    edit_panel::close_with(world, "Cancel");
}
