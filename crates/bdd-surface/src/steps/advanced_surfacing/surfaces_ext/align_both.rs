// SPDX-License-Identifier: GPL-2.0-only
//! Which of the two surfaces Align Surface changes (#4405).

use super::accel_align::{ALIGN, given_two_patches_g0_only, pick_two_patches};
use crate::{
    steps::{
        advanced_surfacing::{
            assertions::live_bodies,
            edit_panel::{self, set_open_choice},
            joints::assert_smooth_seams,
            shared::click_ui_widget,
            tool_picks::{accept, begin, made},
        },
        expect,
        part::panel_scroll::reveal,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

const MODIFIED: &str = "Modify";
const LOCK_TANGENT: &str = "Lock Tangent";
const INTERSECTION: &str = "Intersection";

/// Open the panel of the alignment with the two patches and Continuity G1.
///
/// # Example
/// `preview_tangent_alignment(world);`
pub(crate) fn preview_tangent_alignment(world: &mut BddWorld) {
    preview_alignment(world, "G1");
}

fn preview_alignment(world: &mut BddWorld, continuity: &str) {
    given_two_patches_g0_only(world);
    begin(world, ALIGN);
    pick_two_patches(world);
    set_open_choice(world, "Continuity", continuity);
}

#[given("an Align 2008 preview between two surfaces with Continuity Curvature and Modify Both")]
fn given_preview_that_modifies_both(world: &mut BddWorld) {
    preview_alignment(world, "G2");
    reveal(world, MODIFIED);
    set_open_choice(world, MODIFIED, "Both");
}

#[when("I tick Lock Tangent CV Row")]
fn when_lock_tangent(world: &mut BddWorld) {
    reveal(world, LOCK_TANGENT);
    click_ui_widget(world, LOCK_TANGENT);
    expect::widget_checked(world, &[LOCK_TANGENT], true);
}

#[then("Modify shows First")]
fn then_modify_is_first(world: &mut BddWorld) {
    reveal(world, MODIFIED);
    expect::field_value(world, MODIFIED, "First");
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
