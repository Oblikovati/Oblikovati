// SPDX-License-Identifier: GPL-2.0-only
//! Pattern Component and Edit Component Pattern (#4433). The host owns the inputs, because a click
//! in the view or in the browser changes them too.

mod types;

pub use types::{
    GuiPatternAction, GuiPatternDraft, GuiPatternMode, GuiPatternPick, GuiPatternWindow,
};

use super::rows::{button, input, toggle};
use crate::accessible_controls::AccessibleControls;
use crate::dockable_lifecycle::{DockRegistry, DockableState};
use crate::dockable_window::{DockableWindow, retitled};
use crate::{GuiCommandState, GuiShellAction};
use imgui::Ui;

const CREATE: &str = "Pattern Component";
const EDIT: &str = "Edit Component Pattern";
const POSITION: [f32; 2] = [420., 190.];
const SIZE: [f32; 2] = [440., 470.];

/// Presentation-owned lifecycle of the window; the host owns the inputs.
#[derive(Default)]
pub(crate) struct PatternWindowUi {
    dock: DockableState,
}

impl DockableWindow for PatternWindowUi {}

impl PatternWindowUi {
    pub(crate) fn register_dockable(&self, registry: &mut DockRegistry) -> Result<(), String> {
        registry.register::<Self>(&retitled(CREATE, CREATE), &self.dock)
    }

    pub(crate) fn sync_before_docking(&self, state: &GuiCommandState) {
        self.dock.set_open(state.pattern_window.is_some());
    }

    pub(crate) fn draw(ui: &Ui, state: &GuiCommandState, actions: &mut Vec<GuiShellAction>) {
        let Some(window) = &state.pattern_window else {
            return;
        };
        let title = if window.is_edit { EDIT } else { CREATE };
        let caption = retitled(title, CREATE);
        Self::fit_dockable(ui, &caption, POSITION, SIZE);
        let (mut draft, mut asked, mut open) = (window.draft.clone(), Vec::new(), true);
        Self::dockable_window(ui, &caption, &mut open).build(|| {
            crate::accessibility::record_dialog(ui, title);
            content(ui, window, &mut draft);
            footer(ui, window, &mut asked);
        });
        finish_pattern_window(window, draft, open, asked, actions);
    }
}

fn finish_pattern_window(
    window: &GuiPatternWindow,
    draft: GuiPatternDraft,
    open: bool,
    mut asked: Vec<GuiPatternAction>,
    actions: &mut Vec<GuiShellAction>,
) {
    if draft != window.draft {
        asked.insert(0, GuiPatternAction::Change(Box::new(draft)));
    }
    if !open {
        asked.push(GuiPatternAction::Close);
    }
    actions.extend(asked.into_iter().map(GuiShellAction::Pattern));
}

fn content(ui: &Ui, window: &GuiPatternWindow, draft: &mut GuiPatternDraft) {
    use GuiPatternPick as Pick;
    // The pattern belongs to its first component, thus an edit cannot change it.
    let component = (Pick::Component, "Components", window.component.as_str());
    selector(ui, component, !window.is_edit, draft);
    ui.separator();
    modes(ui, window.is_edit, draft);
    match draft.mode {
        GuiPatternMode::Associative => {
            let followed = window.followed.as_str();
            let part = (Pick::PartPattern, "Feature Pattern Select", followed);
            selector(ui, part, true, draft);
        }
        GuiPatternMode::Rectangular => {
            side(ui, window, draft, (0, Pick::Column, "Column"));
            side(ui, window, draft, (1, Pick::Row, "Row"));
        }
        GuiPatternMode::Circular => circular(ui, window, draft),
    }
}

fn modes(ui: &Ui, is_edit: bool, draft: &mut GuiPatternDraft) {
    use GuiPatternMode::{Associative, Circular, Rectangular};
    let all = [
        (Associative, "Associative"),
        (Rectangular, "Rectangular"),
        (Circular, "Circular"),
    ];
    for (index, (mode, label)) in all.into_iter().enumerate() {
        if index > 0 {
            ui.same_line();
        }
        let is_active = draft.mode == mode;
        if toggle(ui, label, is_active, is_active || !is_edit) {
            draft.mode = mode;
        }
    }
}

/// A selection button, and what is selected with it.
fn selector(
    ui: &Ui,
    (pick, label, chosen): (GuiPatternPick, &str, &str),
    enabled: bool,
    draft: &mut GuiPatternDraft,
) {
    let is_active = draft.active == Some(pick);
    if toggle(ui, label, is_active, enabled) {
        draft.active = (!is_active).then_some(pick);
    }
    ui.same_line();
    ui.plain_text(match chosen {
        "" => "Selected: none".to_owned(),
        chosen => format!("Selected: {chosen}"),
    });
}

fn side(
    ui: &Ui,
    window: &GuiPatternWindow,
    draft: &mut GuiPatternDraft,
    (index, pick, name): (usize, GuiPatternPick, &str),
) {
    ui.separator();
    let chosen = window.directions[index].as_str();
    let direction = format!("{name} Direction");
    selector(ui, (pick, &direction, chosen), true, draft);
    let has_direction = !chosen.is_empty();
    let reversed = &mut draft.reversed[index];
    flip(ui, &format!("Flip {direction}"), has_direction, reversed);
    let amount = |caption, value| {
        // The host checks the number, and it tells what is wrong.
        let _ = input(ui, &format!("{name} {caption}"), value, has_direction);
    };
    amount("Count", &mut draft.counts[index]);
    amount("Spacing", &mut draft.spacings[index]);
}

fn flip(ui: &Ui, label: &str, enabled: bool, reversed: &mut bool) {
    if toggle(ui, label, *reversed, enabled) {
        *reversed = !*reversed;
    }
}

fn circular(ui: &Ui, window: &GuiPatternWindow, draft: &mut GuiPatternDraft) {
    // The next click defines the radius point, thus the placement waits for it.
    let is_free = draft.active != Some(GuiPatternPick::RadiusPoint);
    ui.separator();
    ui.plain_text("Placement");
    let axis = window.directions[2].as_str();
    selector(ui, (GuiPatternPick::Axis, "Axis", axis), is_free, draft);
    let has_axis = is_free && !axis.is_empty();
    flip(ui, "Flip Direction", has_axis, &mut draft.reversed[2]);
    let _ = input(ui, "Count", &mut draft.counts[2], has_axis);
    let _ = input(ui, "Angle", &mut draft.angle, has_axis);
    either(ui, ["Incremental", "Fitted"], is_free, &mut draft.fitted);
    circular_orientation(ui, window, draft, is_free);
}

fn circular_orientation(
    ui: &Ui,
    window: &GuiPatternWindow,
    draft: &mut GuiPatternDraft,
    is_free: bool,
) {
    ui.separator();
    ui.plain_text("Orientation");
    either(
        ui,
        ["Rotational", "Fixed"],
        is_free,
        &mut draft.keeps_orientation,
    );
    let point = (
        GuiPatternPick::RadiusPoint,
        "Radius Point",
        window.radius_point.as_str(),
    );
    selector(ui, point, draft.keeps_orientation, draft);
}

/// Two choices; `second` tells that the second one is on.
fn either(ui: &Ui, labels: [&str; 2], enabled: bool, second: &mut bool) {
    let _disabled = ui.begin_disabled(!enabled);
    if ui.radio_row(labels[0], !*second) {
        *second = false;
    }
    ui.same_line();
    if ui.radio_row(labels[1], *second) {
        *second = true;
    }
}

fn footer(ui: &Ui, window: &GuiPatternWindow, asked: &mut Vec<GuiPatternAction>) {
    ui.separator();
    if !window.refusal.is_empty() {
        ui.plain_text_wrapped(&window.refusal);
    }
    if button(ui, "OK", window.can_accept) {
        asked.push(GuiPatternAction::Accept);
    }
    ui.same_line();
    if button(ui, "Cancel", true) {
        asked.push(GuiPatternAction::Close);
    }
}
