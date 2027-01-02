// SPDX-License-Identifier: GPL-2.0-only
//! Hide Others and Show All in the menu of the open sketch (#4306, #4430).

use super::{ops, snap_tool};
use crate::steps::drawing::frame_probe::{colors_at, pictures_at};
use crate::steps::expect;
use crate::steps::sketch::{curve_format, dimensions_group::line_tool, image_view, pick, trace};
use crate::{wait::wait_for, world::BddWorld};
use cucumber::{given, then, when};
use std::time::Duration;

/// A channel of each curve is brighter than this, and the grid is darker.
const BRIGHT: u8 = 130;
const HIDE: &str = "Hide Others";
const SHOW: &str = "Show All";
const BODIES: &str = "Solid Bodies";
/// The brightness of the name of the bodies has this name in the state of the scenario.
const EARLIER: &str = "visibility_browser_brightness";
/// Dim text has less than this part of its earlier brightness.
const DIM: f64 = 0.85;
/// The same text can change by this part between two pictures.
const SAME: f64 = 0.03;
const PICTURE_TIME: Duration = Duration::from_secs(3);

/// The brightest color in the browser row of the bodies: the color of its text.
fn brightness(world: &mut BddWorld) -> Option<f64> {
    let nodes = world.query_widgets().ok()?.into_iter();
    let mut rows = nodes.filter(|node| node.role == "tree item");
    let place = rows.find(|node| node.name.starts_with(BODIES))?.bounds?;
    let colors = colors_at(world, place).into_iter();
    let sums = colors.map(|color| color.into_iter().map(f64::from).sum::<f64>());
    sums.reduce(f64::max)
}

fn browser_is_dim(world: &mut BddWorld, dim: bool) {
    let earlier = world
        .sketch
        .kv
        .get(EARLIER)
        .and_then(|text| text.parse().ok());
    let earlier: f64 = earlier.expect("browser: expected an earlier picture");
    let mut ratio = f64::NAN;
    let settled = wait_for(PICTURE_TIME, || {
        ratio = brightness(world)? / earlier;
        let is_right = match dim {
            true => ratio < DIM,
            false => (ratio - 1.0).abs() < SAME,
        };
        is_right.then_some(())
    });
    assert!(
        settled.is_some(),
        "browser row {BODIES:?}: expected dim = {dim}, got {ratio:.2} of the earlier brightness"
    );
}

/// The picture shows the line `number` of the sketch. It can be grey, green or white, but it is
/// brighter than the grid.
fn outline_is_drawn(world: &mut BddWorld, number: usize) {
    const SAMPLES: usize = 40;
    let [from, to] = line_tool::ends(world, number);
    let at = |index: usize| {
        let part = (index as f64 + 0.5) / SAMPLES as f64;
        [0, 1].map(|axis| from[axis] + (to[axis] - from[axis]) * part)
    };
    let places: Vec<_> = (0..SAMPLES).map(at).collect();
    let areas = pick::pixels_at(world, &places).into_iter();
    let areas: Vec<_> = areas.map(|[x, y]| [x - 1, y - 1, 3, 3]).collect();
    let is_bright = |colors: &Vec<[u8; 3]>| colors.iter().flatten().any(|part| *part > BRIGHT);
    let pictures = pictures_at(world, &areas, 3);
    let drawn = pictures.iter().filter(|colors| is_bright(colors)).count();
    assert!(
        drawn * 10 > SAMPLES * 9,
        "line {number}: expected in the picture, got {drawn} of {SAMPLES} places"
    );
}

/// Look at the body behind the sketch, and note how the browser shows it.
fn note_shown_model(world: &mut BddWorld) {
    pick::look_at_sketch(world);
    image_view::body_is_shaded(world, true);
    let now = brightness(world).expect("browser: expected a row of the bodies");
    world.sketch.kv.insert(EARLIER.into(), now.to_string());
}

#[given("`fixtures/cad/body-properties-start.opd` is open with Sketch1 being edited")]
fn open_fixture_with_sketch1_edited(world: &mut BddWorld) {
    ops::open_fixture(world, "fixtures/cad/body-properties-start.opd");
}

#[given("the solid body's shading is visible around the active sketch")]
#[given("a sketch is active with surrounding model shading visible")]
fn solid_shading_visible_around_sketch(world: &mut BddWorld) {
    note_shown_model(world);
}

#[given("Hide Others is available in the empty-canvas context menu")]
fn hide_available(world: &mut BddWorld) {
    snap_tool::open_menu(world);
    expect::widget_enabled(world, &[HIDE], true);
}

#[when("the user chooses Hide Others")]
fn hide_others(world: &mut BddWorld) {
    curve_format::choose_row(world, HIDE);
}

#[given("the user chooses Hide Others from the active sketch context menu")]
#[given("Hide Others has been applied in the fixture sketch")]
fn hide_others_from_context_menu(world: &mut BddWorld) {
    note_shown_model(world);
    hide_available(world);
    hide_others(world);
    shading_hidden(world);
}

#[then("the surrounding model shading disappears")]
fn shading_hidden(world: &mut BddWorld) {
    image_view::body_is_shaded(world, false);
}

#[then("the active sketch outlines remain visible")]
fn sketch_remains(world: &mut BddWorld) {
    trace::is_unchanged(world);
    for line in 0..4 {
        outline_is_drawn(world, line);
    }
}

#[given("the surrounding model browser entries appear dim")]
#[then("the surrounding model browser entries appear dim")]
fn body_dim(world: &mut BddWorld) {
    browser_is_dim(world, true);
}

#[then("Show All is available and Hide Others is disabled")]
fn restore_available(world: &mut BddWorld) {
    expect::widget_enabled(world, &[SHOW], true);
    expect::widget_enabled(world, &[HIDE], false);
}

#[when("the user opens the empty-canvas context menu and choose Show All")]
fn show_all(world: &mut BddWorld) {
    snap_tool::open_menu(world);
    curve_format::choose_row(world, SHOW);
}

#[then("surrounding model shading is visible again")]
fn shading_restored(world: &mut BddWorld) {
    image_view::body_is_shaded(world, true);
}

#[then("the browser entries return to their earlier appearance")]
fn body_restored(world: &mut BddWorld) {
    browser_is_dim(world, false);
}

#[then("Show All is disabled and Hide Others is available")]
fn hide_available_again(world: &mut BddWorld) {
    expect::widget_enabled(world, &[SHOW], false);
    expect::widget_enabled(world, &[HIDE], true);
}

#[then("the menu closes and restored visibility remains")]
fn menu_closed(world: &mut BddWorld) {
    expect::menu_open(world, false);
    shading_restored(world);
    body_restored(world);
}
