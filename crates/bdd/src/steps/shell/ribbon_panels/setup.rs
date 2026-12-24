// SPDX-License-Identifier: GPL-2.0-only
//! Bring the ribbon into the state that a Given step describes.

use super::{
    checks::{check, holds},
    claims::{Claim, read},
    drive,
    view::RibbonView,
};
use crate::{steps::shell::shared as ops, world::BddWorld};
use cucumber::gherkin::Step;

/// Do what is missing for each claim of the step, then check the complete step.
pub(super) fn establish_step(world: &mut BddWorld, step: &Step) {
    let mut claims = read(&step.value).unwrap_or_else(|cause| panic!("{cause}"));
    claims.sort_by_key(order);
    ops::ensure_app_running(world);
    for claim in &claims {
        let view = RibbonView::read(world).expect("accessible widgets");
        if holds(world, &view, claim).is_err() {
            establish(world, claim);
        }
    }
    let list_is_wanted = claims.iter().any(needs_list);
    let view = RibbonView::read(world).expect("accessible widgets");
    if !list_is_wanted && view.list().is_some() {
        drive::close_selector(world);
    }
    check(world, &claims);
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
        Claim::Display(_) => 2,
        Claim::Dock(_) => 3,
        Claim::Panel(..) => 4,
        Claim::Area(..) => 5,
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
        Claim::Area(Some(panel), true) => drive::open_area(world, panel),
        Claim::Pinned(_) => drive::click_pin(world),
        Claim::List(true) => drive::open_selector(world),
        // The check behind this step tells what the ribbon has instead.
        _ => {}
    }
}
