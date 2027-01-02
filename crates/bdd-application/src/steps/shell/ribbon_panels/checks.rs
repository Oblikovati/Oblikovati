// SPDX-License-Identifier: GPL-2.0-only
//! Compare the claims of a step with the live ribbon.

use super::{
    claims::{Claim, Dock, read},
    drive,
    view::{Place, RibbonView},
};
use crate::{
    steps::shell::{live_controls::eventually, live_shell::active_document_type},
    world::BddWorld,
};
use cucumber::gherkin::Step;

/// The pointer and the scale of the text round a place to one or two points.
const ROUNDING: i16 = 3;

/// The name of the first place of the complete ribbon.
pub(super) const RIBBON: &str = "ribbon";

/// Wait until each claim of the step is true at one time.
pub(super) fn check_step(world: &mut BddWorld, step: &Step) {
    let claims = read(&step.value).unwrap_or_else(|cause| panic!("{cause}"));
    let tells_list = step.value.starts_with("Show Panels marks");
    if !tells_list && !needs_other_look(world, &claims) {
        return check(world, &claims);
    }
    drive::open_show_panels(world);
    check(world, &claims);
    drive::close_menus(world);
}

/// The context menu closes with each choice, thus a user opens it again to see the marks.
fn needs_other_look(world: &BddWorld, claims: &[Claim]) -> bool {
    let marks = claims.iter().any(|it| matches!(it, Claim::Checked(..)));
    let says_open = claims.iter().any(|it| matches!(it, Claim::List(_)));
    let view = RibbonView::read(world).expect("accessible widgets");
    marks && !says_open && view.list().is_none()
}

pub(super) fn check(world: &mut BddWorld, claims: &[Claim]) {
    eventually("ribbon", || {
        let view = RibbonView::read(world)?;
        claims
            .iter()
            .try_for_each(|claim| holds(world, &view, claim))
    });
}

pub(super) fn holds(world: &BddWorld, view: &RibbonView, claim: &Claim) -> Result<(), String> {
    match claim {
        Claim::Checked(name, on) => same("mark", name, view.row(name)?.checked, *on),
        // A small ribbon always has the buttons, thus "closes" tells about the open panel.
        Claim::Panel(name, false) if view.temporary_shows(name) == Some(false) => Ok(()),
        Claim::Panel(name, there) => panel_there(view, name, *there),
        Claim::Before(first, second) => before(view, first, second),
        Claim::Between(first, own, last) => between(view, [first, own, last]),
        Claim::List(open) => same("panel list", "open", view.list().is_some(), *open),
        Claim::Listed(name, there) if view.list().is_none() => panel_there(view, name, *there),
        Claim::Listed(name, there) => same("row", name, view.row(name).is_ok(), *there),
        Claim::EachRowChecked => {
            let rows = view.list().ok_or("panel list: expected it to be open")?;
            let clear = rows.iter().find(|it| !it.checked).map(|it| &*it.name);
            equal("row without a mark", clear, None)
        }
        Claim::OwnPanelsListed => {
            let panels = view.panels().into_iter();
            let mut others = panels.filter(|it| it.0 != "Exit");
            others.try_for_each(|(name, _)| view.row(name).map(|_| ()))?;
            same("panel list", "open", view.list().is_some(), true)
        }
        Claim::DisplayMenu(open) => {
            let row = view.named("Minimize to Tabs");
            same("display menu", "open", row.is_some(), *open)
        }
        Claim::PinThere => view.is_pinned().map(|_| ()),
        Claim::Menu(open) => same("context menu", "open", view.has_context_menu(), *open)
            .map_err(|cause| format!("{cause}; menus: {:?}", view.menu_rows())),
        Claim::Area(panel, open) => below(view, *panel, "additional commands", *open),
        Claim::Strip(panel, there) => below(view, *panel, "title strip", *there),
        Claim::Pinned(on) => same("pin", "on", view.is_pinned()?, *on),
        Claim::Temporary(open) => {
            let shown = view.named("Temporary ribbon panel").is_some();
            same("temporary ribbon", "open", shown, *open)
        }
        Claim::Tab(name, front) => same("tab in front", name, view.tab() == Some(*name), *front),
        Claim::Display(wanted) => equal("display of the ribbon", view.display(), *wanted),
        Claim::Dock(Dock::Side) => {
            let side = [Dock::Left, Dock::Right].contains(&view.dock()?);
            same("ribbon", "at a side", side, true)
        }
        Claim::Dock(wanted) => equal("place of the ribbon", view.dock()?, *wanted),
        Claim::Reflow => moved_up(world, view),
        Claim::InPlace(name) => in_place(world, view, name),
        Claim::AllInPlace => {
            let mut panels = view.panels().into_iter();
            panels.try_for_each(|(name, _)| in_place(world, view, name))
        }
        Claim::Moved(name, side) => {
            shift(world, view, name).and_then(|[by, _]| equal(name, by.signum(), *side))
        }
        Claim::OthersStay => others_stay(world, view),
        Claim::Part => {
            let kind = active_document_type(world);
            equal("active document", kind.as_deref(), Some("part"))
        }
        Claim::Sketch(edited) => {
            // The Sketch tab shows a grey button when no sketch is in edit.
            let finish = view.named("Finish Sketch").is_some_and(|it| it.enabled);
            same("sketch", "edited", finish, *edited)
        }
        Claim::Home => {
            let tab = view
                .nodes
                .iter()
                .find(|it| it.role == "tab" && it.name == "Home");
            same("tab", "Home", tab.is_some_and(|it| it.checked), true)
        }
    }
}

fn same(what: &str, name: &str, got: bool, wanted: bool) -> Result<(), String> {
    let good = (got == wanted).then_some(());
    good.ok_or_else(|| format!("{what} {name:?}: expected {wanted}, got {got}"))
}

fn equal<T: PartialEq + std::fmt::Debug>(what: &str, got: T, wanted: T) -> Result<(), String> {
    let good = (got == wanted).then_some(());
    good.ok_or_else(|| format!("{what}: expected {wanted:?}, got {got:?}"))
}

fn panel_there(view: &RibbonView, name: &str, there: bool) -> Result<(), String> {
    let names: Vec<_> = view.panels().iter().map(|it| it.0).collect();
    let good = (names.contains(&name) == there).then_some(());
    good.ok_or_else(|| format!("panel {name:?} on the ribbon: expected {there}, got {names:?}"))
}

fn before(view: &RibbonView, first: &str, second: &str) -> Result<(), String> {
    let names: Vec<_> = view.panels().iter().map(|it| it.0).collect();
    let at = |name: &str| names.iter().position(|it| *it == name);
    let good = at(first).zip(at(second)).is_some_and(|(a, b)| a + 1 == b);
    let good = good.then_some(());
    good.ok_or_else(|| {
        format!("panels: expected {first:?} directly before {second:?}, got {names:?}")
    })
}

fn between(view: &RibbonView, order: [&str; 3]) -> Result<(), String> {
    let names: Vec<_> = view.panels().iter().map(|it| it.0).collect();
    let at = order.map(|name| names.iter().position(|it| *it == name));
    let good = at[0].is_some() && at.is_sorted();
    let good = good.then_some(());
    good.ok_or_else(|| format!("panels: expected the order {order:?}, got {names:?}"))
}

fn below(view: &RibbonView, panel: Option<&str>, what: &str, there: bool) -> Result<(), String> {
    let name = format!("{} {what}", panel.unwrap_or("any"));
    same("window", &name, view.below(panel, what).is_some(), there)
}

/// The panels take the room of a panel that went away, or give room to a new one.
fn moved_up(world: &BddWorld, view: &RibbonView) -> Result<(), String> {
    let panels = view.panels();
    let first = |name: &str| world.shell.places_before.get(&key(name)).copied();
    let moved = |(name, now): &(&str, Place)| {
        let far =
            |axis: usize| first(name).is_some_and(|it| (it[axis] - now[axis]).abs() > ROUNDING);
        far(0) || far(1)
    };
    let good = panels.iter().any(moved) != last_panel_went(world, view);
    let good = good.then_some(());
    good.ok_or_else(|| format!("ribbon: expected the panels at new places, got {panels:?}"))
}

/// The last panel of the ribbon has none behind it that can move into its room.
fn last_panel_went(world: &BddWorld, view: &RibbonView) -> bool {
    let first = world.shell.places_before.iter();
    let first: Vec<_> = first
        .filter_map(|(name, at)| Some((name.strip_prefix("ribbon panel ")?, *at)))
        .collect();
    let gone = first.iter().filter(|(name, _)| view.panel(name).is_none());
    let mut gone = gone.map(|(_, at)| *at).peekable();
    gone.peek().is_some() && gone.all(|at| !first.iter().any(|(_, it)| is_behind(*it, at)))
}

fn is_behind(place: Place, other: Place) -> bool {
    [0, 1]
        .iter()
        .any(|axis| place[*axis] - other[*axis] > ROUNDING)
}

fn key(panel: &str) -> String {
    format!("ribbon panel {panel}")
}

/// Keep the first place of each panel, before a step changes the ribbon.
pub(super) fn remember(world: &mut BddWorld) {
    let view = RibbonView::read(world).expect("accessible widgets");
    let places = &mut world.shell.places_before;
    if places.keys().any(|name| name.starts_with("ribbon panel ")) {
        return;
    }
    places.extend(view.panels().into_iter().map(|(name, at)| (key(name), at)));
    let ribbon = view.named("Ribbon").and_then(|it| it.bounds);
    places.extend(ribbon.map(|at| (RIBBON.to_owned(), at)));
}

/// Use the places of the panels now as the first places.
pub(super) fn remember_again(world: &mut BddWorld) {
    let places = &mut world.shell.places_before;
    places.retain(|name, _| name != RIBBON && !name.starts_with("ribbon panel "));
    remember(world);
}

/// The distance that a panel is from its first place, in points; a small one is zero.
fn shift(world: &BddWorld, view: &RibbonView, name: &str) -> Result<[i16; 2], String> {
    let first: Option<Place> = world.shell.places_before.get(&key(name)).copied();
    let first = first.ok_or_else(|| format!("panel {name:?}: expected it on the first ribbon"))?;
    let now = view.panel(name);
    let now = now.ok_or_else(|| format!("panel {name:?}: expected it on the ribbon"))?;
    let by = [now[0] - first[0], now[1] - first[1]];
    Ok(by.map(|by| if by.abs() <= ROUNDING { 0 } else { by }))
}

fn in_place(world: &BddWorld, view: &RibbonView, name: &str) -> Result<(), String> {
    shift(world, view, name).and_then(|by| equal(name, by, [0, 0]))
}

/// All panels of the first ribbon are there, without the ones that the scenario hid itself.
fn others_stay(world: &BddWorld, view: &RibbonView) -> Result<(), String> {
    let first = world.shell.places_before.keys();
    let names = first.filter_map(|it| it.strip_prefix("ribbon panel "));
    let hidden = &world.shell.rows_in_hand;
    let mut kept = names.filter(|name| !hidden.iter().any(|it| it == name));
    let gone = kept.find(|name| view.panel(name).is_none());
    gone.map_or(Ok(()), |name| panel_there(view, name, true))
}
