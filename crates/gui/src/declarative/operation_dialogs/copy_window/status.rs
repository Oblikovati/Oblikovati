// SPDX-License-Identifier: GPL-2.0-only
//! The Status stage: the selected components, and what happens to each one.

use super::{GuiCopyAction, GuiCopyDraft, GuiCopyKind, GuiCopyStatus, GuiCopyWindow};
use crate::GuiAccessibleRole;
use crate::accessible_controls::AccessibleControls;
use crate::declarative::operation_dialogs::rows::{button, toggle};
use imgui::Ui;

const PLANES: [&str; 3] = ["YZ Plane", "XZ Plane", "XY Plane"];
const LIST: [f32; 2] = [0., 110.];

pub(super) fn draw(
    ui: &Ui,
    window: &GuiCopyWindow,
    draft: &mut GuiCopyDraft,
    asked: &mut Vec<GuiCopyAction>,
) {
    ui.plain_text("Status");
    if window.kind == GuiCopyKind::Mirror {
        selectors(ui, window, draft, asked);
    }
    draw_status_toggles(ui, window, draft, asked);
    hierarchy(ui, window, draft);
    options(ui, window.kind, draft);
}

fn draw_status_toggles(
    ui: &Ui,
    window: &GuiCopyWindow,
    draft: &GuiCopyDraft,
    asked: &mut Vec<GuiCopyAction>,
) {
    let chosen = window.components.iter().find(|it| Some(it.id) == draft.row);
    for (index, status) in ALL.into_iter().enumerate() {
        if index > 0 {
            ui.same_line();
        }
        let is_on = chosen.is_some_and(|it| it.status == status);
        let label = control(window.kind, status);
        if let (true, Some(row)) = (toggle(ui, label, is_on, chosen.is_some()), chosen) {
            asked.push(GuiCopyAction::SetStatus(row.id, status));
        }
    }
}

const ALL: [GuiCopyStatus; 3] = [
    GuiCopyStatus::NewFile,
    GuiCopyStatus::Reuse,
    GuiCopyStatus::Exclude,
];

const fn control(kind: GuiCopyKind, status: GuiCopyStatus) -> &'static str {
    match (status, kind) {
        (GuiCopyStatus::NewFile, GuiCopyKind::Copy) => "Copy to New File",
        (GuiCopyStatus::NewFile, GuiCopyKind::Mirror) => "Mirror to New File",
        (GuiCopyStatus::Reuse, _) => "Reuse",
        (GuiCopyStatus::Exclude, _) => "Exclude",
    }
}

/// The color and the name of a status. The view draws the component in the same color.
const fn mark(kind: GuiCopyKind, status: GuiCopyStatus) -> ([f32; 4], &'static str) {
    match (status, kind) {
        (GuiCopyStatus::NewFile, GuiCopyKind::Copy) => ([0.25, 0.5, 1., 1.], "New File"),
        (GuiCopyStatus::NewFile, GuiCopyKind::Mirror) => ([0.2, 0.8, 0.3, 1.], "Mirrored"),
        (GuiCopyStatus::Reuse, _) => ([0.95, 0.8, 0.15, 1.], "Reused"),
        (GuiCopyStatus::Exclude, GuiCopyKind::Copy) => ([0.55, 0.55, 0.55, 1.], "Excluded"),
        (GuiCopyStatus::Exclude, GuiCopyKind::Mirror) => ([0.95, 0.25, 0.2, 1.], "Excluded"),
    }
}

impl GuiCopyWindow {
    /// The color of a component in the window and in the view.
    ///
    /// # Example
    /// ```
    /// use oblikovati_gui::{GuiCopyKind, GuiCopyStatus, GuiCopyWindow};
    /// let gray = GuiCopyWindow::color(GuiCopyKind::Copy, GuiCopyStatus::Exclude);
    /// assert_eq!(gray[0], gray[1]);
    /// ```
    pub const fn color(kind: GuiCopyKind, status: GuiCopyStatus) -> [f32; 4] {
        mark(kind, status).0
    }
}

fn selectors(
    ui: &Ui,
    window: &GuiCopyWindow,
    draft: &mut GuiCopyDraft,
    asked: &mut Vec<GuiCopyAction>,
) {
    draft.picks_plane = if toggle(ui, "Components", !draft.picks_plane, true) {
        false
    } else {
        draft.picks_plane
    };
    ui.same_line();
    if toggle(ui, "Mirror Plane", draft.picks_plane, true) {
        draft.picks_plane = true;
    }
    ui.same_line();
    let chosen = if window.plane.is_empty() {
        "none"
    } else {
        &window.plane
    };
    ui.plain_text(format!("Selected plane: {chosen}"));
    draw_mirror_planes(ui, asked);
}

fn draw_mirror_planes(ui: &Ui, asked: &mut Vec<GuiCopyAction>) {
    for (index, plane) in PLANES.into_iter().enumerate() {
        if index > 0 {
            ui.same_line();
        }
        if button(ui, plane, true) {
            asked.push(GuiCopyAction::Plane(plane));
        }
    }
}

fn hierarchy(ui: &Ui, window: &GuiCopyWindow, draft: &mut GuiCopyDraft) {
    let list = ui.child_window("##copy-components").size(LIST);
    list.border(true).build(|| {
        ui.plain_text(&window.assembly);
        if window.components.is_empty() {
            ui.muted_text("Select components in the view or in the browser");
        }
        for component in &window.components {
            draw_component_row(ui, window.kind, component, draft);
        }
    });
}

fn draw_component_row(
    ui: &Ui,
    kind: GuiCopyKind,
    component: &super::GuiCopyComponent,
    draft: &mut GuiCopyDraft,
) {
    let _id = ui.push_id(format!("copy-{}", component.id));
    let (color, status) = mark(kind, component.status);
    ui.bullet();
    ui.same_line();
    let _mark = ui.push_style_color(imgui::StyleColor::Text, color);
    if ui
        .choice_row_config(&component.name)
        .selected(draft.row == Some(component.id))
        .build()
    {
        draft.row = Some(component.id);
    }
    record_component_status(ui, &component.name, status);
}

fn record_component_status(ui: &Ui, name: &str, status: &str) {
    crate::declarative::accessible_values::record_last_value(
        ui,
        GuiAccessibleRole::ListItem,
        name,
        status,
        true,
    );
}

fn options(ui: &Ui, kind: GuiCopyKind, draft: &mut GuiCopyDraft) {
    let relationships = match kind {
        GuiCopyKind::Copy => "Copy Relationships",
        GuiCopyKind::Mirror => "Mirror Relationships",
    };
    ui.check_row(relationships, &mut draft.relationships);
    ui.check_row("Ground New Components", &mut draft.grounded);
    if toggle(ui, "Additional Options", draft.shows_more, true) {
        draft.shows_more = !draft.shows_more;
    }
    if draft.shows_more {
        draw_additional_options(ui, kind, draft);
    }
}

fn draw_additional_options(ui: &Ui, kind: GuiCopyKind, draft: &mut GuiCopyDraft) {
    ui.check_row(
        "Reuse Standard Content and Factory Parts",
        &mut draft.reuses_standard,
    );
    if kind == GuiCopyKind::Copy {
        return;
    }
    ui.plain_text("Preview Components");
    let labels = ["Mirrored", "Reused", "Standard Content"];
    for (label, shown) in labels.into_iter().zip(&mut draft.previews) {
        ui.check_row(label, shown);
    }
}
