// SPDX-License-Identifier: GPL-2.0-only
//! What the user sees in the sample of the texture and in its thumbnail.

use super::{
    form,
    pictures::{self, PREVIEW, SAMPLE},
    textures,
    windows::{self, TEXTURE},
};
use crate::world::BddWorld;
use cucumber::then;

const RAMP: &str = "Appearance Gradient Ramp";

pub(super) fn await_blue_and_gold(world: &mut BddWorld, name: &str) {
    pictures::await_look(world, name, |picture| {
        let parts = [pictures::is_blue, pictures::is_gold].map(|test| picture.share(test));
        let has_both = parts.iter().all(|part| *part > 0.08);
        (!has_both).then(|| format!("expected blue and gold parts, got {parts:.2?}"))
    });
}

#[then("the texture preview changes")]
fn sample_changes(world: &mut BddWorld) {
    pictures::await_change(world, SAMPLE);
}

#[then("the texture and appearance previews change")]
#[then("the texture and appearance previews update")]
#[then("the texture preview and appearance preview update")]
fn both_change(world: &mut BddWorld) {
    pictures::await_change(world, SAMPLE);
    pictures::await_change(world, PREVIEW);
}

#[then("the appearance thumbnail and preview update")]
#[then("the checker thumbnail and appearance preview update")]
#[then("the parent texture thumbnail and appearance preview update")]
#[then("the texture thumbnail and Appearance Editor preview update")]
#[then("the texture thumbnail and appearance preview update in the Appearance Editor")]
fn thumbnail_and_preview_change(world: &mut BddWorld) {
    let slot = textures::slot(world, "Image");
    form::show(world, &slot);
    pictures::await_change(world, &slot);
    pictures::await_change(world, PREVIEW);
}

#[then("the texture and appearance previews show a mottled pattern")]
fn both_are_mottled(world: &mut BddWorld) {
    pictures::await_pattern(world, SAMPLE);
    pictures::await_pattern(world, PREVIEW);
}

/// The rows of a checker without a turn are equal inside a square.
#[then("the checker preview shows a rotated pattern")]
#[then("the preview shows the rotated checker pattern")]
fn is_rotated(world: &mut BddWorld) {
    pictures::await_look(world, SAMPLE, |picture| {
        let equal = picture.equal_rows();
        let is_turned = equal < 0.5 && picture.contrast() > 20.;
        (!is_turned).then(|| format!("expected slanted squares, got {equal:.2} equal rows"))
    });
}

#[then("the dimensioned checker preview becomes narrower")]
fn is_narrower(world: &mut BddWorld) {
    let old = world.shell.appearance.places[SAMPLE];
    let node = windows::control(world, TEXTURE, "label", SAMPLE);
    let now = node.bounds.expect("the sample on the screen");
    assert!(
        now[2] * 3 < old[2] * 2,
        "expected half of {old:?}, got {now:?}"
    );
    assert!(
        (now[3] - old[3]).abs() <= 2,
        "expected the old height, got {now:?}"
    );
}

/// A turn of rows into columns changes a linear gradient but not a circular one.
#[then("the texture preview shows circular gradients")]
fn is_circular(world: &mut BddWorld) {
    pictures::await_look(world, SAMPLE, |picture| {
        let apart = picture.difference(&picture.turned());
        let is_round = apart < 6. && picture.contrast() > 10.;
        (!is_round).then(|| format!("expected circles, got a difference of {apart:.1}"))
    });
}

/// In a stack bond, the joints of each row are at the same places.
#[then("the texture preview shows staggered rows")]
fn rows_are_staggered(world: &mut BddWorld) {
    pictures::await_change(world, SAMPLE);
    pictures::await_look(world, SAMPLE, |picture| {
        let joint = |row: usize| (0..48).map(move |at| pictures::level(picture.at(at, row)) < 100.);
        let rows: Vec<Vec<bool>> = (0..48).map(|row| joint(row).collect()).collect();
        let bricks = rows
            .iter()
            .filter(|row| row.iter().filter(|it| **it).count() < 24);
        let kinds: std::collections::BTreeSet<_> = bricks.collect();
        (kinds.len() < 2).then(|| "expected joints at two places, got one".into())
    });
}

#[then("the sharp checker transitions become smooth gray transitions in the texture preview")]
fn is_soft(world: &mut BddWorld) {
    let gray = |color: [f64; 3]| (60. ..195.).contains(&pictures::level(color));
    let old = pictures::before(world, SAMPLE).share(gray);
    pictures::await_look(world, SAMPLE, |picture| {
        let now = picture.share(gray);
        (now < old + 0.2).then(|| format!("expected more gray than {old:.2}, got {now:.2}"))
    });
}

#[then("the texture and appearance previews show the inverted image colors")]
fn is_inverted(world: &mut BddWorld) {
    let old = pictures::before(world, SAMPLE).color();
    pictures::await_look(world, SAMPLE, |picture| {
        let sums: Vec<f64> = old
            .iter()
            .zip(picture.color())
            .map(|(a, b)| a + b)
            .collect();
        let is_opposite = sums.iter().all(|sum| (sum - 255.).abs() < 25.);
        (!is_opposite).then(|| format!("expected opposite colors, got sums {sums:.0?}"))
    });
    pictures::await_change(world, PREVIEW);
}

#[then("the gradient ramp reverses its black and white ends")]
fn ramp_is_reversed(world: &mut BddWorld) {
    let ends =
        |picture: &pictures::Picture| [2, 45].map(|column| pictures::level(picture.at(column, 24)));
    let old = ends(&pictures::before(world, RAMP));
    assert!(
        (old[0] - old[1]).abs() > 150.,
        "expected black and white ends, got {old:?}"
    );
    pictures::await_look(world, RAMP, |picture| {
        let now = ends(picture);
        let is_turned = (now[0] - old[1]).abs() < 40. && (now[1] - old[0]).abs() < 40.;
        (!is_turned).then(|| format!("expected {old:.0?} reversed, got {now:.0?}"))
    });
}
