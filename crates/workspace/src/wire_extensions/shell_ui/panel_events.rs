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

    /// Refuse a layout that names a window or a pane that no add-in declared.
    pub(crate) fn require_shown(&self, layout: &WorkspaceLayoutSpec) -> Result<(), Error> {
        let windows: Vec<&str> = self.specs.windows.iter().map(|one| &*one.id).collect();
        let panes: Vec<&str> = self
            .specs
            .browser_panes
            .iter()
            .map(|one| &*one.id)
            .collect();
        let sides = [&layout.right_window_i_ds, &layout.bottom_window_i_ds];
        let named = sides.into_iter().flatten().flatten();
        let named = named.chain([&layout.viewport_split_window_id]);
        let window = named.map(|id| (id, &windows));
        let mut all = window.chain([(&layout.left_browser_pane_id, &panes)]);
        match all.find(|(id, known)| !id.is_empty() && !known.contains(&id.as_str())) {
            Some((id, known)) => Err(Error(format!(
                "{METHOD_UI_SET_WORKSPACE_LAYOUT}: panel {id:?}: expected one of {known:?}"
            ))),
            None => Ok(()),
        }
    }

    /// The panels that the environment `active` shows. A closed window stays out.
    pub(crate) fn shown(&self, active: Option<&str>) -> AddInPanelSpecs {
        let mut specs = self.specs.clone();
        specs.windows.retain(|window| {
            let owner = window.placement.as_deref().map(|at| &at.environment_id);
            let here = owner.is_none_or(|id| id.is_empty() || Some(id.as_str()) == active);
            window.visible && here
        });
        specs.mini_toolbars.retain(|toolbar| toolbar.visible);
        specs.messages = self.messages.open.then(|| self.messages.view());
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
                self.remove_reference(&at, &reference)
            }
            AddInPanelEvent::ReferencesCleared { at } => self.clear_references(&at),
            AddInPanelEvent::WindowClosed { window } => self.set_visible(BY_USER, &window, false),
            other => self.answer_dialog(other),
        }
    }

    fn clear_references(&mut self, at: &AddInControlId) -> Result<(), Error> {
        self.change_references(BY_USER, (&at.panel, &at.control), Vec::new(), "remove")
    }

    fn remove_reference(&mut self, at: &AddInControlId, reference: &str) -> Result<(), Error> {
        let mut refs = self.references(at)?;
        refs.retain(|known| known != reference);
        self.change_references(BY_USER, (&at.panel, &at.control), refs, "remove")
    }

    fn answer_dialog(&mut self, event: AddInPanelEvent) -> Result<(), Error> {
        match event {
            AddInPanelEvent::TaskPanelApplied { panel } => self.apply_task_panel(panel),
            AddInPanelEvent::TaskPanelClosed { panel, accepted } => {
                self.close_task_panel(panel, accepted)
            }
            AddInPanelEvent::ModalAction {
                dialog,
                action,
                page,
            } => self.modal_action(dialog, action, page),
            AddInPanelEvent::ModalClosed { dialog, accepted } => self.close_modal(dialog, accepted),
            other => self.answer_notice(other),
        }
    }

    fn apply_task_panel(&mut self, panel: String) -> Result<(), Error> {
        named(&mut self.specs.task_panels, BY_USER, &panel)?;
        self.tell(TaskPanelAppliedEvent {
            type_: EVENT_TASK_PANEL_APPLIED.into(),
            id: panel,
        });
        Ok(())
    }

    fn close_task_panel(&mut self, panel: String, accepted: bool) -> Result<(), Error> {
        remove(&mut self.specs.task_panels, BY_USER, &panel)?;
        self.tell(TaskPanelClosedEvent {
            type_: EVENT_TASK_PANEL_CLOSED.into(),
            id: panel,
            accepted,
        });
        Ok(())
    }

    fn close_modal(&mut self, dialog: String, accepted: bool) -> Result<(), Error> {
        remove(&mut self.specs.modals, BY_USER, &dialog)?;
        self.tell(ModalDialogClosedEvent {
            type_: EVENT_MODAL_DIALOG_CLOSED.into(),
            id: dialog,
            accepted,
        });
        Ok(())
    }

    fn answer_notice(&mut self, event: AddInPanelEvent) -> Result<(), Error> {
        match event {
            AddInPanelEvent::PromptAnswered {
                prompt,
                answer,
                remembered,
            } => self.answer_prompt(&prompt, answer, remembered),
            AddInPanelEvent::FilesChosen { dialog, paths } => self.choose_files(dialog, paths),
            AddInPanelEvent::ProgressCancelled { bar } => self.cancel_progress(bar),
            AddInPanelEvent::BalloonTipClicked { tip } => self.click_balloon_tip(tip),
            AddInPanelEvent::BalloonTipClosed { tip, suppressed } => {
                self.close_or_suppress_tip(tip, suppressed)
            }
            AddInPanelEvent::MessagesClosed => {
                self.messages.open = false;
                Ok(())
            }
            other => self.answer_surface(other),
        }
    }

    fn close_or_suppress_tip(&mut self, tip: String, suppressed: bool) -> Result<(), Error> {
        self.close_balloon_tip(&tip)?;
        if suppressed {
            self.memory.hidden_tips.insert(tip);
        }
        Ok(())
    }

    fn click_balloon_tip(&mut self, tip: String) -> Result<(), Error> {
        self.close_balloon_tip(&tip)?;
        self.tell(BalloonTipClickedEvent {
            type_: EVENT_BALLOON_TIP_CLICKED.into(),
            id: tip,
        });
        Ok(())
    }

    fn answer_surface(&mut self, event: AddInPanelEvent) -> Result<(), Error> {
        match event {
            AddInPanelEvent::MiniToolbarChanged {
                toolbar,
                control,
                value,
            } => self.change_toolbar_value(toolbar, &control, &value),
            AddInPanelEvent::MiniToolbarCommitted { toolbar, gesture } => {
                self.commit_toolbar(toolbar, gesture)
            }
            AddInPanelEvent::BrowserNodeUsed {
                pane,
                node,
                gesture,
                menu_item,
            } => self.use_node((pane, node), gesture, menu_item),
            other => self.click_breadcrumb(other),
        }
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
        let accepts = self
            .control(BY_USER, place)?
            .accepts
            .clone()
            .unwrap_or_default();
        let mut refs = self.references(at)?;
        let before = refs.len();
        append_accepted_refs(&mut refs, selected, &accepts);
        if refs.len() == before {
            return Err(no_accepted_selection(&accepts));
        }
        self.change_references(BY_USER, place, refs, "add")
    }

    pub(super) fn tell(&mut self, event: impl serde::Serialize) {
        self.events.push(json!(event));
    }
}

fn no_accepted_selection(accepts: &[String]) -> Error {
    let names = accepted_names(accepts);
    Error(format!(
        "Select an object for the list first; it accepts {names}."
    ))
}

fn append_accepted_refs(refs: &mut Vec<String>, selected: &[SelectionItem], accepts: &[String]) {
    for item in selected {
        let kind = json!(item.kind);
        let fits = accepts.is_empty() || accepts.iter().any(|name| kind == name.as_str());
        if fits && !refs.contains(&item.reference_key) {
            refs.push(item.reference_key.clone());
        }
    }
}

fn accepted_names(accepts: &[String]) -> String {
    match accepts.is_empty() {
        true => "each object of the model".into(),
        false => accepts.join(", "),
    }
}
