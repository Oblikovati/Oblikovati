// SPDX-License-Identifier: GPL-2.0-only
//! Picks on an arc without an active command (#4430): the list of candidates at its end, and what
//! is selected after the choice. The view draws a selected entity in blue.

use super::super::{
    dimensions_group::{annotation, round_tool},
    pick::{self, Target},
    shared::tap_key,
    shared_asserts::{active_sketch_entities, entity_points_cm},
    trace,
};
use crate::{steps::expect, world::BddWorld};
use oblikovati_api::wire::SketchEntityInfo;

/// The place in the scenario state for the kinds of the candidates, in the order of the list.
const KINDS: &str = "arc_candidates";
/// The radius annotation of `minor-guided.opd`.
const ANNOTATION: &str = "4.294";

fn arc(world: &BddWorld) -> SketchEntityInfo {
    let mut rows = active_sketch_entities(world).into_iter();
    let arc = rows.find(|row| row.kind == "arc");
    arc.expect("an arc in the sketch")
}

/// The start of the arc, which is also a place on its curve.
pub(super) fn end(world: &BddWorld) -> Target {
    Target::At(entity_points_cm(&arc(world))[1])
}

pub(super) fn center(world: &BddWorld) -> Target {
    Target::At(entity_points_cm(&arc(world))[0])
}

/// The view shows the center in the color of the selection, and not the start of the arc.
pub(super) fn only_center_is_blue(world: &mut BddWorld) {
    no_curve_is_selected(world);
    let points = entity_points_cm(&arc(world));
    pick::has_selection_color(world, points[0], true);
    pick::has_selection_color(world, points[1], false);
}

/// Click `target`, and then right-click a free place of the sketch.
pub(super) fn select_and_open_menu(world: &mut BddWorld, target: Target) {
    pick::click(world, target);
    pick::right_click(world, Target::Empty);
    expect::menu_open(world, true);
}

pub(super) fn click_end(world: &mut BddWorld) {
    let end = end(world);
    pick::click(world, end);
    pick::chooser_open(world);
}

/// The list has a candidate of each kind of `kinds`, in this order.
pub(super) fn lists(world: &mut BddWorld, kinds: [&str; 2]) {
    pick::chooser_lists(world, &kinds);
    world.sketch.kv.insert(KINDS.into(), kinds.join(","));
}

/// Give the arc of the fixture its measured radius, and leave the command.
pub(super) fn dimension(world: &mut BddWorld) {
    round_tool::place_size(world, Target::ArcNearStart, "Radius");
    tap_key(world, "Return");
    round_tool::leave(world);
    annotation::shown(world, &[ANNOTATION]);
}

/// Click the place where the leader of the radius touches the arc.
pub(super) fn click_leader_end(world: &mut BddWorld) {
    pick::click(world, Target::RadiusLeaderEnd);
    pick::chooser_open(world);
}

/// The arc and its annotation have the size that the arc had at the start.
pub(super) fn dimension_is_in_place(world: &BddWorld) {
    let shapes = trace::start(world);
    // The fixture has circles too, thus the first radius is not that of the arc.
    let arc = shapes.iter().find(|shape| shape.kind == "arc");
    let radius = arc.expect("start: expected an arc").radius * 10.0;
    let text = format!("{radius:.3}");
    let text = text.trim_end_matches('0').trim_end_matches('.');
    round_tool::shows_size(world, text, ("arc", radius));
}

/// Choose the candidate `number`; the first one is 1.
pub(super) fn choose(world: &mut BddWorld, number: usize) {
    let kinds = world
        .sketch
        .kv
        .get(KINDS)
        .expect("an earlier step that reads the list");
    let kind = kinds.split(',').nth(number - 1).map(str::to_owned);
    let kind = kind.unwrap_or_else(|| panic!("candidate {number}: expected 1 or 2"));
    pick::choose_candidate(world, &kind, 0);
}

/// The identities of the selected entities of the sketch.
fn selected(world: &BddWorld) -> Vec<u64> {
    let client = world.client().expect("wire client");
    let selection = client.model().selection().expect("model.selection");
    let refs = selection.refs.unwrap_or_default().into_iter();
    // The identity is the last part of the reference.
    let identity = |key: String| {
        let last = key.rsplit(|c: char| !c.is_ascii_digit()).next();
        last.and_then(|digits| digits.parse().ok())
    };
    refs.filter_map(identity).collect()
}

/// Only the arc is selected.
pub(super) fn arc_is_selected(world: &BddWorld) {
    expect::selected(world, 1);
    let (wanted, found) = (arc(world).id, selected(world));
    assert_eq!(found, [wanted], "selected entities");
}

/// The selected item is a point or a dimension: it is not a listed curve.
pub(super) fn no_curve_is_selected(world: &BddWorld) {
    expect::selected(world, 1);
    let curves: Vec<u64> = active_sketch_entities(world)
        .iter()
        .map(|row| row.id)
        .collect();
    let found = selected(world);
    let is_point = matches!(found[..], [one] if !curves.contains(&one));
    assert!(
        is_point,
        "selected: expected no curve, got {found:?} of {curves:?}"
    );
}

/// The arc is not a part of the selection.
pub(super) fn arc_is_free(world: &BddWorld) {
    let (arc, found) = (arc(world).id, selected(world));
    assert!(
        !found.contains(&arc),
        "arc {arc}: expected it not selected, got {found:?}"
    );
}

/// Only the arc is selected, thus its center is not.
pub(super) fn center_is_free(world: &BddWorld) {
    arc_is_selected(world);
}
