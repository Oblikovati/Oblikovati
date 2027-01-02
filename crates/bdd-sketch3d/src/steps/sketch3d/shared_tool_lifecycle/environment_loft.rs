// SPDX-License-Identifier: GPL-2.0-only
//! Black-box step bindings for loft shared-sketch inspection in `sketch3d/shared-tool-lifecycle` (#4303).

use super::state::{
    any_sketch3d_editing, assert_menu_has, edit_3d_sketch, finish_3d_sketch, start_3d_sketch,
};
use crate::steps::expect;
use crate::{
    steps::sketch3d::shared_live::{CHANGE_TIME, active_sketch3d_index, sketch3d_entities},
    world::BddWorld,
};
use cucumber::{given, then, when};
use oblikovati_api::{
    json::JsonValue,
    types::SKETCH3_D_ENTITY_SPLINE,
    wire::{
        AddFeatureArgs, AddSketch3DEntityArgs, Profile3DInfo, Sketch3DArgs,
        featureargs::{KIND_LOFT, Loft, LoftSection},
    },
};

fn add_interp_spline(world: &BddWorld, sid: i64, pts: [[f64; 3]; 3]) {
    world
        .client()
        .expect("wire client")
        .sketch3_d()
        .add_entity(&AddSketch3DEntityArgs {
            sketch_index: sid,
            kind: SKETCH3_D_ENTITY_SPLINE.0.into_owned(),
            points: Some(pts.iter().map(|p| Some(p.to_vec())).collect()),
            ..Default::default()
        })
        .expect("sketch3d.addEntity(interpolationSpline)");
}

#[given(
    "the user creates a solid loft in-session using the five separate section loops in 3D Sketch1"
)]
fn given_loft_five_sections(world: &mut BddWorld) {
    let sketch = crate::steps::sketch3d::shared_live::list_sketches3d(world)
        .into_iter()
        .find(|it| it.name == "3D Sketch1")
        .expect("3D Sketch1 of the fixture");
    let client = world.client().expect("wire client");
    let args = Sketch3DArgs {
        sketch_index: sketch.index,
    };
    let loops = client
        .sketch3_d()
        .profiles(&args)
        .expect("sketch3d.profiles");
    let loops = loops.profiles.unwrap_or_default();
    assert_eq!(loops.len(), 5, "3D Sketch1: expected five section loops");
    let section = |found: &Profile3DInfo| LoftSection {
        sketch3_d_index: Some(Box::new(sketch.index)),
        profile_index: found.index,
        ..Default::default()
    };
    let loft = Loft {
        sections: Some(loops.iter().map(section).collect()),
        ..Default::default()
    };
    add_solid_loft(world, &loft);
}

/// The loft is a second body: the fixture has one already.
fn add_solid_loft(world: &mut BddWorld, loft: &Loft) {
    let client = world.client().expect("wire client");
    let before = lofted_bodies(world);
    let args = serde_json::to_string(loft).expect("loft arguments");
    let request = AddFeatureArgs {
        kind: KIND_LOFT.into(),
        args: JsonValue::parse(&args).expect("loft arguments"),
    };
    let added = client.features().add(&request);
    added.expect("features.add(loft)");
    assert_eq!(lofted_bodies(world), before + 1, "bodies after the loft");
}

/// The visible bodies of the part, by the wire.
fn lofted_bodies(world: &BddWorld) -> usize {
    let bodies = crate::steps::sketch3d::constraint_ops::bodies_list(world);
    bodies.iter().filter(|body| body.visible).count()
}

#[given("the browser shows the sketch both independently and beneath the loft")]
fn given_browser_shows_shared_sketch(world: &mut BddWorld) {
    // A sketch that one feature uses is only below it; the user shares it to see it twice.
    let [row] = sketch_rows(world, 1)[..].try_into().expect("one row");
    world.right_click_at(row).expect("right-click 3D Sketch1");
    world.click_widget("Share Sketch").expect("Share Sketch");
    let rows = sketch_rows(world, 2);
    let below = place_beneath_loft(world);
    assert!(rows.contains(&below), "{rows:?}: expected {below:?}");
}

/// The places of the rows of 3D Sketch1, when the browser shows `count` of them.
fn sketch_rows(world: &BddWorld, count: usize) -> Vec<[i16; 2]> {
    let find = || {
        let rows = tree_rows(world);
        let rows = rows.into_iter().filter(|(name, _)| name == "3D Sketch1");
        let rows: Vec<_> = rows.map(|(_, at)| at).collect();
        (rows.len() == count).then_some(rows)
    };
    let found = crate::wait::wait_for(CHANGE_TIME, find);
    found.unwrap_or_else(|| {
        let rows = tree_rows(world);
        panic!("browser rows: expected {count} of 3D Sketch1, got {rows:?}")
    })
}

/// The rows of the browser from the top to the bottom, each with its center.
fn tree_rows(world: &BddWorld) -> Vec<(String, [i16; 2])> {
    let nodes = world.query_widgets().expect("widgets");
    let rows = nodes.into_iter().filter(|node| node.role == "tree item");
    let mut rows: Vec<_> = rows
        .filter_map(|node| Some((node.name.clone(), node.center()?)))
        .collect();
    rows.sort_by_key(|(_, [_, y])| *y);
    rows
}

/// The first row below the open loft is its sketch.
fn place_beneath_loft(world: &BddWorld) -> [i16; 2] {
    let rows = tree_rows(world);
    let loft = rows.iter().position(|(name, _)| name.starts_with("Loft"));
    let loft = loft.unwrap_or_else(|| panic!("no loft in {rows:?}"));
    let (name, at) = &rows[loft + 1];
    assert_eq!(name, "3D Sketch1", "the row below the loft in {rows:?}");
    *at
}

#[when("the user right-clicks the sketch beneath the expanded loft")]
fn when_right_click_sketch_beneath_loft(world: &mut BddWorld) {
    let at = place_beneath_loft(world);
    world
        .right_click_at(at)
        .expect("right-click 3D Sketch1 beneath loft");
}

#[then("the sketch geometry is highlighted in the viewport")]
fn then_loft_sketch_highlighted(world: &mut BddWorld) {
    expect::selected(world, 1);
    crate::steps::sketch3d::assertions::assert_sketch3d_entities(world, 1);
}

#[then("the menu offers Edit 3D Sketch and Unshare")]
fn then_menu_edit_and_unshare(world: &mut BddWorld) {
    assert_menu_has(world, "Edit 3D Sketch");
    assert_menu_has(world, "Unshare");
}

#[then("the sketch's multiple separated section outlines are visible")]
fn then_section_outlines_visible(world: &mut BddWorld) {
    let sid = active_sketch3d_index(world);
    let count = sketch3d_entities(world, sid).len();
    assert!(count >= 5, "expected >= 5 section outlines, got {count}");
}

#[then("the part returns to the modeling environment with the lofted model visible")]
fn then_returns_to_modeling_env(world: &mut BddWorld) {
    assert!(
        !any_sketch3d_editing(world),
        "expected active 3D sketch editing ended"
    );
    // The solid of the fixture and the loft.
    assert_eq!(lofted_bodies(world), 2, "visible bodies");
}

#[then("the modeling environment and the developed solid are displayed again")]
fn then_developed_solid_displayed_again(world: &mut BddWorld) {
    then_returns_to_modeling_env(world);
    super::loft_look::is_shown(world, true);
}

#[given(
    "the user creates a separate 3D Sketch2 with two longitudinal interpolation splines and finishes it"
)]
fn given_create_longitudinal_sketch2(world: &mut BddWorld) {
    let sid = start_3d_sketch(world, "3D Sketch2");
    add_interp_spline(
        world,
        sid,
        [[-1.8, -1.0, 2.0], [0.0, -1.0, 2.4], [1.8, -1.0, 2.0]],
    );
    add_interp_spline(
        world,
        sid,
        [[-1.8, -0.7, 2.0], [0.0, -0.7, 2.4], [1.8, -0.7, 2.0]],
    );
    finish_3d_sketch(world);
}

#[given("the first spline passes through (-18, -10, 20), (0, -10, 24) and (18, -10, 20) mm")]
#[given("the second spline passes through (-18, -7, 20), (0, -7, 24) and (18, -7, 20) mm")]
fn given_longitudinal_splines_verified(world: &mut BddWorld) {
    let sketches = world
        .client()
        .expect("wire client")
        .sketch3_d()
        .list()
        .expect("sketch3d.list")
        .sketches
        .unwrap_or_default();
    let s2 = sketches
        .iter()
        .find(|s| s.name == "3D Sketch2")
        .expect("expected 3D Sketch2");
    assert!(sketch3d_entities(world, s2.index).len() >= 2);
}

#[given("the lofted solid is visible in the modeling environment")]
fn given_lofted_solid_visible(world: &mut BddWorld) {
    assert!(!any_sketch3d_editing(world));
    super::loft_look::remember(world);
}

#[when("the user opens 3D Sketch2 for editing from its browser entry")]
fn when_open_3d_sketch2_from_browser(world: &mut BddWorld) {
    world
        .double_click_widget("3D Sketch2")
        .expect("open 3D Sketch2 from browser");
    edit_3d_sketch(world, "3D Sketch2");
}

#[then("the two long curves are visible in the viewport")]
fn then_two_long_curves_visible(world: &mut BddWorld) {
    let sid = active_sketch3d_index(world);
    let count = sketch3d_entities(world, sid).len();
    assert!(count >= 2, "expected >= 2 longitudinal curves, got {count}");
}

#[then("the developed solid is not displayed in the observed sketch-edit view")]
fn then_developed_solid_hidden_in_edit(world: &mut BddWorld) {
    let sid = active_sketch3d_index(world);
    let info = world
        .client()
        .expect("wire client")
        .sketch3_d()
        .get(&Sketch3DArgs { sketch_index: sid })
        .expect("sketch3d.get");
    assert!(info.editing, "expected active 3D sketch edit view");
    super::loft_look::is_shown(world, false);
}
