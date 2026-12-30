// SPDX-License-Identifier: GPL-2.0-only
//! Move the Customize dialog and change its size with the pointer.

use super::{
    drive,
    view::{CustomizeView, check},
};
use crate::world::BddWorld;
use cucumber::{then, when};

const DIALOG: &str = "dialog at the first opening";
const LAST: &str = "dialog before the last action";
const ROWS: &str = "rows before the last action";
const STEPS: usize = 12;
/// The pointer rounds the place of a window to one point.
const ROUNDING: i16 = 2;

fn place(world: &BddWorld) -> [i16; 4] {
    let view = CustomizeView::read(world).expect("Customize dialog");
    view.dialog.bounds.expect("a dialog with an area")
}

fn saved(world: &BddWorld, name: &str) -> [i16; 4] {
    let found = world.shell.places_before.get(name).copied();
    found.unwrap_or_else(|| panic!("{name}: expected a step that saves it"))
}

fn save(world: &mut BddWorld) {
    let now = place(world);
    let view = CustomizeView::read(world).expect("Customize dialog");
    let rows = i16::try_from(view.source_on_screen().len()).expect("a small number of rows");
    let places = &mut world.shell.places_before;
    places.entry(DIALOG.to_owned()).or_insert(now);
    places.insert(LAST.to_owned(), now);
    places.insert(ROWS.to_owned(), [rows; 4]);
}

fn drag(world: &mut BddWorld, from: [i16; 2], by: [i16; 2]) {
    let to = [from[0] + by[0], from[1] + by[1]];
    world
        .drag_between(from, to, STEPS)
        .expect("drag the dialog");
}

#[when("the user drags the dialog title bar to another visible position")]
fn move_dialog(world: &mut BddWorld) {
    save(world);
    let [x, y, width, _] = place(world);
    drag(world, [x + width / 3, y + 10], [-60, 40]);
}

#[then("the dialog moves to the new position")]
#[then("the dialog reopens at the moved position")]
fn dialog_moved(world: &mut BddWorld) {
    let [x, y, width, height] = saved(world, DIALOG);
    check(world, "place of the dialog", |view| {
        let now = view.dialog.bounds.ok_or("expected a dialog with an area")?;
        near(now, [x - 60, y + 40, width, height])
    });
}

fn near(now: [i16; 4], wanted: [i16; 4]) -> Result<(), String> {
    let far = now
        .iter()
        .zip(wanted)
        .any(|(a, b)| (a - b).abs() > ROUNDING);
    if far {
        Err(format!("expected {wanted:?}, got {now:?}"))
    } else {
        Ok(())
    }
}

fn resize(world: &mut BddWorld, by: [i16; 2]) {
    save(world);
    let [x, y, width, height] = place(world);
    drag(world, [x + width - 4, y + height - 4], by);
}

#[when("the user drags the lower-right dialog corner outward")]
fn grow(world: &mut BddWorld) {
    resize(world, [90, 70]);
}

#[when("the user drags the lower-right dialog corner inward")]
fn shrink(world: &mut BddWorld) {
    resize(world, [-90, -70]);
}

/// The list and the dialog change in the same direction: 1 to grow, -1 to shrink.
fn expect_change(world: &BddWorld, direction: i16) {
    let old = saved(world, LAST);
    let [old_rows, ..] = saved(world, ROWS);
    check(world, "size of the dialog", |view| {
        let now = view.dialog.bounds.ok_or("expected a dialog with an area")?;
        let rows = i16::try_from(view.source_on_screen().len()).map_err(|e| e.to_string())?;
        let wide = (now[2] - old[2]) * direction > 0;
        let tall = (now[3] - old[3]) * direction > 0;
        let listed = (rows - old_rows) * direction > 0;
        let good = (wide && tall && listed).then_some(());
        good.ok_or_else(|| format!("before {old:?} {old_rows} rows, now {now:?} {rows} rows"))
    });
}

#[then("the dialog and both command lists become wider and taller")]
#[then("the dialog and its command lists become wider and taller")]
#[then("more available-command rows are visible")]
fn grew(world: &mut BddWorld) {
    expect_change(world, 1);
}

#[then("the dialog and both command lists become smaller")]
fn shrank(world: &mut BddWorld) {
    expect_change(world, -1);
}

#[then("the dialog reopens at its default size")]
fn default_size(world: &mut BddWorld) {
    drive::wait_open(world);
    let [_, _, width, height] = saved(world, DIALOG);
    check(world, "size of the dialog", |view| {
        let now = view.dialog.bounds.ok_or("expected a dialog with an area")?;
        near(now, [now[0], now[1], width, height])
    });
}
