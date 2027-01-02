// SPDX-License-Identifier: GPL-2.0-only
//! One dockable window of an add-in (#4411).

use super::{pen::PanelPen, text_drafts::TextDrafts};
use crate::accessible_controls::AccessibleControls;
use crate::{
    DeclarativeGuiEvent, GuiAccessibleRole as Role,
    dockable_lifecycle::{DockRegistry, DockableState},
    dockable_window::DockableWindow,
    widget_abi::{DockSide, dock_window_at, dock_window_beside},
};
use imgui::{Condition, Ui};
use oblikovati_api::{
    types::{DOCK_BOTTOM, DOCK_FLOATING, DOCK_LEFT, DOCK_RIGHT, DOCK_VIEWPORT_SPLIT, DockingState},
    wire::{DockableWindowSpec, PanelFooterSpec},
};
use oblikovati_command_core::AddInPanelEvent;
use oblikovati_command_core::CommandCatalog;

const FIRST_SIZE: [f32; 2] = [320., 360.];
/// The dock areas exist after the first frames; a window that waits longer floats.
const MOST_TRIES: u8 = 4;

/// What the window must keep between two frames.
pub(super) struct AddInWindow {
    open: DockableState,
    /// The number of frames that the window waits for its dock area; `None` when it has a place.
    waits: Option<u8>,
}

impl DockableWindow for AddInWindow {}

/// The ID stays when the add-in changes the title, thus the place of the window also stays.
pub(super) fn window_title(spec: &DockableWindowSpec) -> String {
    format!("{}###addin-{}", spec.title, spec.id)
}

fn wanted_dock(spec: &DockableWindowSpec) -> DockingState {
    let placed = spec.placement.as_deref().map(|placement| placement.slot);
    placed
        .filter(|slot| *slot != DOCK_FLOATING)
        .unwrap_or(spec.dock)
}

impl AddInWindow {
    pub(super) fn registered(
        spec: &DockableWindowSpec,
        registry: &mut DockRegistry,
    ) -> Result<Self, String> {
        let open = DockableState::default();
        open.set_open(true);
        registry.register::<Self>(&window_title(spec), &open)?;
        let floats = wanted_dock(spec) == DOCK_FLOATING && neighbour(spec).is_none();
        Ok(Self {
            open,
            waits: (!floats).then_some(0),
        })
    }

    pub(super) fn set_title(&self, spec: &DockableWindowSpec) -> Result<(), String> {
        self.open.set_title(&window_title(spec))
    }

    pub(super) fn place(&mut self, spec: &DockableWindowSpec, all: &[DockableWindowSpec]) {
        let Some(tries) = self.waits else {
            return;
        };
        let title = window_title(spec);
        let beside = neighbour(spec).and_then(|id| all.iter().find(|other| other.id == id));
        let size = first_size(spec);
        let done = match (beside, wanted_dock(spec)) {
            (Some(other), _) => dock_window_beside(&title, &window_title(other)),
            (None, DOCK_LEFT) => dock_window_at(&title, DockSide::Left, size[0]),
            (None, DOCK_BOTTOM) => dock_window_at(&title, DockSide::Bottom, size[1]),
            // The window beside the viewport is the split of the contract.
            (None, DOCK_RIGHT | DOCK_VIEWPORT_SPLIT) => {
                dock_window_at(&title, DockSide::Right, size[0])
            }
            _ => true,
        };
        self.waits = (!done && tries < MOST_TRIES).then_some(tries + 1);
    }

    pub(super) fn draw(
        &self,
        ui: &Ui,
        (spec, focused, area): (&DockableWindowSpec, bool, [f32; 4]),
        (commands, drafts): (Option<&CommandCatalog>, &mut TextDrafts),
        out: &mut Vec<DeclarativeGuiEvent>,
    ) {
        if self.waits.is_some() || !self.open.is_open() {
            return;
        }
        let mut open = true;
        let geom = ([area[0], area[1]], first_size(spec));
        crate::widget_abi::window_geometry(ui, geom.0, geom.1, Condition::FirstUseEver);
        Self::dockable_window(ui, window_title(spec), &mut open)
            .focused(focused)
            .build(|| draw_window_body(ui, spec, commands, drafts, out));
        if !open {
            out.push(self.close(spec));
        }
    }

    fn close(&self, spec: &DockableWindowSpec) -> DeclarativeGuiEvent {
        self.open.set_open(false);
        let window = spec.id.clone();
        DeclarativeGuiEvent::AddInPanel(AddInPanelEvent::WindowClosed { window })
    }
}

/// The window beside which the add-in wants its window as a tab.
fn neighbour(spec: &DockableWindowSpec) -> Option<&str> {
    let anchor = &spec.placement.as_deref()?.anchor_window_id;
    (!anchor.is_empty()).then_some(anchor)
}

fn draw_window_body(
    ui: &Ui,
    spec: &DockableWindowSpec,
    commands: Option<&CommandCatalog>,
    drafts: &mut TextDrafts,
    out: &mut Vec<DeclarativeGuiEvent>,
) {
    crate::accessibility::record_current_window(ui, Role::Dialog, &spec.title);
    let mut pen = PanelPen {
        ui,
        panel: &spec.id,
        width: ui.content_region_avail()[0],
        drafts,
        out,
    };
    draw_contents(&mut pen, spec, commands);
}

fn clamp_side(wanted: i64, least: i64, most: i64, other: f32) -> f32 {
    let size = if wanted > 0 { wanted as f32 } else { other };
    let most = if most > 0 { most as f32 } else { f32::MAX };
    size.min(most).max(least as f32)
}

fn first_size(spec: &DockableWindowSpec) -> [f32; 2] {
    let Some(p) = spec.placement.as_deref() else {
        return FIRST_SIZE;
    };
    [
        clamp_side(p.preferred_width, p.min_width, p.max_width, FIRST_SIZE[0]),
        clamp_side(
            p.preferred_height,
            p.min_height,
            p.max_height,
            FIRST_SIZE[1],
        ),
    ]
}

fn draw_contents(pen: &mut PanelPen, spec: &DockableWindowSpec, commands: Option<&CommandCatalog>) {
    draw_breadcrumbs(pen, spec);
    draw_header(pen, spec.header_command_i_ds.as_deref(), commands);
    pen.draw_all(spec.controls.as_deref().unwrap_or_default());
    if let Some(footer) = spec.footer.as_deref() {
        draw_footer(pen, footer);
    }
}

fn draw_breadcrumbs(pen: &mut PanelPen, spec: &DockableWindowSpec) {
    let ui = pen.ui;
    for (index, item) in spec.breadcrumbs.iter().flatten().enumerate() {
        if index > 0 {
            ui.same_line();
            ui.muted_text("/");
            ui.same_line();
        }
        if ui.small_push_button(format!("{}##breadcrumb-{index}", item.label)) {
            pen.send(AddInPanelEvent::BreadcrumbClicked {
                window: spec.id.clone(),
                breadcrumb: item.id.clone(),
            });
        }
        crate::accessibility::record_button(ui, &item.label, true);
    }
}

/// The small command buttons at the top of a window or of a task panel.
pub(super) fn draw_header(
    pen: &mut PanelPen,
    ids: Option<&[String]>,
    commands: Option<&CommandCatalog>,
) {
    let ids = ids.unwrap_or_default();
    for (index, id) in ids.iter().enumerate() {
        if index > 0 {
            pen.ui.same_line();
        }
        draw_header_button(pen, index, id, commands);
    }
    if !ids.is_empty() {
        pen.ui.separator();
    }
}

fn draw_header_button(
    pen: &mut PanelPen,
    index: usize,
    id: &str,
    commands: Option<&CommandCatalog>,
) {
    let known = commands.and_then(|catalog| catalog.get(id));
    let name = known.map_or(id, |command| &command.display_name);
    let _state = pen.ui.begin_disabled(known.is_some_and(|one| !one.enabled));
    if pen.ui.small_push_button(format!("{name}##header-{index}")) {
        pen.run(id);
    }
    crate::accessibility::record_button(pen.ui, name, true);
}

fn draw_footer(pen: &mut PanelPen, footer: &PanelFooterSpec) {
    pen.ui.separator();
    let buttons = [
        (
            footer.primary_label.as_str(),
            &footer.primary_command_id,
            !footer.primary_disabled,
        ),
        (&footer.secondary_label, &footer.secondary_command_id, true),
        ("+", &footer.apply_new_command_id, true),
    ];
    for (label, command, enabled) in buttons.into_iter().filter(|one| !one.1.is_empty()) {
        let label = if label.is_empty() { command } else { label };
        if draw_answer(pen, label, enabled) {
            pen.run(command);
        }
    }
    draw_help(pen, &footer.help_context_id);
}

/// One button of the last row of a panel.
pub(super) fn draw_answer(pen: &mut PanelPen, label: &str, enabled: bool) -> bool {
    let _state = pen.ui.begin_disabled(!enabled);
    let clicked = pen.ui.push_button(format!("{label}##answer-{label}"));
    crate::accessibility::record_button(pen.ui, label, enabled);
    pen.ui.same_line();
    clicked
}

/// The help button ends the last row of a panel.
pub(super) fn draw_help(pen: &mut PanelPen, context: &str) {
    if !context.is_empty() && draw_answer(pen, "?", true) {
        pen.send(AddInPanelEvent::HelpRequested {
            context: context.to_owned(),
        });
    }
    pen.ui.new_line();
}
