// SPDX-License-Identifier: GPL-2.0-only
//! An expression in the panel of Skin drives the height of its crown (#4405).

use super::section_sketches::{finish_sketch, plane_at, set_parameter, sketch_on};
use crate::{
    steps::{
        advanced_surfacing::{
            audit::notes::{recall, remember},
            edit_panel,
            geometry_probe::{Point3, distance, surface_at},
            shared::ensure_part_doc,
            tool_picks::{accept, begin, made, pick_at},
            tool_windows::fill_field,
        },
        expect,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};
use oblikovati_api::wire::AddSketchEntityArgs;

const WIDTH: &str = "panel_width";
const CROWN: &str = "0.05 * panel_width";
const SKINS: &str = "number of the crowned skin";
/// Length in cm of the line of each section, and Y in cm of each line.
const LENGTH: f64 = 10.0;
const ROWS: [f64; 2] = [0.0, 6.0];
const SAME_CM: f64 = 1e-4; // tol:display

#[given(r#"a named parameter "panel_width = 400 mm" in Parameters"#)]
fn given_panel_width(world: &mut BddWorld) {
    ensure_part_doc(world);
    set_parameter(world, WIDTH, "400 mm", true);
}

/// The first section is on the XY plane, and the second one on a plane that is `panel_width` above.
#[given(r#"two section sketches separated by "panel_width""#)]
fn given_two_sections(world: &mut BddWorld) {
    let above = plane_at(world, "origin/plane/xy", WIDTH);
    for (plane, y) in [("xy", ROWS[0]), (above.as_str(), ROWS[1])] {
        let sketch = sketch_on(world, plane);
        let line = AddSketchEntityArgs {
            sketch_index: sketch,
            kind: "line".into(),
            points: Some(vec![Some(vec![0.0, y]), Some(vec![LENGTH, y])]),
            ..Default::default()
        };
        let client = world.client().expect("wire client");
        client.sketch().add_entity(&line).expect("sketch.addEntity");
        finish_sketch(world, sketch);
    }
}

#[when(r#"I create a Skin surface and enter "0.05 * panel_width" in Crown Height"#)]
fn when_make_crowned_skin(world: &mut BddWorld) {
    begin(world, "Surface.Skin");
    for (y, z) in [(ROWS[0], 0.0), (ROWS[1], 40.0)] {
        pick_at(world, "U Curves", [LENGTH / 2.0, y, z]);
    }
    expect::field_value(world, "U Curves", "2 (min 2)");
    edit_panel::set_open_choice(world, "Crown Mode", "Absolute");
    fill_field(world, "Crown Value", CROWN);
    accept(world);
    let id = crate::steps::advanced_surfacing::geometry_probe::feature_id(world, &made(world));
    remember(world, SKINS, &[id as f64]);
}

/// The middle of the skin is `wanted` cm from the middle between the two sections.
fn assert_crown(world: &BddWorld, width: f64, wanted: f64) {
    let middle: Point3 = [LENGTH / 2.0, (ROWS[0] + ROWS[1]) / 2.0, width / 2.0];
    let (top, _) = surface_at(world, &made(world), [0.5, 0.5]);
    let height = distance(top, middle);
    assert!(
        (height - wanted).abs() <= SAME_CM,
        "expected a crown of {wanted} cm, got {height} cm at {top:?}"
    );
}

/// The edit panel shows the expression, and the part keeps the parameter that the skin uses.
#[then(r#"the Skin feature builds with a 20 mm crown height and records "panel_width" in its dependency footprint"#)]
fn then_crown_has_expression(world: &mut BddWorld) {
    assert_crown(world, 40.0, 2.0);
    let name = made(world);
    edit_panel::open(world, &name);
    edit_panel::show_field(world, "Crown Value");
    expect::field_value(world, "Crown Value", CROWN);
    edit_panel::close_with(world, "Cancel");
}

#[when(r#"I change "panel_width" to "500 mm""#)]
fn when_widen_panel(world: &mut BddWorld) {
    set_parameter(world, WIDTH, "500 mm", false);
}

#[then("the Skin surface recomputes with a 25 mm crown height")]
fn then_crown_follows(world: &mut BddWorld) {
    let id = crate::steps::advanced_surfacing::geometry_probe::feature_id(world, &made(world));
    assert_eq!(recall(world, SKINS), [id as f64], "the same feature");
    assert_crown(world, 50.0, 2.5);
}
