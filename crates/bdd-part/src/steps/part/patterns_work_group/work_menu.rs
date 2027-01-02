// SPDX-License-Identifier: GPL-2.0-only
//! The Plane, Axis, and Point menus of the ribbon, and the general commands in them (#4432).

use super::datum_check::asks_for;
use crate::{
    a11y::A11yNode,
    steps::{
        part::panel,
        shell::live_controls::{click, click_node, eventually, names_with_role, nodes},
    },
    world::BddWorld,
};

/// Open the menu beside the button `name` of the ribbon and click the row `row`.
///
/// # Example
/// `choose(world, "Point", "Grounded Point")`
pub(super) fn choose(world: &mut BddWorld, name: &str, row: &str) {
    show_work_features(world);
    let arrow = eventually("arrow of the split button", || arrow_of(world, name));
    // The general command has the name of the button beside the arrow, thus its row is the new one.
    let before = buttons(world, row);
    click_node(world, &arrow);
    let row = eventually("row of the menu", || {
        let now = buttons(world, row);
        let is_new = |it: &&A11yNode| before.iter().all(|old| old.bounds != it.bounds);
        let found = now.iter().find(is_new).cloned();
        found.ok_or_else(|| format!("expected a row beside {before:?}, got {now:?}"))
    });
    click_node(world, &row);
}

fn buttons(world: &BddWorld, name: &str) -> Vec<A11yNode> {
    let all = nodes(world).into_iter();
    all.filter(|it| it.role == "button" && it.name == name)
        .collect()
}

/// A narrow ribbon shows the group as one button that opens it.
fn show_work_features(world: &mut BddWorld) {
    const GROUP: &str = "Work Features";
    click(world, "tab", "3D Model");
    let is_shown = |name: &str| !buttons(world, name).is_empty();
    eventually("the group of the work features", || {
        let shown = is_shown("Plane") || is_shown(GROUP);
        shown
            .then_some(())
            .ok_or_else(|| format!("expected Plane or {GROUP}"))
    });
    if !is_shown("Plane") {
        click(world, "button", GROUP);
    }
}

/// The arrow is immediately at the right side of its button.
fn arrow_of(world: &BddWorld, name: &str) -> Result<A11yNode, String> {
    const MOST_GAP: i16 = 12;
    let all = nodes(world);
    let of_name = |name: &str| {
        let buttons = all.iter().filter(|it| it.role == "button");
        let of_name = buttons.filter(|it| it.name == name && it.bounds.is_some());
        of_name.collect::<Vec<_>>()
    };
    let arrows = of_name("▼");
    let is_beside = |host: &A11yNode, arrow: &A11yNode| {
        let (Some([x, y, width, height]), Some([left, top, ..])) = (host.bounds, arrow.bounds)
        else {
            return false;
        };
        (0..=MOST_GAP).contains(&(left - x - width)) && (y..y + height).contains(&(top + 1))
    };
    let hosts = of_name(name);
    let mut pairs = hosts.iter().flat_map(|host| {
        let beside = arrows.iter().filter(|arrow| is_beside(host, arrow));
        beside.map(|arrow| (*arrow).clone())
    });
    let found = pairs.next();
    found.ok_or_else(|| {
        let shown = names_with_role(&all, "button");
        format!("{name:?} {hosts:?}: expected an arrow beside it, got {arrows:?} in {shown:?}")
    })
}

/// The panel asks for geometry of each kind, and has no geometry yet.
pub(super) fn asks_for_geometry(
    world: &mut BddWorld,
    (title, prompt): (&str, &str),
    fields: &[(&str, &str)],
) {
    asks_for(world, title, prompt);
    for (field, count) in fields {
        panel::field_holds(world, field, count);
    }
}

/// Click a browser row without a click on a field before it: the item goes to its own field.
pub(super) fn give_row(world: &mut BddWorld, row: &str, (field, count): (&str, &str)) {
    let place = panel::feature_row(world, row);
    world.click_at(place).expect("click the browser row");
    panel::field_holds(world, field, count);
}
