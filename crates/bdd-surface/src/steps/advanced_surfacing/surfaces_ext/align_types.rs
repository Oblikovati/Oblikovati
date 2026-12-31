// SPDX-License-Identifier: GPL-2.0-only
//! The alignment types Directional and Colinear of Align Surface (#4405).

use super::{
    accel_align::{ALIGN, given_two_patches_g0_only},
    align_both::preview_tangent_alignment,
    surface_edit::{cvs_of, face_spline},
};
use crate::{
    steps::{
        advanced_surfacing::{
            assertions::assert_feature_healthy,
            audit::reopened_surfaces::reopen_and_edit,
            edit_panel::{self, set_open_choice},
            eval::align::PICKS,
            geometry_probe::{Point3, distance, dot, feature_body, minus},
            shared::click_ui_widget,
            tool_picks::{accept, begin, made, pick_at},
        },
        expect,
        part::panel_scroll::reveal,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

const TYPE: &str = "Alignment Type";
const VECTOR: &str = "Vector Options";
/// Largest distance in cm between two places that are the same.
const SAME_CM: f64 = 1e-6; // tol:display
/// The choices of the alignment that a reopened document must have.
const KEPT: [(&str, &str); 3] = [
    ("Modify", "Second"),
    ("Continuity", "G2"),
    (TYPE, "Colinear"),
];

fn choose(world: &mut BddWorld, field: &str, option: &str) {
    reveal(world, field);
    set_open_choice(world, field, option);
}

#[given("an Align 2008 preview between two surfaces with Alignment Type Directional")]
fn given_directional_preview(world: &mut BddWorld) {
    preview_tangent_alignment(world);
    choose(world, TYPE, "Directional");
}

#[when(regex = "^I choose the vector option (X|Z|View)$")]
fn when_choose_vector(world: &mut BddWorld, option: String) {
    choose(world, VECTOR, &option);
}

#[then(
    regex = "^the alignment definition records Alignment Type Directional with the vector option (X|Z)$"
)]
fn then_vector_is_recorded(world: &mut BddWorld, option: String) {
    accept(world);
    let aligned = made(world);
    assert_feature_healthy(world, &aligned);
    let axis = if option == "X" { 0 } else { 2 };
    assert_tangent_row_along(world, &aligned, axis);
    edit_panel::open(world, &aligned);
    for (field, value) in [(TYPE, "Directional"), (VECTOR, option.as_str())] {
        reveal(world, field);
        expect::field_value(world, field, value);
    }
    edit_panel::close_with(world, "Cancel");
}

/// From each CV at the shared edge (x = 10 cm, z = 0) a second CV must be along the axis. Before the
/// alignment the moved surface goes up at an angle, thus it has no such CV.
fn assert_tangent_row_along(world: &BddWorld, name: &str, axis: usize) {
    let body = feature_body(world, name);
    let face = body.face_keys.unwrap_or_default().remove(0);
    let cvs = cvs_of(face_spline(world, &body.key, &face));
    let edge: Vec<_> = cvs.iter().filter(|cv| is_at_edge(cv)).collect();
    assert!(edge.len() >= 2, "{name}: no CVs at the edge in {cvs:?}");
    for start in edge {
        let is_along = |cv: &Point3| is_along(minus(*cv, *start), axis);
        assert!(
            cvs.iter().any(is_along),
            "{name}: expected a CV along axis {axis} from {start:?}, got {cvs:?}"
        );
    }
}

fn is_at_edge(cv: &Point3) -> bool {
    distance(*cv, [10.0, cv[1], 0.0]) < SAME_CM
}

/// True for a step along the axis, away from the start.
fn is_along(step: Point3, axis: usize) -> bool {
    let length = dot(step, step).sqrt();
    step[axis] > SAME_CM && (length - step[axis]).abs() < SAME_CM * length
}

/// The second pick is the inclined surface, because the flat one has too few rows for a locked row
/// and a curvature.
#[given(
    "an accepted Align 2008 feature with Modify Second, Continuity Curvature, Alignment Type Colinear and Lock Position CV Row ticked"
)]
fn given_colinear_alignment(world: &mut BddWorld) {
    given_two_patches_g0_only(world);
    begin(world, ALIGN);
    pick_at(world, PICKS, [5.0, 5.0, 0.0]);
    pick_at(world, PICKS, [15.0, 5.0, 2.5]);
    for (field, side) in [("First Edge", "UMax"), ("Second Edge", "UMin")] {
        choose(world, field, side);
    }
    for (field, option) in KEPT {
        choose(world, field, option);
    }
    reveal(world, "Lock Position");
    click_ui_widget(world, "Lock Position");
    accept(world);
    let aligned = made(world);
    assert_feature_healthy(world, &aligned);
    // The flat reference goes along X, and so do the lines through its CVs.
    assert_tangent_row_along(world, &aligned, 0);
}

#[when("I save the document, reopen it and choose Edit Feature on the alignment")]
fn when_reopen_and_edit_alignment(world: &mut BddWorld) {
    reopen_and_edit(world, "Align");
}

#[then("Modify, Continuity, Alignment Type and Lock Position CV Row show the values I set")]
fn then_alignment_is_kept(world: &mut BddWorld) {
    for (field, option) in KEPT {
        reveal(world, field);
        expect::field_value(world, field, option);
    }
    reveal(world, "Lock Position");
    expect::widget_checked(world, &["Lock Position"], true);
}

#[cfg(test)]
mod tests {
    use super::is_along;

    #[test]
    fn a_step_along_an_axis_goes_away_from_the_start() {
        assert!(is_along([2.0, 0.0, 0.0], 0));
        assert!(!is_along([-2.0, 0.0, 0.0], 0));
        assert!(!is_along([2.0, 0.0, 1.0], 0));
        assert!(!is_along([0.0; 3], 0));
    }
}
