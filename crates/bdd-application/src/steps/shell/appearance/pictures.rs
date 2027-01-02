// SPDX-License-Identifier: GPL-2.0-only
//! The pictures of the editors as the window shows them, and what a user can see in them.

use super::{form, windows};
use crate::{
    a11y::A11yNode,
    steps::{
        drawing::frame_probe::pictures_at,
        shell::live_controls::{eventually, nodes},
    },
    world::BddWorld,
};
pub(crate) use oblikovati_bdd_core::steps::shell::appearance::pictures::{Picture, SIDE, level};

pub(super) const PREVIEW: &str = "Appearance Preview";
pub(super) const SAMPLE: &str = "Texture Preview";

/// The mean difference of a channel that a user sees.
const VISIBLE: f64 = 0.6;

pub(super) fn is_blue([r, g, b]: [f64; 3]) -> bool {
    b > r + 40. && b > 60. && g < b + 20.
}

pub(super) fn is_gold([r, g, b]: [f64; 3]) -> bool {
    r > b + 40. && g > b + 15. && r >= g - 5.
}

/// The nodes of all pictures that the editors show now.
fn shown(world: &BddWorld) -> Vec<A11yNode> {
    let nodes = nodes(world);
    let windows = [windows::EDITOR, windows::TEXTURE];
    let parts = windows.map(|window| form::part_of(&nodes, window));
    let is_picture = |node: &A11yNode| {
        let is_slot = node.role.contains("button") && node.name.ends_with(" Image");
        let names = [PREVIEW, SAMPLE, "Appearance Gradient Ramp"];
        node.bounds.is_some() && (is_slot || names.contains(&&*node.name))
    };
    parts.into_iter().flatten().filter(is_picture).collect()
}

/// Keep the pictures before a change, thus a later step can compare them.
pub(super) fn remember(world: &mut BddWorld) {
    let shown = shown(world);
    let places: Vec<_> = shown.iter().filter_map(|node| node.bounds).collect();
    let pictures = pictures_at(world, &places, SIDE);
    let pictures = pictures.into_iter().map(Picture::new);
    let names = shown.iter().map(|node| node.name.clone());
    let memory = &mut world.shell.appearance;
    memory.before = names.clone().zip(pictures).collect();
    memory.places = names.zip(places).collect();
}

pub(super) fn now(world: &mut BddWorld, name: &str) -> Picture {
    let shown = shown(world);
    let node = shown.iter().find(|node| node.name == name);
    let node = node.unwrap_or_else(|| panic!("picture {name:?}: expected it on the screen"));
    let place = node.bounds.expect("a picture on the screen has an area");
    Picture::of(world, place)
}

pub(super) fn before(world: &BddWorld, name: &str) -> Picture {
    let kept = world.shell.appearance.before.get(name);
    kept.cloned()
        .unwrap_or_else(|| panic!("picture {name:?}: expected it before the last change"))
}

/// Wait until `failure` accepts the picture.
pub(super) fn await_look(
    world: &mut BddWorld,
    name: &str,
    failure: impl Fn(&Picture) -> Option<String>,
) {
    eventually("picture of an editor", || {
        let picture = now(world, name);
        failure(&picture).map_or(Ok(()), |cause| Err(format!("{name}: {cause}")))
    });
}

pub(super) fn await_change(world: &mut BddWorld, name: &str) {
    let old = before(world, name);
    await_look(world, name, |picture| {
        let apart = picture.difference(&old);
        (apart < VISIBLE).then(|| format!("expected a different picture, got {apart:.2}"))
    });
}

/// A pattern has light and dark parts in the middle.
pub(super) fn await_pattern(world: &mut BddWorld, name: &str) {
    await_look(world, name, |picture| {
        let contrast = picture.contrast();
        (contrast < 4.).then(|| format!("expected a pattern, got contrast {contrast:.1}"))
    });
}
