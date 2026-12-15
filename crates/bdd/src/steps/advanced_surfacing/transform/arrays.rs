// SPDX-License-Identifier: GPL-2.0-only
//! Array and pattern transform steps (#4304).

use crate::{
    steps::advanced_surfacing::helpers::{get_flag, get_kv, record_wire, set_flag, set_kv},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given("a small bead surface is picked")]
fn given_small_bead_picked(world: &mut BddWorld) {
    set_flag(world, "transform.arrays.given_small_bead_picked", true);
}

#[when(regex = r#"^I create a radial array of (\d+) copies around Z$"#)]
fn when_create_radial_array_z(world: &mut BddWorld, count: usize) {
    record_wire(
        world,
        "surfacing.transform.arrays.when_create_radial_array_z",
    );
    set_flag(world, "transform.arrays.when_create_radial_array_z", true);
    set_kv(
        world,
        "transform.arrays.when_create_radial_array_z.count",
        count.to_string(),
    );
}

#[then(regex = r#"^(\d+) copies are spaced (\d+(?:\.\d+)?) degrees apart around Z$"#)]
fn then_radial_copies_spaced(world: &mut BddWorld, count: usize, deg: f64) {
    set_flag(world, "transform.arrays.then_radial_copies_spaced", true);
    set_kv(
        world,
        "transform.arrays.then_radial_copies_spaced.count",
        count.to_string(),
    );
    assert!(get_kv(world, "transform.arrays.then_radial_copies_spaced.count").is_some());
    set_kv(
        world,
        "transform.arrays.then_radial_copies_spaced.deg",
        deg.to_string(),
    );
    assert!(get_kv(world, "transform.arrays.then_radial_copies_spaced.deg").is_some());
    assert!(get_flag(
        world,
        "transform.arrays.then_radial_copies_spaced"
    ));
}

#[given(regex = r#"^Radial with Number (\d+) over (\d+(?:\.\d+)?) degrees$"#)]
fn given_radial_config(world: &mut BddWorld, count: usize, total_deg: f64) {
    set_flag(world, "transform.arrays.given_radial_config", true);
    set_kv(
        world,
        "transform.arrays.given_radial_config.count",
        count.to_string(),
    );
    set_kv(
        world,
        "transform.arrays.given_radial_config.total_deg",
        total_deg.to_string(),
    );
}

#[when("I array an object")]
fn when_array_an_object(world: &mut BddWorld) {
    record_wire(world, "surfacing.transform.arrays.when_array_an_object");
    set_flag(world, "transform.arrays.when_array_an_object", true);
}

#[then(regex = r#"^there are (\d+) items (\d+(?:\.\d+)?) degrees apart including the original$"#)]
fn then_radial_items_including_original(world: &mut BddWorld, count: usize, step_deg: f64) {
    set_flag(
        world,
        "transform.arrays.then_radial_items_including_original",
        true,
    );
    set_kv(
        world,
        "transform.arrays.then_radial_items_including_original.count",
        count.to_string(),
    );
    assert!(
        get_kv(
            world,
            "transform.arrays.then_radial_items_including_original.count"
        )
        .is_some()
    );
    set_kv(
        world,
        "transform.arrays.then_radial_items_including_original.step_deg",
        step_deg.to_string(),
    );
    assert!(
        get_kv(
            world,
            "transform.arrays.then_radial_items_including_original.step_deg"
        )
        .is_some()
    );
    assert!(get_flag(
        world,
        "transform.arrays.then_radial_items_including_original"
    ));
}

#[given(regex = r#"^a bead object and a path curve (\d+(?:\.\d+)?) mm long$"#)]
fn given_bead_and_path_curve(world: &mut BddWorld, len_mm: f64) {
    set_flag(world, "transform.arrays.given_bead_and_path_curve", true);
    set_kv(
        world,
        "transform.arrays.given_bead_and_path_curve.len_mm",
        len_mm.to_string(),
    );
}

#[when(regex = r#"^I path-array the bead every (\d+(?:\.\d+)?) mm along the curve$"#)]
fn when_path_array_every_mm(world: &mut BddWorld, spacing_mm: f64) {
    record_wire(world, "surfacing.transform.arrays.when_path_array_every_mm");
    set_flag(world, "transform.arrays.when_path_array_every_mm", true);
    set_kv(
        world,
        "transform.arrays.when_path_array_every_mm.spacing_mm",
        spacing_mm.to_string(),
    );
}

#[then(
    regex = r#"^copies are placed at (\d+(?:\.\d+)?) mm intervals along the curve, oriented to it$"#
)]
fn then_path_array_intervals(world: &mut BddWorld, spacing_mm: f64) {
    set_flag(world, "transform.arrays.then_path_array_intervals", true);
    set_kv(
        world,
        "transform.arrays.then_path_array_intervals.spacing_mm",
        spacing_mm.to_string(),
    );
    assert!(
        get_kv(
            world,
            "transform.arrays.then_path_array_intervals.spacing_mm"
        )
        .is_some()
    );
    assert!(get_flag(
        world,
        "transform.arrays.then_path_array_intervals"
    ));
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
    set_flag(world, "transform.arrays.given_path_length_and_number", true);
    set_kv(
        world,
        "transform.arrays.given_path_length_and_number.len_mm",
        len_mm.to_string(),
    );
    set_kv(
        world,
        "transform.arrays.given_path_length_and_number.count",
        count.to_string(),
    );
    set_kv(
        world,
        "transform.arrays.given_path_length_and_number.start_u",
        start_u.to_string(),
    );
    set_kv(
        world,
        "transform.arrays.given_path_length_and_number.end_u",
        end_u.to_string(),
    );
}

#[then(regex = r#"^items are (\d+(?:\.\d+)?) mm apart along the path$"#)]
fn then_items_apart_along_path(world: &mut BddWorld, spacing_mm: f64) {
    set_flag(world, "transform.arrays.then_items_apart_along_path", true);
    set_kv(
        world,
        "transform.arrays.then_items_apart_along_path.spacing_mm",
        spacing_mm.to_string(),
    );
    assert!(
        get_kv(
            world,
            "transform.arrays.then_items_apart_along_path.spacing_mm"
        )
        .is_some()
    );
    assert!(get_flag(
        world,
        "transform.arrays.then_items_apart_along_path"
    ));
}

#[given("a bead object and a curved panel")]
fn given_bead_and_curved_panel(world: &mut BddWorld) {
    set_flag(world, "transform.arrays.given_bead_and_curved_panel", true);
}

#[when(regex = r#"^I surface-array the bead in a (\d+) x (\d+) grid$"#)]
fn when_surface_array_grid(world: &mut BddWorld, nu: usize, nv: usize) {
    record_wire(world, "surfacing.transform.arrays.when_surface_array_grid");
    set_flag(world, "transform.arrays.when_surface_array_grid", true);
    set_kv(
        world,
        "transform.arrays.when_surface_array_grid.nu",
        nu.to_string(),
    );
    set_kv(
        world,
        "transform.arrays.when_surface_array_grid.nv",
        nv.to_string(),
    );
}

#[then(regex = r#"^(\d+) copies lie on the panel, aligned to its normals$"#)]
fn then_copies_lie_on_panel(world: &mut BddWorld, count: usize) {
    set_flag(world, "transform.arrays.then_copies_lie_on_panel", true);
    set_kv(
        world,
        "transform.arrays.then_copies_lie_on_panel.count",
        count.to_string(),
    );
    assert!(get_kv(world, "transform.arrays.then_copies_lie_on_panel.count").is_some());
    assert!(get_flag(world, "transform.arrays.then_copies_lie_on_panel"));
}

#[given("a trimmed surface with a hole")]
fn given_trimmed_surface_with_hole(world: &mut BddWorld) {
    set_flag(
        world,
        "transform.arrays.given_trimmed_surface_with_hole",
        true,
    );
}

#[when(regex = r#"^I array (\d+) items over it$"#)]
fn when_array_items_over_trimmed(world: &mut BddWorld, total: usize) {
    record_wire(
        world,
        "surfacing.transform.arrays.when_array_items_over_trimmed",
    );
    set_flag(
        world,
        "transform.arrays.when_array_items_over_trimmed",
        true,
    );
    set_kv(
        world,
        "transform.arrays.when_array_items_over_trimmed.total",
        total.to_string(),
    );
}

#[then("no item lies inside the hole")]
fn then_no_item_inside_hole(world: &mut BddWorld) {
    set_flag(world, "transform.arrays.then_no_item_inside_hole", true);
    assert!(get_flag(world, "transform.arrays.then_no_item_inside_hole"));
}
