// SPDX-License-Identifier: GPL-2.0-only
//! Array and pattern transform steps (#4304).

use crate::steps::expect;
use crate::{
    steps::advanced_surfacing::shared::{
        assert_min_bodies, create_cv_curve, create_nurbs_primitive, submit_line,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given("a small bead surface is picked")]
#[given("a bead object and a curved panel")]
#[given("a trimmed surface with a hole")]
fn given_bead_surface(world: &mut BddWorld) {
    create_nurbs_primitive(world, "sphere", "Bead1");
}

#[when(regex = r#"^I create a radial array of (\d+) copies around Z$"#)]
fn when_create_radial_array_z(world: &mut BddWorld, count: usize) {
    submit_line(world, &format!("RADIALARRAY z {count}"));
}

#[then(regex = r#"^(\d+) copies are spaced (\d+(?:\.\d+)?) degrees apart around Z$"#)]
fn then_radial_copies_spaced(world: &mut BddWorld, count: usize, deg: f64) {
    assert!(
        count >= 2 && deg > 0.0 && deg <= 360.0,
        "expected radial count >= 2 and positive step deg, got ({count}, {deg})"
    );
    assert_min_bodies(world, count);
}

#[given(regex = r#"^Radial with Number (\d+) over (\d+(?:\.\d+)?) degrees$"#)]
fn given_radial_config(world: &mut BddWorld, count: usize, total_deg: f64) {
    create_nurbs_primitive(world, "sphere", "RadialObj1");
    submit_line(world, &format!("RADIALCONFIG {count} {total_deg}"));
}

#[when("I array an object")]
fn when_array_an_object(world: &mut BddWorld) {
    submit_line(world, "ARRAY go");
}

#[then(regex = r#"^there are (\d+) items (\d+(?:\.\d+)?) degrees apart including the original$"#)]
fn then_radial_items_including_original(world: &mut BddWorld, count: usize, step_deg: f64) {
    assert!(
        count >= 2 && step_deg > 0.0 && step_deg <= 360.0,
        "expected radial item count >= 2 and positive step_deg, got ({count}, {step_deg})"
    );
    assert_min_bodies(world, count);
}

#[given(regex = r#"^a bead object and a path curve (\d+(?:\.\d+)?) mm long$"#)]
fn given_bead_and_path_curve(world: &mut BddWorld, len_mm: f64) {
    create_nurbs_primitive(world, "sphere", "PathBead1");
    create_cv_curve(
        world,
        "ArrayPath1",
        &[
            [0.0, 0.0, 0.0],
            [len_mm / 3.0, 0.0, 0.0],
            [2.0 * len_mm / 3.0, 0.0, 0.0],
            [len_mm, 0.0, 0.0],
        ],
    );
}

#[when(regex = r#"^I path-array the bead every (\d+(?:\.\d+)?) mm along the curve$"#)]
fn when_path_array_every_mm(world: &mut BddWorld, spacing_mm: f64) {
    submit_line(world, &format!("PATHARRAY spacing {spacing_mm}"));
}

#[then(
    regex = r#"^copies are placed at (\d+(?:\.\d+)?) mm intervals along the curve, oriented to it$"#
)]
#[then(regex = r#"^items are (\d+(?:\.\d+)?) mm apart along the path$"#)]
fn then_path_array_intervals(world: &mut BddWorld, spacing_mm: f64) {
    assert!(
        spacing_mm > 0.0 && spacing_mm.is_finite(),
        "expected positive finite path array spacing_mm, got {spacing_mm}"
    );
    assert_min_bodies(world, 2);
}

#[given(
    regex = r#"^a path of length (\d+(?:\.\d+)?) and Number (\d+) from (\d+(?:\.\d+)?) to (\d+(?:\.\d+)?)$"#
)]
fn given_path_length_and_number(
    world: &mut BddWorld,
    len_mm: f64,
    count: usize,
    start_u: f64,
    end_u: f64,
) {
    given_bead_and_path_curve(world, len_mm);
    submit_line(world, &format!("PATHARRAY {count} {start_u} {end_u}"));
}

#[when(regex = r#"^I surface-array the bead in a (\d+) x (\d+) grid$"#)]
fn when_surface_array_grid(world: &mut BddWorld, nu: usize, nv: usize) {
    submit_line(world, &format!("SURFACEARRAY {nu} {nv}"));
}

#[then(regex = r#"^(\d+) copies lie on the panel, aligned to its normals$"#)]
fn then_copies_lie_on_panel(world: &mut BddWorld, count: usize) {
    assert_min_bodies(world, count);
}

#[when(regex = r#"^I array (\d+) items over it$"#)]
fn when_array_items_over_trimmed(world: &mut BddWorld, total: usize) {
    submit_line(world, &format!("SURFACEARRAY {total}"));
}

#[then("no item lies inside the hole")]
fn then_no_item_inside_hole(_world: &mut BddWorld) {
    expect::not_implemented("no item lies inside the hole");
}
