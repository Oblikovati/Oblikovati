// SPDX-License-Identifier: GPL-2.0-only
//! Constraint Inference Scope: the geometry that a new sketch line takes relations from (#4308).
use crate::accessible_controls::AccessibleControls;
use crate::{
    GuiCommandState, GuiShellAction,
    dockable_lifecycle::{DockRegistry, DockableState},
    dockable_window::DockableWindow,
};
use imgui::{ItemHoveredFlags, Ui};
use oblikovati_api::{
    types::{
        INFERENCE_SCOPE_ALL_GEOMETRY, INFERENCE_SCOPE_CURRENT_COMMAND,
        INFERENCE_SCOPE_SELECTED_GEOMETRY, SketchInferenceScope,
    },
    wire::SketchInferenceScopeView,
};

const WINDOW: &str = "Constraint Inference Scope";
const POSITION: [f32; 2] = [480., 200.];
const SIZE: [f32; 2] = [320., 190.];
const NO_SELECTION: &str = "Select sketch geometry first, then open this list again.";
const SCOPES: [(&str, SketchInferenceScope); 3] = [
    ("All geometry of the sketch", INFERENCE_SCOPE_ALL_GEOMETRY),
    ("Selected geometry", INFERENCE_SCOPE_SELECTED_GEOMETRY),
    (
        "Lines of the current command",
        INFERENCE_SCOPE_CURRENT_COMMAND,
    ),
];

/// Presentation-owned lifecycle; the host keeps the scope of each sketch.
#[derive(Default)]
pub(crate) struct InferenceScopeUi {
    dock: DockableState,
}

impl DockableWindow for InferenceScopeUi {}

impl InferenceScopeUi {
    pub(crate) fn register_dockable(&self, registry: &mut DockRegistry) -> Result<(), String> {
        registry.register::<Self>(WINDOW, &self.dock)
    }

    /// The window closes with the sketch.
    pub(crate) fn sync_before_docking(&self, state: &GuiCommandState) {
        if state.sketch_inference_scope.is_none() {
            self.dock.set_open(false);
        }
    }

    pub(crate) fn open(&self) {
        self.dock.set_open(true);
    }

    pub(crate) fn draw(&self, ui: &Ui, state: &GuiCommandState, actions: &mut Vec<GuiShellAction>) {
        let current = state.sketch_inference_scope.as_ref();
        let Some(current) = current.filter(|_| self.dock.is_open()) else {
            return;
        };
        Self::fit_dockable(ui, WINDOW, POSITION, SIZE);
        let (mut open, mut close) = (true, false);
        Self::dockable_window(ui, WINDOW, &mut open).build(|| {
            ui.plain_text("Infer relations of new lines from:");
            for (label, scope) in &SCOPES {
                actions.extend(scope_row(ui, state, current, (*label, scope)));
            }
            ui.spacing();
            close = ui.push_button("Close");
        });
        if !open || close {
            self.dock.set_open(false);
        }
    }
}

fn scope_row(
    ui: &Ui,
    state: &GuiCommandState,
    current: &SketchInferenceScopeView,
    (label, scope): (&str, &SketchInferenceScope),
) -> Option<GuiShellAction> {
    let request = request(state, current.sketch_index, scope);
    let disabled = ui.begin_disabled(request.is_none());
    let chosen = ui.radio_row(label, current.scope == *scope);
    drop(disabled);
    if request.is_none() && ui.is_item_hovered_with_flags(ItemHoveredFlags::ALLOW_WHEN_DISABLED) {
        ui.tooltip_text(NO_SELECTION);
    }
    request
        .filter(|_| chosen)
        .map(GuiShellAction::SetInferenceScope)
}

/// `None` when the scope needs a selection and the open sketch has none.
fn request(
    state: &GuiCommandState,
    sketch_index: i64,
    scope: &SketchInferenceScope,
) -> Option<SketchInferenceScopeView> {
    let selected = state.sketch_selection.entities.iter();
    let entities: Vec<u64> = match *scope == INFERENCE_SCOPE_SELECTED_GEOMETRY {
        true => selected.map(|(_, entity)| entity.0).collect(),
        false => Vec::new(),
    };
    if *scope == INFERENCE_SCOPE_SELECTED_GEOMETRY && entities.is_empty() {
        return None;
    }
    Some(SketchInferenceScopeView {
        sketch_index,
        scope: scope.clone(),
        entities: Some(entities),
    })
}
