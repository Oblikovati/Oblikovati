// SPDX-License-Identifier: GPL-2.0-only
//! Bring the ribbon into the state that a Given step describes.

use super::{
    checks::{check, holds, remember_again},
    claims::{Claim, Display, read},
    drive,
    view::RibbonView,
};
use crate::{
    steps::shell::{live_controls::click, shared as ops},
    world::BddWorld,
};
use cucumber::gherkin::Step;

const DOUBLE_CLICK: std::time::Duration = std::time::Duration::from_millis(700);

/// Do what is missing for each claim of the step, then check the complete step.
pub(super) fn establish_step(world: &mut BddWorld, step: &Step) {
    let claims = read(&step.value).unwrap_or_else(|cause| panic!("{cause}"));
    establish_claims(world, claims);
}

pub(super) fn establish_claims(world: &mut BddWorld, mut claims: Vec<Claim>) {
    claims.sort_by_key(order);
    let named = claims.iter().find_map(|it| match it {
        Claim::Panel(name, true) => Some(*name),
        _ => None,
    });
    for claim in &mut claims {
        if let Claim::Area(panel @ None, _) = claim {
            *panel = named;
        }
    }
    ops::ensure_app_running(world);
    let start = RibbonView::read(world).expect("accessible widgets");
    if start.display() == Display::Tabs && !claims.iter().any(|it| matches!(it, Claim::Display(_)))
    {
        establish_marks(world, &mut claims);
    }
    for claim in &claims {
        let view = RibbonView::read(world).expect("accessible widgets");
        if holds(world, &view, claim).is_err() {
            establish(world, claim);
        }
    }
    if claims.contains(&Claim::Temporary(true)) {
        open_temporary(world, &claims);
    }
    let list_is_wanted = claims.iter().any(needs_list);
    let view = RibbonView::read(world).expect("accessible widgets");
    if !list_is_wanted && view.list().is_some() {
        drive::close_menus(world);
    }
    check(world, &claims);
    // The user sees this ribbon first; the ribbon before these claims is not part of the scenario.
    remember_again(world);
}

/// A click on the tab in front, or on a small panel, shows the commands for a short time.
fn open_temporary(world: &mut BddWorld, claims: &[Claim]) {
    // A second click on the tab in this time is a double-click, which restores the full ribbon.
    std::thread::sleep(DOUBLE_CLICK);
    let view = RibbonView::read(world).expect("accessible widgets");
    if view.named("Temporary ribbon panel").is_some() {
        return;
    }
    let panel = claims.iter().find_map(|it| match it {
        Claim::Panel(name, true) => Some(*name),
        _ => None,
    });
    match (view.display(), panel) {
        (Display::Tabs, _) => {
            let tab = view.tab().expect("a ribbon tab in front").to_owned();
            click(world, "tab", &tab);
        }
        (_, Some(panel)) => click(world, "button", &format!("{panel} panel")),
        (display, None) => panic!("expected a panel to open on a ribbon with {display:?}"),
    }
    check(world, &[Claim::Temporary(true)]);
}

/// A ribbon of tabs shows no panels, thus the marks of Show Panels tell about them.
fn establish_marks(world: &mut BddWorld, claims: &mut Vec<Claim>) {
    for claim in claims.iter() {
        if let Claim::Panel(name, on) = claim {
            drive::set_panel(world, name, *on);
            drive::close_menus(world);
        }
    }
    claims.retain(|it| !matches!(it, Claim::Panel(..)));
}

fn needs_list(claim: &Claim) -> bool {
    matches!(
        claim,
        Claim::List(true) | Claim::Checked(..) | Claim::Listed(..)
    )
}

/// The tab decides which panels there are, and the open list closes with each other click.
fn order(claim: &Claim) -> u8 {
    match claim {
        Claim::Part => 0,
        Claim::Tab(..) => 1,
        // A ribbon at a side has no display control.
        Claim::Dock(_) => 2,
        Claim::Display(_) => 3,
        Claim::Panel(..) => 4,
        Claim::Temporary(_) | Claim::Area(..) => 5,
        Claim::Pinned(_) => 6,
        Claim::List(_) => 7,
        _ => 8,
    }
}

fn establish(world: &mut BddWorld, claim: &Claim) {
    match claim {
        Claim::Part => ops::ensure_live_part(world),
        Claim::Tab(tab, true) => drive::show_tab(world, tab),
        Claim::Display(display) => drive::set_display(world, *display),
        Claim::Dock(dock) => drive::set_dock(world, *dock),
        Claim::Panel(name, on) | Claim::Checked(name, on) => drive::set_panel(world, name, *on),
        Claim::Area(Some(panel), true) => {
            drive::open_area(world, panel);
            check(world, &[Claim::Area(Some(panel), true)]);
        }
        Claim::Pinned(on) => {
            let current = crate::steps::shell::live_controls::eventually("pin state", || {
                RibbonView::read(world)?.is_pinned()
            });
            if current != *on {
                drive::click_pin(world);
            }
            check(world, &[Claim::Pinned(*on)]);
        }
        Claim::List(true) => drive::open_selector(world),
        // The check behind this step tells what the ribbon has instead.
        _ => {}
    }
}
