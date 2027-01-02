// SPDX-License-Identifier: GPL-2.0-only
//! Relationship Conflict Analysis: which relationships the solver cannot hold together, and what
//! to do with them (#4433). It stays open while the user looks at the model, thus it can be docked.

use super::rows::button;
use crate::accessible_controls::AccessibleControls;
use crate::dockable_lifecycle::{DockRegistry, DockableState};
use crate::dockable_window::DockableWindow;
use crate::{GuiCommandState, GuiShellAction};
use imgui::{StyleColor, Ui};

const TITLE: &str = "Relationship Conflict Analysis";
const POSITION: [f32; 2] = [440., 200.];
const SIZE: [f32; 2] = [460., 420.];
const FAILED: [f32; 4] = [0.95, 0.25, 0.2, 1.];

/// What the user chose in the window.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct GuiAnalysisChoices {
    /// OK deletes the broken relationships; it suppresses them when this is off.
    pub deletes: bool,
    pub only_conflicting: bool,
}

/// A component with its relationships: the name, and true for a broken one.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GuiAnalysisComponent {
    pub name: String,
    pub relationships: Vec<(String, bool)>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct GuiConflictAnalysis {
    pub choices: GuiAnalysisChoices,
    pub components: Vec<GuiAnalysisComponent>,
}

impl GuiConflictAnalysis {
    fn is_solved(&self) -> bool {
        let mut all = self.components.iter().flat_map(|it| &it.relationships);
        all.all(|(_, is_broken)| !is_broken)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GuiAnalysisAction {
    Change(GuiAnalysisChoices),
    Accept,
    Close,
}

/// Presentation-owned lifecycle of the window; the host owns the choices.
#[derive(Default)]
pub(crate) struct ConflictAnalysisUi {
    dock: DockableState,
}

impl DockableWindow for ConflictAnalysisUi {}

impl ConflictAnalysisUi {
    pub(crate) fn register_dockable(&self, registry: &mut DockRegistry) -> Result<(), String> {
        registry.register::<Self>(TITLE, &self.dock)
    }

    pub(crate) fn sync_before_docking(&self, state: &GuiCommandState) {
        self.dock.set_open(state.conflict_analysis.is_some());
    }

    pub(crate) fn draw(ui: &Ui, state: &GuiCommandState, actions: &mut Vec<GuiShellAction>) {
        let Some(analysis) = &state.conflict_analysis else {
            return;
        };
        Self::fit_dockable(ui, TITLE, POSITION, SIZE);
        let (mut choices, mut asked, mut open) = (analysis.choices, Vec::new(), true);
        Self::dockable_window(ui, TITLE, &mut open)
            .build(|| draw_analysis_body(ui, analysis, &mut choices, &mut asked));
        if choices != analysis.choices {
            asked.insert(0, GuiAnalysisAction::Change(choices));
        }
        if !open {
            asked.push(GuiAnalysisAction::Close);
        }
        actions.extend(asked.into_iter().map(GuiShellAction::Analysis));
    }
}

fn draw_analysis_body(
    ui: &Ui,
    analysis: &GuiConflictAnalysis,
    choices: &mut GuiAnalysisChoices,
    asked: &mut Vec<GuiAnalysisAction>,
) {
    crate::accessibility::record_dialog(ui, TITLE);
    result(ui, analysis.is_solved());
    tree(ui, analysis);
    options(ui, choices);
    footer(ui, analysis.is_solved(), asked);
}

fn result(ui: &Ui, is_solved: bool) {
    if is_solved {
        return ui.plain_text("Solve result: solved");
    }
    let _red = ui.push_style_color(StyleColor::Text, FAILED);
    ui.plain_text("Solve result: failed");
}

fn tree(ui: &Ui, analysis: &GuiConflictAnalysis) {
    ui.separator();
    let only_broken = analysis.choices.only_conflicting;
    for (index, component) in analysis.components.iter().enumerate() {
        let rows: Vec<_> = component
            .relationships
            .iter()
            .filter(|(_, broken)| *broken || !only_broken)
            .collect();
        if !rows.is_empty() {
            draw_component_tree(ui, index, &component.name, &rows);
        }
    }
}

fn draw_component_tree(ui: &Ui, index: usize, name: &str, rows: &[&(String, bool)]) {
    let _id = ui.push_id(format!("analysis-{index}"));
    let token = ui.tree_node_config(name).default_open(true).push();
    crate::accessibility::record_tree_item(ui, name, true);
    if token.is_some() {
        for (row_name, is_broken) in rows {
            relationship(ui, row_name, *is_broken);
        }
    }
}

fn relationship(ui: &Ui, name: &str, is_broken: bool) {
    let red = is_broken.then(|| ui.push_style_color(StyleColor::Text, FAILED));
    drop(ui.tree_node_config(name).leaf(true).push());
    drop(red);
    let state = if is_broken { "conflict" } else { "" };
    let role = crate::GuiAccessibleRole::TreeItem;
    crate::declarative::accessible_values::record_last_value(ui, role, name, state, true);
}

fn options(ui: &Ui, choices: &mut GuiAnalysisChoices) {
    ui.separator();
    ui.check_row(
        "Display only conflicting relationships",
        &mut choices.only_conflicting,
    );
    if ui.radio_row("Suppress broken relationships", !choices.deletes) {
        choices.deletes = false;
    }
    if ui.radio_row("Delete broken relationships", choices.deletes) {
        choices.deletes = true;
    }
}

fn footer(ui: &Ui, is_solved: bool, asked: &mut Vec<GuiAnalysisAction>) {
    ui.separator();
    if button(ui, "OK", !is_solved) {
        asked.push(GuiAnalysisAction::Accept);
    }
    ui.same_line();
    if button(ui, "Cancel", true) {
        asked.push(GuiAnalysisAction::Close);
    }
}
