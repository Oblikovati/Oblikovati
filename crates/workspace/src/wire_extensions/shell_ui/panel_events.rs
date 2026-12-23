// SPDX-License-Identifier: GPL-2.0-only
//! What a person does in an add-in panel changes the panel, and the add-ins hear it (#4411).

use super::panels::{PanelStore, named, remove};
use crate::selection::SelectionItem;
use oblikovati_api::{Error, wire::*};
use oblikovati_command_core::{AddInControlId, AddInModalAction, AddInPanelEvent, AddInPanelSpecs};
use serde_json::{Value, json};

/// The panel events have no wire method of their own; this name goes into their errors.
const BY_USER: &str = "add-in panel";

impl PanelStore {
    /// The number of the last change. The window reads the panels again only after a change.
    pub(crate) fn revision(&self) -> u64 {
        self.revision
    }

    /// The events that the add-ins did not get yet.
    pub(crate) fn take_events(&mut self) -> Vec<Value> {
        std::mem::take(&mut self.events)
    }

    /// The panels that the environment `active` shows. A closed window stays out.
    pub(crate) fn shown(&self, active: Option<&str>) -> AddInPanelSpecs {
        let mut specs = self.specs.clone();
        specs.windows.retain(|window| {
            let owner = window.placement.as_deref().map(|at| &at.environment_id);
            let here = owner.is_none_or(|id| id.is_empty() || Some(id.as_str()) == active);
            window.visible && here
        });
        specs
    }

    /// Apply one action of a person. `selected` is the selection of the model.
    pub(crate) fn apply(
        &mut self,
        event: AddInPanelEvent,
        selected: &[SelectionItem],
    ) -> Result<(), Error> {
        self.revision += 1;
        match event {
            AddInPanelEvent::ValueChanged { at, value } => {
                self.change_value(BY_USER, (&at.panel, &at.control), &value)
            }
            AddInPanelEvent::SelectionAdded { at } => self.add_selection(&at, selected),
            AddInPanelEvent::ReferenceRemoved { at, reference } => {
                let mut refs = self.references(&at)?;
                refs.retain(|known| *known != reference);
                self.change_references(BY_USER, (&at.panel, &at.control), refs, "remove")
            }
            AddInPanelEvent::ReferencesCleared { at } => {
                self.change_references(BY_USER, (&at.panel, &at.control), Vec::new(), "remove")
            }
            AddInPanelEvent::WindowClosed { window } => self.set_visible(BY_USER, &window, false),
            other => self.answer_dialog(other),
        }
    }

    fn answer_dialog(&mut self, event: AddInPanelEvent) -> Result<(), Error> {
        match event {
            AddInPanelEvent::TaskPanelApplied { panel } => {
                named(&mut self.specs.task_panels, BY_USER, &panel)?;
                self.tell(TaskPanelAppliedEvent {
                    type_: EVENT_TASK_PANEL_APPLIED.into(),
                    id: panel,
                });
            }
            AddInPanelEvent::TaskPanelClosed { panel, accepted } => {
                remove(&mut self.specs.task_panels, BY_USER, &panel)?;
                self.tell(TaskPanelClosedEvent {
                    type_: EVENT_TASK_PANEL_CLOSED.into(),
                    id: panel,
                    accepted,
                });
            }
            AddInPanelEvent::ModalAction {
                dialog,
                action,
                page,
            } => self.modal_action(dialog, action, page)?,
            AddInPanelEvent::ModalClosed { dialog, accepted } => {
                remove(&mut self.specs.modals, BY_USER, &dialog)?;
                self.tell(ModalDialogClosedEvent {
                    type_: EVENT_MODAL_DIALOG_CLOSED.into(),
                    id: dialog,
                    accepted,
                });
            }
            other => self.click_breadcrumb(other)?,
        }
        Ok(())
    }

    fn modal_action(
        &mut self,
        dialog: String,
        action: AddInModalAction,
        page: String,
    ) -> Result<(), Error> {
        let shown = named(&mut self.specs.modals, BY_USER, &dialog)?;
        if action == AddInModalAction::PageChanged {
            shown.active_page_id.clone_from(&page);
        }
        self.tell(ModalDialogActionEvent {
            type_: EVENT_MODAL_DIALOG_ACTION.into(),
            id: dialog,
            action: action.wire_name().into(),
            page_id: page,
        });
        Ok(())
    }

    fn click_breadcrumb(&mut self, event: AddInPanelEvent) -> Result<(), Error> {
        let AddInPanelEvent::BreadcrumbClicked { window, breadcrumb } = event else {
            return Err(Error(format!("{BY_USER}: unknown event {event:?}")));
        };
        named(&mut self.specs.windows, BY_USER, &window)?;
        self.tell(PanelBreadcrumbClickedEvent {
            type_: EVENT_PANEL_BREADCRUMB_CLICKED.into(),
            window_id: window,
            breadcrumb_id: breadcrumb,
        });
        Ok(())
    }

    fn references(&mut self, at: &AddInControlId) -> Result<Vec<String>, Error> {
        let rows = &self.control(BY_USER, (&at.panel, &at.control))?.rows;
        Ok(rows.iter().flatten().map(|row| row.ref_.clone()).collect())
    }

    /// Add the selected objects that the list accepts; the list keeps each object one time.
    fn add_selection(
        &mut self,
        at: &AddInControlId,
        selected: &[SelectionItem],
    ) -> Result<(), Error> {
        let place = (at.panel.as_str(), at.control.as_str());
        let accepts = self.control(BY_USER, place)?.accepts.clone();
        let accepts = accepts.unwrap_or_default();
        let mut refs = self.references(at)?;
        let before = refs.len();
        for item in selected {
            let kind = json!(item.kind);
            let fits = accepts.is_empty() || accepts.iter().any(|name| kind == name.as_str());
            if fits && !refs.contains(&item.reference_key) {
                refs.push(item.reference_key.clone());
            }
        }
        if refs.len() == before {
            return Err(Error(format!(
                "Select an object for the list first; it accepts {}.",
                accepted_names(&accepts)
            )));
        }
        self.change_references(BY_USER, place, refs, "add")
    }

    fn tell(&mut self, event: impl serde::Serialize) {
        self.events.push(json!(event));
    }
}

fn accepted_names(accepts: &[String]) -> String {
    match accepts.is_empty() {
        true => "each object of the model".into(),
        false => accepts.join(", "),
    }
}
