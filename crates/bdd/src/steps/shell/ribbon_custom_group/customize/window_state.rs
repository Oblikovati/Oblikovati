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

const COMPACT: &str = "commands and open panels in the compact ribbon";

/// The commands and the open panels in the row of the ribbon. The names of the open panels are below
/// the commands; a panel as a button has its name also as the title, and it shows no command.
fn row_content(nodes: &[A11yNode], tabs: i16) -> Result<[i16; 2], String> {
    let is_title = |it: &&A11yNode| it.role == "label" && it.name.ends_with(" panel");
    let titles: Vec<i16> = nodes
        .iter()
        .filter(is_title)
        .filter_map(|it| it.center().map(|[_, y]| y))
        .collect();
    let bottom = *titles.iter().min().ok_or("expected an open ribbon panel")?;
    let is_panel = |name: &str| nodes.iter().any(|it| it.name == format!("{name} panel"));
    let is_command = |it: &&A11yNode| {
        let in_row = it.center().is_some_and(|[_, y]| y > tabs && y < bottom);
        let is_other = it.name == "▼" || it.name.ends_with(" panel") || is_panel(&it.name);
        it.role == "button" && in_row && !is_other
    };
    let commands = nodes.iter().filter(is_command).count();
    let panels = titles.iter().filter(|y| **y == bottom).count();
    let small = |count: usize| i16::try_from(count).map_err(|cause| cause.to_string());
    Ok([small(commands)?, small(panels)?])
}

fn shown_in_ribbon(world: &BddWorld) -> Result<[i16; 2], String> {
    let tabs = center(&control(world, "tab", "3D Model")?)[1];
    row_content(&world.query_widgets()?, tabs)
}

#[given("the 3D Model ribbon is compact after regrouping the Plane choices")]
fn ribbon_is_compact(world: &mut BddWorld) {
    ops::ensure_live_part(world);
    expect_maximized(world, false);
    show_ribbon_tab(world, "3D Model");
    plane::regroup(world);
    let [commands, panels] = eventually("commands of the ribbon", || shown_in_ribbon(world));
    let places = &mut world.shell.places_before;
    places.insert(COMPACT.to_owned(), [commands, panels, 0, 0]);
}

#[when("the user double-clicks the application title bar to change the window state")]
fn change_window_state(world: &mut BddWorld) {
    double_click_bar(world);
}

#[then("the ribbon reflows to show more command labels and panels")]
fn ribbon_shows_more(world: &mut BddWorld) {
    expect_maximized(world, true);
    let [commands, panels, ..] = world.shell.places_before[COMPACT];
    eventually("commands of the wide ribbon", || {
        let wide = shown_in_ribbon(world)?;
        let more = wide[0] > commands && wide[1] > panels;
        let message = || {
            format!(
                "expected more than {commands} commands in more than {panels} panels, got {wide:?}"
            )
        };
        more.then_some(()).ok_or_else(message)
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    fn node(role: &str, name: &str, y: i16) -> A11yNode {
        A11yNode {
            role: role.into(),
            name: name.into(),
            bounds: Some([10, y, 20, 10]),
            enabled: true,
            checked: false,
            focused: false,
            value: String::new(),
            modal: false,
        }
    }

    /// The row has one open panel and one panel as a button, which has a flyout below it.
    #[test]
    fn a_flyout_and_the_names_of_panels_are_not_commands_of_the_row() {
        let nodes = [
            node("button", "Extrude", 50),
            node("button", "▼", 50),
            node("label", "Create panel", 90),
            node("button", "Work Features", 50),
            node("button", "Work Features panel", 50),
            node("button", "Plane", 120),
            node("label", "Work Features panel", 160),
        ];
        assert_eq!(row_content(&nodes, 20), Ok([1, 1]));
    }

    #[test]
    fn a_ribbon_without_an_open_panel_is_refused() {
        assert!(row_content(&[node("button", "Extrude", 50)], 20).is_err());
    }
}
