// SPDX-License-Identifier: GPL-2.0-only
//! Live-window helpers for `features/drawing/sheets/sheets.feature`.
use super::super::drawing_base_view::helpers::*;
use super::super::*;
use oblikovati_api::types::SHEET_PORTRAIT;
use oblikovati_viewport::{
    ViewportButton, ViewportEvent, ViewportInput, ViewportModifiers, ViewportPhysicalKey,
};

pub(super) const EDIT_SHEET_WIN: &str = "Edit Sheet###drawing-edit-sheet";
pub(super) const CREATE_FORMAT_WIN: &str = "Create Sheet Format###drawing-create-sheet-format";

pub(super) fn compact(text: &str) -> String {
    text.chars().filter(|ch| !ch.is_whitespace()).collect()
}

pub(super) fn sheet_browser_row_center(world: &mut ApplicationWorld, index: usize) -> [f32; 2] {
    let (_, doc) = active_drawing(world);
    let label = doc.sheet_browser_label(index);
    let wanted = compact(&label);
    let (bpos, bsize) = window_geometry("Model").expect("Model browser open");
    world
        .frame
        .runs
        .iter()
        .find(|run| {
            let c = run.center();
            compact(&run.text) == wanted
                && c[0] >= bpos[0]
                && c[0] <= bpos[0] + bsize[0]
                && c[1] >= bpos[1]
                && c[1] <= bpos[1] + bsize[1]
        })
        .unwrap_or_else(|| panic!("expected sheet row {label:?} in Model browser"))
        .center()
}

pub(super) fn drawing_root_row_center(world: &mut ApplicationWorld) -> [f32; 2] {
    let root_name = world
        .state()
        .browser
        .as_ref()
        .expect("browser state")
        .name
        .clone();
    let wanted = compact(&root_name);
    let (bpos, bsize) = window_geometry("Model").expect("Model browser open");
    world
        .frame
        .runs
        .iter()
        .find(|run| {
            let c = run.center();
            compact(&run.text) == wanted
                && c[0] >= bpos[0]
                && c[0] <= bpos[0] + bsize[0]
                && c[1] >= bpos[1]
                && c[1] <= bpos[1] + bsize[1]
        })
        .unwrap_or_else(|| panic!("expected root row {root_name:?} in Model browser"))
        .center()
}

pub(super) fn right_click_point(world: &mut ApplicationWorld, logical: [f32; 2]) {
    let pos = pointer_pixels(logical);
    world.pump(vec![
        ViewportEvent::Focus(true),
        ViewportEvent::Input(ViewportInput::Motion {
            position: pos,
            modifiers: ViewportModifiers::default(),
        }),
    ]);
    world.pump(vec![
        ViewportEvent::Input(ViewportInput::Button {
            button: ViewportButton::Right,
            pressed: true,
            position: pos,
            modifiers: ViewportModifiers::default(),
        }),
        ViewportEvent::Input(ViewportInput::Button {
            button: ViewportButton::Right,
            pressed: false,
            position: pos,
            modifiers: ViewportModifiers::default(),
        }),
    ]);
    world.pump(Vec::new());
}

pub(super) fn double_click_point(world: &mut ApplicationWorld, logical: [f32; 2]) {
    let pos = pointer_pixels(logical);
    world.pump(vec![
        ViewportEvent::Focus(true),
        ViewportEvent::Input(ViewportInput::Motion {
            position: pos,
            modifiers: ViewportModifiers::default(),
        }),
    ]);
    for _ in 0..2 {
        world.pump(vec![
            ViewportEvent::Input(ViewportInput::Button {
                button: ViewportButton::Left,
                pressed: true,
                position: pos,
                modifiers: ViewportModifiers::default(),
            }),
            ViewportEvent::Input(ViewportInput::Button {
                button: ViewportButton::Left,
                pressed: false,
                position: pos,
                modifiers: ViewportModifiers::default(),
            }),
        ]);
    }
    world.pump(Vec::new());
    world.pump(Vec::new());
}

pub(super) fn open_sheet_context_menu(world: &mut ApplicationWorld, index: usize) {
    let center = sheet_browser_row_center(world, index);
    right_click_point(world, center);
    world.expect_text("Edit Sheet");
}

pub(super) fn choose_edit_sheet(world: &mut ApplicationWorld, index: usize) {
    open_sheet_context_menu(world, index);
    click_text_wayland(world, "Edit Sheet");
    world.pump(Vec::new());
    world.pump(Vec::new());
    assert!(
        window_geometry(EDIT_SHEET_WIN).is_some(),
        "expected Edit Sheet dialog to open"
    );
}

pub(super) fn open_size_combo(world: &mut ApplicationWorld) {
    let (pos, size) = window_geometry(EDIT_SHEET_WIN).expect("Edit Sheet open");
    let size_label = world
        .frame
        .runs
        .iter()
        .find(|r| {
            r.text.trim() == "Size"
                && r.center()[0] >= pos[0]
                && r.center()[0] <= pos[0] + size[0]
                && r.center()[1] >= pos[1]
                && r.center()[1] <= pos[1] + size[1]
        })
        .expect("Size label in Edit Sheet")
        .center();
    // Combo sits directly below the "Size" label.
    let combo_pt = [size_label[0] + 60.0, size_label[1] + 22.0];
    click_wayland(world, pointer_pixels(combo_pt));
    world.pump(Vec::new());
}

pub(super) fn select_size_option(world: &mut ApplicationWorld, label: &str) {
    open_size_combo(world);
    let wanted = compact(label);
    let target = world
        .frame
        .runs
        .iter()
        .rfind(|r| compact(&r.text) == wanted)
        .unwrap_or_else(|| panic!("expected size option {label:?} in Size combo"))
        .center();
    click_wayland(world, pointer_pixels(target));
    world.pump(Vec::new());
}

pub(super) fn click_dialog_text(world: &mut ApplicationWorld, window: &str, label: &str) {
    let (pos, size) = window_geometry(window).unwrap_or_else(|| panic!("{window} not open"));
    let wanted = compact(label);
    let target = world
        .frame
        .runs
        .iter()
        .find(|r| {
            let c = r.center();
            compact(&r.text) == wanted
                && c[0] >= pos[0]
                && c[0] <= pos[0] + size[0]
                && c[1] >= pos[1]
                && c[1] <= pos[1] + size[1]
        })
        .unwrap_or_else(|| panic!("expected {label:?} inside {window}"))
        .center();
    click_wayland(world, pointer_pixels(target));
    world.pump(Vec::new());
}

pub(super) fn confirm_edit_sheet(world: &mut ApplicationWorld) {
    click_dialog_text(world, EDIT_SHEET_WIN, "OK");
    world.pump(Vec::new());
    assert!(
        window_geometry(EDIT_SHEET_WIN).is_none(),
        "expected Edit Sheet dialog to close after OK"
    );
}

pub(super) fn field_value_below(world: &ApplicationWorld, window: &str, label: &str) -> String {
    let (pos, size) = window_geometry(window).unwrap_or_else(|| panic!("{window} not open"));
    let wanted = compact(label);
    let label_run = world
        .frame
        .runs
        .iter()
        .find(|r| {
            let c = r.center();
            compact(&r.text) == wanted
                && c[0] >= pos[0]
                && c[0] <= pos[0] + size[0]
                && c[1] >= pos[1]
                && c[1] <= pos[1] + size[1]
        })
        .unwrap_or_else(|| panic!("expected label {label:?} inside {window}"));
    let label_y = label_run.center()[1];
    let label_x = label_run.minimum[0];
    world
        .frame
        .runs
        .iter()
        .filter(|r| {
            let c = r.center();
            c[0] >= label_x - 4.0
                && c[0] <= pos[0] + 260.0
                && c[1] > label_y + 4.0
                && c[1] < label_y + 38.0
                && !r.text.trim().is_empty()
        })
        .min_by(|a, b| a.center()[1].total_cmp(&b.center()[1]))
        .map(|r| r.text.trim().to_owned())
        .unwrap_or_default()
}

pub(super) fn field_enabled_below(world: &ApplicationWorld, window: &str, label: &str) -> bool {
    let (pos, size) = window_geometry(window).unwrap_or_else(|| panic!("{window} not open"));
    let wanted = compact(label);
    let label_run = world
        .frame
        .runs
        .iter()
        .find(|r| {
            let c = r.center();
            compact(&r.text) == wanted
                && c[0] >= pos[0]
                && c[0] <= pos[0] + size[0]
                && c[1] >= pos[1]
                && c[1] <= pos[1] + size[1]
        })
        .unwrap_or_else(|| panic!("expected label {label:?} inside {window}"));
    let label_y = label_run.center()[1];
    let label_x = label_run.minimum[0];
    world
        .frame
        .runs
        .iter()
        .filter(|r| {
            let c = r.center();
            c[0] >= label_x - 4.0
                && c[0] <= pos[0] + 260.0
                && c[1] > label_y + 4.0
                && c[1] < label_y + 38.0
                && !r.text.trim().is_empty()
        })
        .min_by(|a, b| a.center()[1].total_cmp(&b.center()[1]))
        .is_some_and(|r| r.alpha > 190)
}

pub(super) fn click_new_sheet_ribbon(world: &mut ApplicationWorld) {
    if !world.shows("New Sheet") {
        click_text_wayland(world, "Place Views");
        world.pump(Vec::new());
    }
    let button = world.run("New Sheet").center();
    click_wayland(world, pointer_pixels(button));
    world.pump(Vec::new());
    world.pump(Vec::new());
}

pub(super) fn configure_first_sheet_a4_portrait(world: &mut ApplicationWorld) {
    choose_edit_sheet(world, 0);
    select_size_option(world, "A4");
    click_dialog_text(world, EDIT_SHEET_WIN, "Portrait");
    confirm_edit_sheet(world);
    let (_, doc) = active_drawing(world);
    assert_eq!(doc.sheets()[0].orientation, SHEET_PORTRAIT);
}

pub(super) fn send_ctrl_key(world: &mut ApplicationWorld, key: ViewportPhysicalKey) {
    let mods = ViewportModifiers {
        control: true,
        ..Default::default()
    };
    let ev = |pressed, m| {
        ViewportEvent::Input(ViewportInput::PhysicalKey {
            key,
            layout_key: key,
            pressed,
            command: None,
            modifiers: m,
        })
    };
    world.pump(vec![
        ViewportEvent::Focus(true),
        ev(true, mods),
        ev(false, ViewportModifiers::default()),
    ]);
    world.pump(Vec::new());
    world.pump(Vec::new());
}
