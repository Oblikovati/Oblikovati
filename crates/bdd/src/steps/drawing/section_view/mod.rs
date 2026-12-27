// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for `features/drawing/section-view/section-view.feature` (#4434).

mod edit_steps;
mod steps;

use crate::{
    steps::{
        drawing::{
            frame_probe::upright_line_part,
            helpers::{
                click_menu_item_live, list_views, refresh_drawing_state, right_click_until_widget,
                sheet_mm_to_screen,
            },
            view_ui::{
                PREVIEW, marks, middle, start_view_command, view_of_kind, view_on_screen,
                wait_for_marks,
            },
        },
        expect,
    },
    world::BddWorld,
};

const PANEL: &str = "Section View";
const START: &str = "Select a view or view sketch";
const ENDS: &str = "Select the section line endpoints";
const MORE: &str = "Select additional points or right-click and choose Continue";
const PLACE: &str = "Select view location";
/// The letter at the two ends of the line of the first section.
const LETTER: &str = "A";
/// Half the length of the cutting line, and the place of the section from the parent.
const HALF_LINE_MM: f64 = 30.0;
const RIGHT_MM: f64 = 90.0;
/// A chain line has gaps, and the paper has none of its ink.
const SHOWN_PART: f64 = 0.5;
const HIDDEN_PART: f64 = 0.2;

/// A point of the cutting line, from the middle of the parent.
fn on_line(world: &BddWorld, up_mm: f64) -> [i16; 2] {
    let base = view_of_kind(world, "base");
    sheet_mm_to_screen(world, [base.center_xmm, base.center_ymm + up_mm])
}

fn click(world: &mut BddWorld, at: [i16; 2]) {
    let clicked = world.click_at(at);
    clicked.unwrap_or_else(|cause| panic!("click the sheet at {at:?}: {cause}"));
}

fn click_parent(world: &mut BddWorld) {
    let parent = view_of_kind(world, "base").name;
    let at = middle(view_on_screen(world, &parent));
    click(world, at);
}

fn draw_line(world: &mut BddWorld) {
    for up_mm in [HALF_LINE_MM, -HALF_LINE_MM] {
        let at = on_line(world, up_mm);
        click(world, at);
    }
    expect::status(world, &[MORE]);
}

fn choose_continue(world: &mut BddWorld) {
    let at = on_line(world, 0.0);
    right_click_until_widget(world, at, "Continue");
    click_menu_item_live(world, "Continue");
}

/// The panel of a new section, after the user drew its line.
pub(crate) fn open_section_panel(world: &mut BddWorld) {
    start_view_command(world, "Section");
    expect::status(world, &[START]);
    click_parent(world);
    expect::status(world, &[ENDS]);
    draw_line(world);
    choose_continue(world);
    expect::panel_open(world, &[PANEL], true);
    expect::status(world, &[PLACE]);
}

pub(crate) fn place_section(world: &mut BddWorld) {
    let base = view_of_kind(world, "base");
    let place = [base.center_xmm + RIGHT_MM, base.center_ymm];
    let at = sheet_mm_to_screen(world, place);
    click(world, at);
    expect::panel_open(world, &[PANEL], false);
    refresh_drawing_state(world);
    assert_eq!(list_views(world).len(), 2, "the parent and its section");
}

/// The part of the cutting line with ink between two heights of the parent.
fn inked_line(world: &mut BddWorld, [top_mm, bottom_mm]: [f64; 2]) -> f64 {
    let top = on_line(world, top_mm);
    let bottom = on_line(world, bottom_mm)[1];
    upright_line_part(world, top, bottom)
}

/// The sheet shows the entire line, with a letter at each end on the same side.
fn assert_lettered_line(world: &mut BddWorld) {
    let letters = wait_for_marks(world, LETTER, 2);
    let line = on_line(world, 0.0)[0];
    let sides = letters.iter().map(|at| (middle(*at)[0] - line).signum());
    let sides: Vec<_> = sides.collect();
    assert!(
        sides[0] == sides[1] && sides[0] != 0,
        "the letters: {letters:?}"
    );
    let part = inked_line(world, [HALF_LINE_MM, -HALF_LINE_MM]);
    assert!(part >= SHOWN_PART, "the cutting line: {part:.2} is shown");
}

fn assert_no_preview(world: &BddWorld) {
    assert_eq!(marks(world, PREVIEW), Vec::<[i16; 4]>::new());
    assert_eq!(marks(world, LETTER), Vec::<[i16; 4]>::new());
}
