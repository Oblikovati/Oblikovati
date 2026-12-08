// SPDX-License-Identifier: GPL-2.0-only
//! Live-window helpers for `features/drawing/text-note/text-note.feature`.
use super::super::drawing_base_view::helpers::*;
use super::super::drawing_ordinate_dimension::helpers as ord;
use super::super::*;
use oblikovati_model::drawing::DrawingTextNoteDefinition;
use oblikovati_viewport::{ViewportEvent, ViewportInput, ViewportModifiers, ViewportPhysicalKey};

pub(super) const FORMAT_TEXT_WIN: &str = "Format Text###drawing-text-note-format-text";
pub(super) const DEFAULT_NOTE_MM: [f64; 2] = [150.0, 150.0];

pub(super) fn switch_to_annotate_tab(world: &mut ApplicationWorld) {
    if !world.shows("Leader Text") {
        click_text_wayland(world, "Annotate");
        world.pump(Vec::new());
        world.pump(Vec::new());
    }
    world.expect_text("Leader Text");
}

pub(super) fn start_text_note(world: &mut ApplicationWorld) {
    switch_to_annotate_tab(world);
    // Click the "Text" ribbon button inside the Annotate ribbon (not the panel caption).
    let (rpos, rsize) = window_geometry("##application-ribbon").expect("ribbon geometry");
    let button = world
        .frame
        .runs
        .iter()
        .filter(|r| {
            r.text.trim() == "Text"
                && r.center()[1] >= rpos[1] + 24.0
                && r.center()[1] <= rpos[1] + rsize[1] - 18.0
        })
        .min_by(|a, b| a.center()[0].total_cmp(&b.center()[0]))
        .expect("Text command button on Annotate ribbon")
        .center();
    click_wayland(world, pointer_pixels(button));
    world.pump(Vec::new());
    world.pump(Vec::new());
}

pub(super) fn click_sheet_mm(world: &mut ApplicationWorld, sheet_mm: [f64; 2]) {
    ord::click_sheet_mm(world, sheet_mm);
}

pub(super) fn right_click_sheet_mm(world: &mut ApplicationWorld, sheet_mm: [f64; 2]) {
    ord::right_click_sheet_mm(world, sheet_mm);
}

pub(super) fn active_text_notes(world: &mut ApplicationWorld) -> Vec<DrawingTextNoteDefinition> {
    let (_, doc) = active_drawing(world);
    doc.text_notes_on_sheet(doc.active_sheet())
        .into_iter()
        .cloned()
        .collect()
}

pub(super) fn first_note_hit_mm(world: &mut ApplicationWorld) -> [f64; 2] {
    let notes = active_text_notes(world);
    let note = notes
        .first()
        .expect("expected at least one placed text note");
    if note.rotation_deg == 90 {
        [note.position_mm[0] + 2.0, note.position_mm[1] - 8.0]
    } else {
        [note.position_mm[0] + 12.0, note.position_mm[1] - 2.0]
    }
}

pub(super) fn click_format_body(world: &mut ApplicationWorld) {
    let (pos, size) = window_geometry(FORMAT_TEXT_WIN).expect("Format Text window open");
    let body = pointer_pixels([pos[0] + size[0] * 0.5, pos[1] + size[1] * 0.68]);
    click_wayland(world, body);
    world.pump(Vec::new());
}

pub(super) fn send_physical_key(
    world: &mut ApplicationWorld,
    key: ViewportPhysicalKey,
    modifiers: ViewportModifiers,
) {
    let ev = |pressed, mods| {
        ViewportEvent::Input(ViewportInput::PhysicalKey {
            key,
            layout_key: key,
            pressed,
            command: None,
            modifiers: mods,
        })
    };
    world.pump(vec![
        ev(true, modifiers),
        ev(false, ViewportModifiers::default()),
    ]);
    world.pump(Vec::new());
}

pub(super) fn select_all_in_format_body(world: &mut ApplicationWorld) {
    click_format_body(world);
    let mods = ViewportModifiers {
        control: !cfg!(target_os = "macos"),
        super_key: cfg!(target_os = "macos"),
        ..Default::default()
    };
    send_physical_key(world, ViewportPhysicalKey::A, mods);
    world.pump(Vec::new());
}

pub(super) fn select_first_word_in_format_body(world: &mut ApplicationWorld, char_count: usize) {
    click_format_body(world);
    send_physical_key(
        world,
        ViewportPhysicalKey::Home,
        ViewportModifiers::default(),
    );
    let shift = ViewportModifiers {
        shift: true,
        ..Default::default()
    };
    for _ in 0..char_count {
        send_physical_key(world, ViewportPhysicalKey::RightArrow, shift);
    }
    world.pump(Vec::new());
}

pub(super) fn append_in_format_body(world: &mut ApplicationWorld, suffix: &str) {
    click_format_body(world);
    send_physical_key(
        world,
        ViewportPhysicalKey::End,
        ViewportModifiers::default(),
    );
    type_text(world, suffix);
    world.pump(Vec::new());
    world.pump(Vec::new());
}

pub(in super::super) fn open_combo_by_label(world: &mut ApplicationWorld, label: &str) {
    let (pos, size) = window_geometry(FORMAT_TEXT_WIN).expect("Format Text open");
    let max = [pos[0] + size[0], pos[1] + size[1]];
    let run = world
        .frame
        .runs
        .iter()
        .find(|r| {
            r.text.trim() == label
                && (0..2).all(|a| r.center()[a] >= pos[a] && r.center()[a] <= max[a])
        })
        .unwrap_or_else(|| panic!("expected combo label {label:?} in Format Text"));
    // Click slightly to the left of the combo's right-side label (onto the combo box itself).
    let combo_pt = [run.minimum[0] - 28.0, run.center()[1]];
    click_wayland(world, pointer_pixels(combo_pt));
    world.pump(Vec::new());
    world.pump(Vec::new());
}

pub(super) fn choose_combo_option(world: &mut ApplicationWorld, label: &str, option: &str) {
    open_combo_by_label(world, label);
    let want = compact(option).to_ascii_lowercase();
    let target = world
        .frame
        .runs
        .iter()
        .rev()
        .find(|r| {
            let got = compact(&r.text).to_ascii_lowercase();
            got == want || got.starts_with(&want) || got.contains(&want)
        })
        .unwrap_or_else(|| panic!("expected option {option:?} in {label:?} combo"))
        .center();
    click_wayland(world, pointer_pixels(target));
    world.pump(Vec::new());
    world.pump(Vec::new());
}

pub(super) fn place_note_and_end_command(world: &mut ApplicationWorld, text: &str) {
    start_text_note(world);
    click_sheet_mm(world, DEFAULT_NOTE_MM);
    assert!(window_geometry(FORMAT_TEXT_WIN).is_some());
    click_format_body(world);
    type_text(world, text);
    world.pump(Vec::new());
    click_label_in_window(world, FORMAT_TEXT_WIN, "OK");
    world.pump(Vec::new());
    world.pump(Vec::new());
    world.escape();
    world.pump(Vec::new());
    world.pump(Vec::new());
}

pub(super) fn sheet_shows_text_outside_dialog(world: &ApplicationWorld, needle: &str) -> bool {
    let dialog_bounds =
        window_geometry(FORMAT_TEXT_WIN).map(|(p, s)| (p, [p[0] + s[0], p[1] + s[1]]));
    let compact_needle = compact(needle);
    let outside: String = world
        .frame
        .runs
        .iter()
        .filter(|r| {
            dialog_bounds.is_none_or(|(min, max)| {
                !((0..2).all(|a| r.center()[a] >= min[a] && r.center()[a] <= max[a]))
            })
        })
        .map(|r| r.text.as_str())
        .collect::<Vec<_>>()
        .join("");
    compact(&outside).contains(&compact_needle)
}

pub(super) fn compact(text: &str) -> String {
    text.chars().filter(|c| !c.is_whitespace()).collect()
}

pub(super) fn status_contains(world: &ApplicationWorld, needle: &str) -> bool {
    compact(&world.window_text("##status-bar")).contains(&compact(needle))
}
