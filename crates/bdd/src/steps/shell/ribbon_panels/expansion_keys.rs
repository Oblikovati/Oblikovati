// SPDX-License-Identifier: GPL-2.0-only
//! The user opens the additional commands with the key tips of the ribbon.

use super::{
    checks::check,
    claims::{Claim, Display},
    expansion_actions::in_area,
};
use crate::{
    steps::{
        expect,
        shell::{
            live_controls::{click_node, eventually, nodes},
            shared as ops,
        },
    },
    world::BddWorld,
};
use cucumber::{gherkin::Step, given, then, when};

const TIP: &str = "Key tip ";
const MODIFY: Claim = Claim::Area(Some("Modify"), true);

fn tips(world: &BddWorld) -> Vec<String> {
    let nodes = nodes(world).into_iter();
    nodes
        .filter_map(|it| it.name.strip_prefix(TIP).map(str::to_owned))
        .collect()
}

/// Wait until the ribbon shows the tip, then press its first key.
fn press_tip(world: &mut BddWorld, tip: &str) {
    expect_tip(world, tip);
    for key in tip.chars() {
        ops::tap_live_key(world, &key.to_string());
    }
}

fn expect_tip(world: &BddWorld, tip: &str) {
    eventually("key tip", || {
        let shown = tips(world);
        let is_there = shown.iter().any(|it| it == tip).then_some(());
        is_there.ok_or_else(|| format!("expected {tip:?}, got {shown:?}"))
    });
}

fn expect_no_tips(world: &BddWorld) {
    eventually("key tips", || {
        let shown = tips(world);
        let none = shown.is_empty().then_some(());
        none.ok_or_else(|| format!("expected none, got {shown:?}"))
    });
}

fn press_tips(world: &mut BddWorld, tips: &[&str]) {
    ops::tap_live_key(world, "Alt");
    for tip in tips {
        press_tip(world, tip);
    }
}

#[given("the 3D Model Modify additional command area is open using Alt, \"M\", and \"Y\"")]
fn modify_is_open(world: &mut BddWorld) {
    super::drive::show_tab(world, "3D Model");
    open_modify(world);
}

#[when("the user presses Alt, then M, then Y")]
fn open_modify(world: &mut BddWorld) {
    press_tips(world, &["M", "Y"]);
    check(world, &[MODIFY]);
}

#[when("the user presses Alt, then S, then D")]
fn open_create(world: &mut BddWorld) {
    press_tips(world, &["S", "D"]);
}

#[when("the user presses Alt and then \"M\"")]
fn show_model_tips(world: &mut BddWorld) {
    press_tips(world, &["M"]);
}

#[when("the user presses \"Y\"")]
fn press_y(world: &mut BddWorld) {
    press_tip(world, "Y");
}

#[then("the 3D Model ribbon displays command key tips")]
fn model_has_tips(world: &mut BddWorld) {
    check(world, &[Claim::Tab("3D Model", true)]);
    expect_tip(world, "Y");
}

#[then("the Modify additional command area opens with key tips for its commands")]
#[then("the Modify additional command area remains visible with keyboard tips displayed")]
#[then("the additional command area and its key tips remain visible")]
#[given("its command key tips are visible")]
#[then("its command key tips are visible")]
fn area_has_tips(world: &mut BddWorld) {
    check(world, &[MODIFY]);
    let _ = in_area(world, "Move Bodies");
    expect_tip(world, "OD");
}

#[then("the additional command area closes and keyboard tips disappear")]
#[then("the additional command area and key tips close")]
#[then("the keyboard tips and Modify additional command area close")]
fn area_and_tips_close(world: &mut BddWorld) {
    check(world, &[Claim::Area(None, false)]);
    expect_no_tips(world);
}

#[given("the full 3D Model ribbon is displayed with the Modify area closed")]
#[given("the Modify additional-command area is unpinned and closed")]
#[given("the Modify additional command area is unpinned")]
fn modify_is_closed(world: &mut BddWorld) {
    let claims = vec![
        Claim::Tab("3D Model", true),
        Claim::Display(Display::Full),
        Claim::Area(None, false),
    ];
    super::setup::establish_claims(world, claims);
}

#[then("the part remains visible without applying the preview")]
fn move_is_not_done(world: &mut BddWorld) {
    expect::panel_open(world, &["Move Bodies"], false);
    expect::browser_rows(world, &["Move Bodies1"], false);
    expect::solid_visible(world);
}

#[given("\"Shell\" appears in the main area of the 3D Model \"Modify\" panel")]
#[given("Shell is in the Modify main panel")]
#[given("the full 3D Model ribbon shows Shell in the Modify main panel")]
fn shell_is_on_ribbon(world: &mut BddWorld, step: &Step) {
    let claims = vec![Claim::Tab("3D Model", true), Claim::Display(Display::Full)];
    super::setup::establish_claims(world, claims);
    let view = super::view::RibbonView::read(world).expect("accessible widgets");
    let there = view.ribbon_buttons().iter().any(|it| it.name == "Shell");
    assert!(there, "{:?}: expected Shell on the ribbon", step.value);
}

/// The pinned parts have different names for their first extrusion.
pub(super) fn extrusion_row(world: &BddWorld) -> Result<crate::a11y::A11yNode, String> {
    let nodes = nodes(world);
    let is_row = |it: &&crate::a11y::A11yNode| {
        it.role == "tree item" && ["Extrude1", "Extrusion1"].contains(&&*it.name)
    };
    let found = nodes.iter().find(is_row).cloned();
    found.ok_or_else(|| "expected the row of the extrusion".into())
}

#[when("the user selects the extrusion in the model browser")]
fn choose_extrusion(world: &mut BddWorld) {
    let row = eventually("model browser", || extrusion_row(world));
    click_node(world, &row);
}

#[then("the extrusion is selected in the browser")]
fn extrusion_is_chosen(world: &mut BddWorld) {
    eventually("row of the extrusion", || {
        let row = extrusion_row(world)?;
        let message = || format!("expected it selected, got {row:?}");
        row.checked.then_some(()).ok_or_else(message)
    });
}
