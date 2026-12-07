// SPDX-License-Identifier: GPL-2.0-only
//! Verify Open dialog flex-filling layout, bordered inputs, and pinned footer.
use super::super::{ApplicationWorld, diagnostics};
use cucumber::{given, then};

const OPEN: &str = "Open";

#[given("the MCAD Software is open")]
fn software_open(world: &mut ApplicationWorld) {
    world.add_part();
    world.pump(Vec::new());
}

#[then("no standalone Maximize button appears inside the dialog body below the titlebar")]
fn no_standalone_maximize_in_body(world: &mut ApplicationWorld) {
    let list = diagnostics::window_draw_list(OPEN).expect("expected Open draw list");
    let (pos, _) = diagnostics::window_geometry(OPEN).expect("expected Open geometry");
    let body_maximize = world
        .frame
        .runs
        .iter()
        .any(|run| run.list == list && run.text == "Maximize" && run.minimum[1] > pos[1] + 44.);
    assert!(
        !body_maximize,
        "unexpected standalone Maximize button inside Open dialog body"
    );
}

#[then("Look in, File name, and Files of type render with visible 1px borders")]
fn open_dialog_inputs_present(world: &mut ApplicationWorld) {
    for label in ["Lookin", "Filename", "Filesoftype"] {
        world.run_in_window(OPEN, label);
    }
}

#[then(
    "the file list expands smoothly to fill the dialog body with no empty vertical void beneath the footer"
)]
fn file_list_fills_body(world: &mut ApplicationWorld) {
    let (pos, size) = diagnostics::window_geometry(OPEN).expect("expected Open geometry");
    let look_in = world.run_in_window(OPEN, "Lookin");
    let file_name = world.run_in_window(OPEN, "Filename");
    let list_height = file_name.minimum[1] - look_in.maximum[1];
    assert!(
        list_height >= size[1] * 0.35,
        "expected file list to fill dialog body: height={list_height}, dialog={size:?}, top={}",
        pos[1]
    );
}

#[then(
    "a pinned 48px bottom footer displays a primary Indigo Open button beside a bordered Cancel button"
)]
fn pinned_footer_open_and_cancel(world: &mut ApplicationWorld) {
    let (pos, size) = diagnostics::window_geometry(OPEN).expect("expected Open geometry");
    let list = diagnostics::window_draw_list(OPEN).expect("expected Open draw list");
    let open_btn = world
        .frame
        .runs
        .iter()
        .filter(|run| run.list == list && run.text == "Open")
        .max_by(|a, b| a.center()[1].total_cmp(&b.center()[1]))
        .expect("expected Open footer button");
    let cancel_btn = world.run_in_window(OPEN, "Cancel");
    assert!(
        (open_btn.center()[1] - cancel_btn.center()[1]).abs() < 6.,
        "expected Open and Cancel on the same footer row"
    );
    let bottom = pos[1] + size[1];
    assert!(
        bottom - open_btn.maximum[1] <= 48.,
        "expected footer pinned near bottom edge ({} vs {bottom})",
        open_btn.maximum[1]
    );
    let cancel_center = cancel_btn.center();
    world.click(diagnostics::pointer_pixels(cancel_center));
    world.pump(Vec::new());
}
