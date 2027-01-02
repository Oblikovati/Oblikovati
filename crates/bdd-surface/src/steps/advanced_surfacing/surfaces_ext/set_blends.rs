// SPDX-License-Identifier: GPL-2.0-only
//! Multi-edge blend and profile blend. The application has the multi-edge blend with the name Fill
//! Surface, and it has no profile blend (#4304, review of #4453).

use crate::{
    steps::{
        advanced_surfacing::{
            audit::{collections::add_flat_patch, drawn_panels::area_at},
            edit_panel::{self, set_open_choice},
            geometry_probe::{Point3, nearest_on_surface},
            joints::{assert_smooth_seams, assert_tangent_to_others},
            nav_pick::view_pick::{assert_drawn_picked, drag_places},
            shared::{add_named_feature, click_ui_widget, create_cv_curve},
            surfaces_ext::faces::{assert_faces_meet, face_count},
            tool_picks::{
                accept, assert_nothing_made, assert_value_refused, begin, edge_near, made, pick_at,
                pick_edge_near,
            },
            tool_windows::fill_field,
        },
        drawing::frame_probe::pictures_at,
        expect,
        part::panel_scroll::reveal,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};
use serde_json::json;
use std::f64::consts::TAU;

const FILL: &str = "Surface.FillSurface";
const PROFILE_BLEND: &str = "Profile Blend";
/// The hole of the fixture is a circle with this radius in cm, and each patch is one fifth of it.
const HOLE_CM: f64 = 2.0;
/// Places on the facing edges of S1 and S2, in the fixture and in the patches below.
const FACING: [Point3; 2] = [[10.0, 7.0, 0.0], [12.0, 7.0, 0.0]];

/// A place in the middle of patch `index` of `sides` around the hole, `radius` cm from its centre.
fn around_hole(index: usize, sides: usize, radius: f64) -> Point3 {
    let angle = (index as f64 + 0.5) / sides as f64 * TAU;
    [radius * angle.cos(), radius * angle.sin(), 0.0]
}

#[given("Multi-Edge Blend is active")]
fn given_multi_edge_active(world: &mut BddWorld) {
    begin(world, FILL);
}

/// Fill Surface takes the surface at each edge, thus the click is on the surface beside the edge.
fn pick_around_hole(world: &mut BddWorld, sides: usize) {
    for index in 0..sides {
        pick_at(
            world,
            "Boundary Surfaces",
            around_hole(index, sides, HOLE_CM + 0.8),
        );
    }
}

#[when("I select the five edges around the hole and confirm")]
fn when_select_five_edges(world: &mut BddWorld) {
    pick_around_hole(world, 5);
    accept(world);
}

#[then("the hole is filled by surfaces meeting at a star point")]
fn then_star_point_fill(world: &mut BddWorld) {
    let fill = made(world);
    assert_eq!(face_count(world, &fill), 5, "surfaces in the hole");
    assert_faces_meet(world, &fill, 5);
}

#[then("each outer edge reports the requested edge continuity")]
fn then_outer_edges_are_continuous(world: &mut BddWorld) {
    assert_tangent_to_others(world, &made(world), 5);
}

/// Flat patches around an opening with `sides` sides, and the panel with all of them.
fn preview_fill(world: &mut BddWorld, sides: usize) {
    let corner = |index: usize, radius: f64| {
        let angle = index as f64 / sides as f64 * TAU;
        [radius * angle.cos(), radius * angle.sin(), 0.0]
    };
    for index in 0..sides {
        let row = |radius: f64| {
            let [a, b] = [corner(index, radius), corner(index + 1, radius)];
            let middle: Point3 = std::array::from_fn(|axis| (a[axis] + b[axis]) / 2.0);
            [a, middle, b]
        };
        let args = json!({ "uCurves": [row(HOLE_CM), row(4.5), row(7.0)] });
        add_named_feature(world, "networkSurface", args, &format!("HoleSide{index}"));
    }
    begin(world, FILL);
    pick_around_hole(world, sides);
}

#[given("a multi-edge blend preview")]
fn given_multi_edge_preview(world: &mut BddWorld) {
    preview_fill(world, 5);
}

#[given("a committed multi-edge blend of four surface edges")]
fn given_four_edge_blend(world: &mut BddWorld) {
    preview_fill(world, 4);
    accept(world);
}

#[given("edge 2 has the continuity G0 Position and the other edges have G1 Tangent")]
fn given_second_edge_is_g0(world: &mut BddWorld) {
    let fill = made(world);
    edit_panel::open(world, &fill);
    expect::field_value(world, "Continuity", "G1");
    click_ui_widget(world, "Continuity per Edge");
    reveal(world, "Edge 2 Continuity");
    edit_panel::set_open_choice(world, "Edge 2 Continuity", "G0");
    edit_panel::close_with(world, "OK");
}

#[then("edge 2 shows G0 Position and edges 1, 3 and 4 show G1 Tangent")]
fn then_second_edge_shows_g0(world: &mut BddWorld) {
    reveal(world, "Edge 4 Continuity");
    for (edge, order) in [(1, "G1"), (2, "G0"), (3, "G1"), (4, "G1")] {
        expect::field_value(world, &format!("Edge {edge} Continuity"), order);
    }
}

#[when("I set Seam Continuity to G2 Curvature")]
fn when_seam_continuity_g2(world: &mut BddWorld) {
    set_open_choice(world, "Seam Continuity", "G2");
    accept(world);
}

#[then("the continuity check between internal patches reports curvature continuity")]
fn then_internal_seams_g2(world: &mut BddWorld) {
    assert_smooth_seams(world, &made(world), true);
}

/// The seams start in the middle of the sides. The drag moves one toward the end of its side.
#[when("I set Edge Split Type to User Defined and drag a seam handle along its edge")]
fn when_drag_seam_handle(world: &mut BddWorld) {
    set_open_choice(world, "Edge Split Type", "User Defined");
    let [from, to] = seam_places();
    drag_places(world, from, to);
    accept(world);
}

/// The middle of the first side of the opening, and a place at three quarters of that side.
fn seam_places() -> [Point3; 2] {
    let corner = |angle: f64| [HOLE_CM * angle.cos(), HOLE_CM * angle.sin(), 0.0];
    let [a, b] = [corner(0.0), corner(TAU / 5.0)];
    [0.5, 0.75].map(|part| std::array::from_fn(|i| a[i] + (b[i] - a[i]) * part))
}

#[then("the seam moves and the patches rebuild")]
fn then_seam_moves_rebuilds(world: &mut BddWorld) {
    let fill = made(world);
    let moved = seam_places()[1];
    let seam = edge_near(world, std::array::from_fn(|axis| moved[axis] * 0.6));
    let nearest = [seam[0], seam[8]].map(|end| (end[0] - moved[0]).hypot(end[1] - moved[1]));
    assert!(
        nearest[0].min(nearest[1]) < 0.1,
        "{fill:?}: expected a seam to {moved:?} cm, got {seam:?}"
    );
}

#[when(regex = r"^I enter a Shape Factor of ([0-9.]+)$")]
fn when_enter_shape_factor(world: &mut BddWorld, value: String) {
    fill_field(world, "Shape Factor", &value);
}

#[then("the value is refused because the range is 0.1 to 2.0")]
fn then_shape_factor_refused(world: &mut BddWorld) {
    assert_value_refused(world, &["0.1", "2.0"]);
}

#[given("Profile Blend is active")]
fn given_profile_blend_active(world: &mut BddWorld) {
    begin(world, PROFILE_BLEND);
}

/// Two flat surfaces with a gap of 2 cm, as in the fixture of the first scenario.
fn add_facing_surfaces(world: &mut BddWorld) {
    add_flat_patch(world, "ProfileS1", [0.0, 10.0], [0.0, 10.0]);
    add_flat_patch(world, "ProfileS2", [12.0, 22.0], [0.0, 10.0]);
}

#[given("Profile Blend is collecting boundaries")]
fn given_profile_blend_collects(world: &mut BddWorld) {
    add_facing_surfaces(world);
    begin(world, PROFILE_BLEND);
}

fn pick_sides(world: &mut BddWorld) {
    for (field, near) in ["Side 1", "Side 2"].into_iter().zip(FACING) {
        pick_edge_near(world, field, near);
    }
}

fn pick_sides_and_profile(world: &mut BddWorld, profile: Point3) {
    pick_sides(world);
    click_ui_widget(world, "Accept Boundaries");
    pick_edge_near(world, "Profile Curves", profile);
}

#[when("I select the S1 edge and S2 edge, accept the boundaries, and select profile curve P")]
fn when_select_profile_blend_inputs(world: &mut BddWorld) {
    pick_sides_and_profile(world, [11.0, 5.0, 0.9]);
    accept(world);
}

#[then("the blend's cross-section follows P between the two contact lines")]
fn then_profile_blend_follows_p(world: &mut BddWorld) {
    let profile = edge_near(world, [11.0, 5.0, 0.9]);
    let (gap, _) = nearest_on_surface(world, &made(world), &profile);
    assert!(gap <= 1e-3, "the profile is {gap} cm from the blend");
}

#[when("I have selected the first and second boundary sets")]
fn when_selected_two_boundary_sets(world: &mut BddWorld) {
    pick_sides(world);
}

#[then("the two sets are displayed with distinct highlights and labels")]
fn then_distinct_boundary_labels(world: &mut BddWorld) {
    let areas = FACING.map(|at| area_at(world, at));
    let colours = pictures_at(world, &areas, 8);
    assert_ne!(colours[0], colours[1], "colours of the two sets");
    expect::text_shown(world, &["Side 1", "Side 2"]);
}

#[given("a profile blend that produced more than one output surface")]
fn given_multi_output_profile_blend(world: &mut BddWorld) {
    add_facing_surfaces(world);
    let arch = [
        [10.0, 5.0, 0.0],
        [10.7, 5.0, 1.2],
        [11.3, 5.0, 1.2],
        [12.0, 5.0, 0.0],
    ];
    create_cv_curve(world, "ProfileP", &arch);
    begin(world, PROFILE_BLEND);
    pick_sides_and_profile(world, [11.0, 5.0, 0.9]);
    accept(world);
    let count = face_count(world, &made(world));
    assert!(count > 1, "expected two or more surfaces, got {count}");
}

#[when("I check continuity between consecutive output surfaces")]
fn when_check_consecutive_profile_blend(world: &mut BddWorld) {
    let blend = made(world);
    begin(world, "Surface Continuity");
    // The check must have made no surface, thus the blend stays the one that is measured.
    assert_nothing_made(world);
    assert_smooth_seams(world, &blend, false);
}

#[then("at least tangent continuity is reported and curvature continuity is not guaranteed")]
fn then_at_least_g1_reported(world: &mut BddWorld) {
    expect::text_shown(world, &["G1"]);
}

/// The profile starts on S1, and ends 5 mm above the edge of S2.
#[given("a profile whose end lies farther than ten times the G0 tolerance from the boundary set")]
fn given_profile_end_too_far(world: &mut BddWorld) {
    add_facing_surfaces(world);
    let open = [
        [10.0, 5.0, 0.0],
        [10.7, 5.0, 1.2],
        [11.3, 5.0, 1.2],
        FAR_END,
    ];
    create_cv_curve(world, "FarProfile", &open);
}

const FAR_END: Point3 = [12.0, 5.0, 0.5];

#[when("I build the profile blend")]
fn when_build_profile_blend_fail(world: &mut BddWorld) {
    begin(world, PROFILE_BLEND);
    pick_sides_and_profile(world, [11.0, 5.0, 0.95]);
    click_ui_widget(world, "OK");
}

#[then("the build fails and the offending profile end is highlighted")]
fn then_profile_end_fails_highlighted(world: &mut BddWorld) {
    assert_nothing_made(world);
    assert_drawn_picked(world, FAR_END, true);
}
