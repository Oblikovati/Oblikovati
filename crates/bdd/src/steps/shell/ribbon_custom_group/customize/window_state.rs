// SPDX-License-Identifier: GPL-2.0-only
//! The ribbon after a change of the window from its normal size to the complete screen.

use super::{drive::show_ribbon_tab, plane};
use crate::{
    a11y::A11yNode,
    steps::shell::{
        live_controls::{center, control, eventually},
        live_window::{double_click_bar, expect_maximized},
        shared as ops,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

const COMPACT: &str = "number of commands in the compact ribbon";

/// The command buttons between the ribbon tabs and the titles of the panels.
fn shown_commands(world: &BddWorld) -> Result<i16, String> {
    let nodes = world.query_widgets()?;
    let top = center(&control(world, "tab", "3D Model")?)[1];
    let titles = nodes.iter().filter(|node| node.name.ends_with(" panel"));
    let bottom = titles.filter_map(A11yNode::center).map(|[_, y]| y).max();
    let bottom = bottom.ok_or("expected a panel title in the ribbon")?;
    let inside = |node: &&A11yNode| {
        let place = node.center().is_some_and(|[_, y]| y > top && y < bottom);
        node.role == "button" && place
    };
    i16::try_from(nodes.iter().filter(inside).count()).map_err(|cause| cause.to_string())
}

#[given("the 3D Model ribbon is compact after regrouping the Plane choices")]
fn ribbon_is_compact(world: &mut BddWorld) {
    ops::ensure_live_part(world);
    expect_maximized(world, false);
    show_ribbon_tab(world, "3D Model");
    plane::regroup(world);
    let shown = eventually("commands of the ribbon", || shown_commands(world));
    let places = &mut world.shell.places_before;
    places.insert(COMPACT.to_owned(), [shown; 4]);
}

#[when("the user double-clicks the application title bar to change the window state")]
fn change_window_state(world: &mut BddWorld) {
    double_click_bar(world);
}

#[then("the ribbon reflows to show more command labels and panels")]
fn ribbon_shows_more(world: &mut BddWorld) {
    expect_maximized(world, true);
    let [compact, ..] = world.shell.places_before[COMPACT];
    eventually("commands of the wide ribbon", || {
        let shown = shown_commands(world)?;
        let more = (shown > compact).then_some(());
        more.ok_or_else(|| format!("expected more than {compact} commands, got {shown}"))
    });
}
