// SPDX-License-Identifier: GPL-2.0-only
//! The Spline Tension dialog of an interpolation spline in the live window (#4430).

use super::{super::view_colors, common, spline_draw};
use crate::{
    a11y::A11yNode,
    steps::{drawing::frame_probe::capture_place, drawing::frame_probe::rgb_at, expect},
    wait::wait_for,
    world::BddWorld,
};
use oblikovati_api::types::{TOKEN_SKETCH_PREVIEW, TOKEN_SKETCH_SELECTED};
use oblikovati_bdd_core::steps::sketch::pick::ink::parse_color;
use std::time::Duration;

const TITLE: &str = "Spline Tension";
const DIALOG_TIME: Duration = Duration::from_secs(3);
/// The range of the slider, and how far from a value the pointer can put its thumb.
const RANGE: f64 = 100.0;
const NEAR: f64 = 5.0;
const DRAG_STEPS: usize = 12;
/// A preview has more than this number of pixels in its own color.
const VISIBLE: usize = 40;
/// The colors of the preview and of the selection are near to each other.
const SAME: u8 = 10;

/// Choose Spline Tension in the menu of the curve and see its dialog.
///
/// # Example
/// `spline_tension::open(world)`
pub(super) fn open(world: &mut BddWorld) {
    spline_draw::choose_curve_menu(world, TITLE);
    expect::panel_open(world, &[TITLE], true);
}

/// The dialog is not open.
///
/// # Example
/// `spline_tension::closed(world)`
pub(super) fn closed(world: &BddWorld) {
    expect::panel_open(world, &[TITLE], false);
}

fn slider(world: &BddWorld) -> A11yNode {
    let find = || {
        let nodes = world.query_widgets().ok()?;
        nodes.into_iter().find(|node| node.role == "slider")
    };
    wait_for(DIALOG_TIME, find).unwrap_or_else(|| panic!("{TITLE}: expected a slider"))
}

fn value(world: &BddWorld) -> f64 {
    let shown = slider(world).value;
    shown
        .parse()
        .unwrap_or_else(|_| panic!("{TITLE}: expected a number in the slider, got {shown:?}"))
}

/// The pixel of the slider for `tension`, from 0 to 100.
fn place(world: &BddWorld, tension: f64) -> [i16; 2] {
    let bounds = slider(world).bounds;
    let [left, top, width, height] = bounds.expect("bounds of the slider");
    let along = f64::from(width - 1) * tension / RANGE;
    [left + along.round() as i16, top + height / 2]
}

/// The thumb is at `tension`, as near as the pointer can put it.
///
/// # Example
/// `spline_tension::thumb_is_at(world, 50.0)`
pub(super) fn thumb_is_at(world: &BddWorld, tension: f64) {
    let near = || ((value(world) - tension).abs() <= NEAR).then_some(());
    assert!(
        wait_for(DIALOG_TIME, near).is_some(),
        "{TITLE}: expected the thumb at {tension}, got {}",
        value(world)
    );
}

/// Drag the thumb to `tension` with the pointer.
///
/// # Example
/// `spline_tension::drag_to(world, 50.0)`
pub(super) fn drag_to(world: &mut BddWorld, tension: f64) {
    let from = place(world, value(world));
    let to = place(world, tension);
    world
        .drag_between(from, to, DRAG_STEPS)
        .expect("drag the thumb");
    thumb_is_at(world, tension);
}

/// Click the track of the slider at `tension`.
///
/// # Example
/// `spline_tension::click_track(world, 10.0)`
pub(super) fn click_track(world: &mut BddWorld, tension: f64) {
    let at = place(world, tension);
    world.click_at(at).expect("click the track");
}

/// Accept the value with the green check, and see the dialog close.
///
/// # Example
/// `spline_tension::accept(world)`
pub(super) fn accept(world: &mut BddWorld) {
    common::click_ui(world, "OK");
    closed(world);
    // The status bar tells when the sketch has the new shape.
    expect::status(world, &["Ready"]);
}

/// The view shows the curve of the preview, or it does not. The selected curve stays there.
///
/// # Example
/// `spline_tension::preview_is_drawn(world, true)`
pub(super) fn preview_is_drawn(world: &mut BddWorld, drawn: bool) {
    let colors = [TOKEN_SKETCH_PREVIEW, TOKEN_SKETCH_SELECTED];
    let colors = colors.map(|token| theme_color(world, token.0.as_ref()));
    let mut counts = [0; 2];
    let settled = wait_for(DIALOG_TIME, || {
        counts = pixels_of(world, colors);
        let fits = (counts[0] > VISIBLE) == drawn && counts[1] > VISIBLE;
        fits.then_some(())
    });
    assert!(
        settled.is_some(),
        "{TITLE}: expected a preview = {drawn} beside the selected curve, got {counts:?} pixels of {colors:?}"
    );
}

fn theme_color(world: &BddWorld, name: &str) -> [u8; 3] {
    let client = world.client().expect("wire client");
    let theme = client.theme().active().expect("theme.active");
    let colors = theme.colors.unwrap_or_default();
    let color = colors.get(name).and_then(|text| parse_color(text));
    color.unwrap_or_else(|| panic!("theme color {name:?}: expected in {colors:?}"))
}

/// The number of pixels with each color in the middle of the window.
fn pixels_of(world: &mut BddWorld, colors: [[u8; 3]; 2]) -> [usize; 2] {
    let place = view_colors::middle(world);
    let (picture, [left, top, width, height]) = capture_place(world, place);
    let places = (top..top + height).flat_map(|y| (left..left + width).map(move |x| (x, y)));
    let seen: Vec<_> = places.filter_map(|(x, y)| rgb_at(&picture, x, y)).collect();
    let is_same = |a: &[u8; 3], b: [u8; 3]| (0..3).all(|part| a[part].abs_diff(b[part]) <= SAME);
    colors.map(|wanted| seen.iter().filter(|color| is_same(color, wanted)).count())
}
