// SPDX-License-Identifier: GPL-2.0-only
//! The user works with the model and with a sketch while the ribbon is small.

use super::{
    checks::check,
    claims::{Claim, Display},
    docked_groups::expect_blue,
    drive, setup,
    view::RibbonView,
};
use crate::{
    steps::{
        expect,
        shell::{
            live_controls::{await_control, click, click_node, eventually},
            shared as ops,
        },
    },
    world::BddWorld,
};
use cucumber::{gherkin::Step, given, then, when};

#[given("a part with an editable sketch is active in the MCAD Software")]
#[given("a part has an active editable sketch in the MCAD Software")]
#[given("an existing sketch is being edited in the MCAD Software")]
fn sketch_is_edited(world: &mut BddWorld) {
    check(world, &[Claim::Part, Claim::Sketch(true)]);
}

#[given("the Home workspace is available as a document tab")]
fn home_has_tab(world: &mut BddWorld) {
    let _ = await_control(world, "tab", "Home");
}

#[given("a part containing a solid block is active in the MCAD Software")]
fn part_has_block(world: &mut BddWorld) {
    check(world, &[Claim::Part]);
    expect::solid_visible(world);
}

const WIDE: i16 = 1400;

#[given("a part document is open in the MCAD Software at a wide desktop width")]
fn part_in_wide_window(world: &mut BddWorld) {
    ops::ensure_live_part(world);
    let full = Claim::Display(Display::Full);
    setup::establish_claims(world, vec![Claim::Part, full]);
    let [_, _, width, _] = world.window_bounds().expect("main window");
    assert!(width >= WIDE, "window: expected {WIDE} points, got {width}");
}

#[then("the View ribbon shows compact buttons for Visibility, Appearance, Windows and Navigate")]
fn view_has_small_panels(world: &mut BddWorld) {
    let small = Claim::Display(Display::Buttons);
    check(world, &[Claim::Tab("View", true), small]);
    for panel in ["Visibility", "Appearance", "Windows", "Navigate"] {
        let _ = await_control(world, "button", &format!("{panel} panel"));
    }
}

#[then("the Options panel button is highlighted")]
#[then("the Options panel button remains highlighted")]
fn options_is_blue(world: &mut BddWorld) {
    check(world, &[Claim::Temporary(true)]);
    expect_blue(world, "Options");
}

/// The panel has its own title at the bottom, and the ribbon has a button with the same name.
#[when("the user clicks the Options title at the bottom of that panel")]
fn click_title_in_panel(world: &mut BddWorld) {
    let title = eventually("title in the open panel", || {
        let view = RibbonView::read(world)?;
        let found = view
            .in_open_panel()
            .into_iter()
            .rfind(|it| ["Options", "Options panel"].contains(&&*it.name));
        found
            .cloned()
            .ok_or_else(|| "expected the title Options".into())
    });
    click_node(world, &title);
}

#[when("the user clicks a face of the part outside the panel")]
fn click_face(world: &mut BddWorld) {
    let face = drive::face_of_block(world);
    world.click_at(face).expect("click a face");
}

#[when("the user selects Done in the Measure panel")]
fn finish_measure(world: &mut BddWorld) {
    expect::panel_open(world, &["Measure"], true);
    click(world, "button", "Done");
}

const PROBES: usize = 24;

/// A small panel has its picture in the upper half, and its name with the arrow in the lower one.
#[then(
    "compacted groups render as icon-and-label buttons with a dropdown indicator rather than blank placeholder boxes"
)]
fn small_panels_have_pictures(world: &mut BddWorld) {
    let view = drive::view(world);
    let buttons = view.ribbon_buttons().into_iter();
    let small = buttons.filter(|it| it.name.ends_with(" panel"));
    let places: Vec<_> = small.filter_map(|it| it.bounds).collect();
    assert!(!places.is_empty(), "expected a panel as a button");
    let pictures = crate::steps::drawing::frame_probe::pictures_at(world, &places, PROBES);
    for (picture, place) in pictures.iter().zip(&places) {
        let (upper, lower) = picture.split_at(PROBES * PROBES / 2);
        for half in [upper, lower] {
            let back = half[0];
            let drawn = half.iter().filter(|it| **it != back).count();
            assert!(drawn > PROBES / 4, "button {place:?}: {drawn} drawn points");
        }
    }
}

/// The view shows the chosen model in the selection color; without a selection it is grey.
#[then("its geometry is highlighted in the viewport")]
fn geometry_has_color(world: &mut BddWorld, step: &Step) {
    // The selection colors the edges; this area has the lowest edge of the left face.
    let [x, y] = crate::steps::part::part_viewport_center(world);
    let area = [x - 260, y + 10, 160, 90];
    let is_colored = |[red, green, blue]: &&[u8; 3]| {
        *green > red.saturating_add(50) && *blue > red.saturating_add(50)
    };
    eventually("color of the model", || {
        let picture =
            crate::steps::drawing::frame_probe::pictures_at(world, &[area], 160).remove(0);
        let count = picture.iter().filter(is_colored).count();
        let message = || {
            format!(
                "{:?}: expected 20 or more points of an edge in the selection color, got {count}",
                step.value
            )
        };
        (count >= 20).then_some(()).ok_or_else(message)
    });
}

#[then("the active part remains visible")]
fn part_is_visible(world: &mut BddWorld) {
    check(world, &[Claim::Part]);
    let client = world.client().expect("wire client");
    let bodies = client.body().list(&Default::default()).expect("body.list");
    // A part that has only a sketch has no body to show.
    if bodies.bodies.is_some_and(|it| !it.is_empty()) {
        expect::solid_visible(world);
    }
}
