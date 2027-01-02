// SPDX-License-Identifier: GPL-2.0-only
//! The dockable windows, task panels, and modal dialogs of the add-ins (#4217, #4411).

use super::{
    message_center::MessageCenter,
    messaging::DialogMemory,
    panel_controls::{GivenFields, append_log, find_control, patch_controls, set_references},
    panel_rules::{check_controls, check_modal, normalize_task_panel},
};
use crate::host::{decode_wire_arguments as decode, encode_wire_reply as encode};
use oblikovati_api::{Error, wire::*};
use oblikovati_command_core::AddInPanelSpecs;
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet};

/// Dockable-window methods.
pub const DOCKABLE_WINDOW_METHODS: [&str; 8] = [
    METHOD_DOCKABLE_WINDOWS_SET,
    METHOD_DOCKABLE_WINDOWS_SET_VISIBLE,
    METHOD_DOCKABLE_WINDOWS_SET_VALUE,
    METHOD_DOCKABLE_WINDOWS_SET_REFERENCES,
    METHOD_DOCKABLE_WINDOWS_PATCH_CONTROLS,
    METHOD_DOCKABLE_WINDOWS_APPEND_LOG,
    METHOD_DOCKABLE_WINDOWS_DELETE,
    METHOD_DOCKABLE_WINDOWS_LIST,
];

/// Task-panel methods.
pub const TASK_PANEL_METHODS: [&str; 3] = [
    METHOD_TASK_PANEL_SHOW,
    METHOD_TASK_PANEL_UPDATE,
    METHOD_TASK_PANEL_CLOSE,
];

/// Modal-dialog methods.
pub const MODAL_DIALOG_METHODS: [&str; 3] = [
    METHOD_DIALOGS_SHOW_MODAL,
    METHOD_DIALOGS_UPDATE_MODAL,
    METHOD_DIALOGS_CLOSE_MODAL,
];

/// The panels, the number of their changes, and the events that the add-ins did not get yet.
#[derive(Default)]
pub(crate) struct PanelStore {
    pub(super) specs: AddInPanelSpecs,
    pub(super) revision: u64,
    pub(super) events: Vec<Value>,
    pub(super) messages: MessageCenter,
    pub(super) last_progress: i64,
    /// The bars whose work the person wants to stop.
    pub(super) cancelled_progress: BTreeSet<i64>,
    pub(super) known_tips: BTreeMap<String, RegisterBalloonTipArgs>,
    pub(crate) memory: DialogMemory,
    /// The objects of the node that the person selected in a browser pane.
    pub(crate) lit_refs: Vec<String>,
    /// The tool that was active the last time that the window looked.
    pub(super) tool: Option<String>,
}

pub(super) type Reply = Result<Vec<u8>, Error>;

impl PanelStore {
    pub(crate) fn dispatch(&mut self, method: &str, request: &[u8]) -> Option<Reply> {
        if let Some(listed) = self.list(method) {
            return Some(listed);
        }
        let answered = self
            .answer_message(method, request)
            .or_else(|| self.messages.dispatch(method, request));
        if answered.is_some() {
            self.revision += 1;
            return answered;
        }
        let done = self
            .change_window(method, request)
            .or_else(|| self.change_task_panel(method, request))
            .or_else(|| self.change_modal(method, request))
            .or_else(|| self.change_surface(method, request))
            .or_else(|| self.change_pane(method, request))?;
        self.revision += 1;
        Some(done.and_then(|()| encode(&OKResult { ok: true })))
    }

    /// The methods that only read. They must not make the window copy the panels again.
    fn list(&self, method: &str) -> Option<Reply> {
        Some(match method {
            METHOD_DOCKABLE_WINDOWS_LIST => encode(&ListDockableWindowsResult {
                windows: Some(self.specs.windows.clone()),
            }),
            METHOD_MINI_TOOLBAR_LIST => self.list_toolbars(),
            METHOD_BROWSER_LIST_PANES => self.list_panes(),
            METHOD_ERRORS_LIST => encode(&self.messages.view()),
            _ => return None,
        })
    }

    fn change_window(&mut self, method: &str, request: &[u8]) -> Option<Result<(), Error>> {
        Some(match method {
            METHOD_DOCKABLE_WINDOWS_SET => self.set_window(request),
            METHOD_DOCKABLE_WINDOWS_SET_VISIBLE => self.show_window(request),
            METHOD_DOCKABLE_WINDOWS_SET_VALUE => self.set_value(request),
            METHOD_DOCKABLE_WINDOWS_SET_REFERENCES => self.replace_references(request),
            METHOD_DOCKABLE_WINDOWS_PATCH_CONTROLS => self.patch(request),
            METHOD_DOCKABLE_WINDOWS_APPEND_LOG => self.append(request),
            METHOD_DOCKABLE_WINDOWS_DELETE => self.delete_window(request),
            _ => return None,
        })
    }

    fn change_task_panel(&mut self, method: &str, request: &[u8]) -> Option<Result<(), Error>> {
        Some(match method {
            METHOD_TASK_PANEL_SHOW => self.show_task_panel(request),
            METHOD_TASK_PANEL_UPDATE => self.update_task_panel(request),
            METHOD_TASK_PANEL_CLOSE => decode(method, request).and_then(|args| {
                let args: CloseTaskPanelArgs = args;
                remove(&mut self.specs.task_panels, method, &args.id)
            }),
            _ => return None,
        })
    }

    fn change_modal(&mut self, method: &str, request: &[u8]) -> Option<Result<(), Error>> {
        Some(match method {
            METHOD_DIALOGS_SHOW_MODAL => self.show_modal(request),
            METHOD_DIALOGS_UPDATE_MODAL => self.update_modal(request),
            METHOD_DIALOGS_CLOSE_MODAL => decode(method, request).and_then(|args| {
                let args: CloseModalDialogArgs = args;
                remove(&mut self.specs.modals, method, &args.id)
            }),
            _ => return None,
        })
    }

    fn set_window(&mut self, request: &[u8]) -> Result<(), Error> {
        let args: SetDockableWindowArgs = decode(METHOD_DOCKABLE_WINDOWS_SET, request)?;
        let window = args.window;
        require_names(METHOD_DOCKABLE_WINDOWS_SET, &window.id, &window.title)?;
        check_controls(METHOD_DOCKABLE_WINDOWS_SET, window.controls.as_deref())?;
        let (id, visible) = (window.id.clone(), window.visible);
        let before = position(&self.specs.windows, &id).map(|at| self.specs.windows[at].visible);
        upsert(&mut self.specs.windows, window);
        if before.unwrap_or(false) != visible {
            self.tell_visible(&id, visible);
        }
        Ok(())
    }

    fn show_window(&mut self, request: &[u8]) -> Result<(), Error> {
        let args: SetDockableWindowVisibleArgs =
            decode(METHOD_DOCKABLE_WINDOWS_SET_VISIBLE, request)?;
        self.set_visible(METHOD_DOCKABLE_WINDOWS_SET_VISIBLE, &args.id, args.visible)
    }

    pub(super) fn set_visible(&mut self, by: &str, id: &str, visible: bool) -> Result<(), Error> {
        let window = named(&mut self.specs.windows, by, id)?;
        if std::mem::replace(&mut window.visible, visible) != visible {
            self.tell_visible(id, visible);
        }
        Ok(())
    }

    fn tell_visible(&mut self, id: &str, visible: bool) {
        self.events.push(json!(DockableWindowChangedEvent {
            type_: EVENT_DOCKABLE_WINDOW_CHANGED.into(),
            id: id.into(),
            visible,
        }));
    }

    fn set_value(&mut self, request: &[u8]) -> Result<(), Error> {
        let args: SetDockableWindowValueArgs = decode(METHOD_DOCKABLE_WINDOWS_SET_VALUE, request)?;
        let at = (args.window_id.as_str(), args.control_id.as_str());
        self.change_value(METHOD_DOCKABLE_WINDOWS_SET_VALUE, at, &args.value)
    }

    /// Set a value and tell the add-ins, because a program can fill a panel like a person.
    pub(super) fn change_value(
        &mut self,
        by: &str,
        (panel, control): (&str, &str),
        value: &str,
    ) -> Result<(), Error> {
        self.control(by, (panel, control))?.value = value.into();
        self.events.push(json!(PanelValueChangedEvent {
            type_: EVENT_PANEL_VALUE_CHANGED.into(),
            window_id: panel.into(),
            control_id: control.into(),
            value: value.into(),
        }));
        Ok(())
    }

    fn replace_references(&mut self, request: &[u8]) -> Result<(), Error> {
        let method = METHOD_DOCKABLE_WINDOWS_SET_REFERENCES;
        let args: SetDockableWindowReferencesArgs = decode(method, request)?;
        let at = (args.window_id.as_str(), args.control_id.as_str());
        self.change_references(method, at, args.refs.unwrap_or_default(), "")
    }

    pub(super) fn change_references(
        &mut self,
        by: &str,
        (panel, control): (&str, &str),
        refs: Vec<String>,
        action: &str,
    ) -> Result<(), Error> {
        set_references(self.control(by, (panel, control))?, &refs);
        self.events.push(json!(PanelReferencesChangedEvent {
            type_: EVENT_PANEL_REFERENCES_CHANGED.into(),
            window_id: panel.into(),
            control_id: control.into(),
            refs: Some(refs),
            action: action.into(),
        }));
        Ok(())
    }

    fn patch(&mut self, request: &[u8]) -> Result<(), Error> {
        let method = METHOD_DOCKABLE_WINDOWS_PATCH_CONTROLS;
        let args: PatchDockableWindowControlsArgs = decode(method, request)?;
        let patches = args.controls.unwrap_or_default();
        let given =
            GivenFields::read(request).map_err(|cause| Error(format!("{method}: {cause}")))?;
        let window = named(&mut self.specs.windows, method, &args.window_id)?;
        // A refused patch must not change a part of the window.
        let mut controls = window.controls.clone().unwrap_or_default();
        patch_controls(&mut controls, &patches, &given)
            .map_err(|cause| Error(format!("{method}: window {:?}: {cause}", args.window_id)))?;
        check_controls(method, Some(&controls))?;
        window.controls = Some(controls);
        Ok(())
    }

    fn append(&mut self, request: &[u8]) -> Result<(), Error> {
        let method = METHOD_DOCKABLE_WINDOWS_APPEND_LOG;
        let args: AppendDockableWindowLogArgs = decode(method, request)?;
        let control = self.control(method, (&args.window_id, &args.control_id))?;
        append_log(control, &args.lines.unwrap_or_default(), args.clear);
        Ok(())
    }

    fn delete_window(&mut self, request: &[u8]) -> Result<(), Error> {
        let args: DeleteDockableWindowArgs = decode(METHOD_DOCKABLE_WINDOWS_DELETE, request)?;
        let windows = &mut self.specs.windows;
        let visible = named(windows, METHOD_DOCKABLE_WINDOWS_DELETE, &args.id)?.visible;
        remove(windows, METHOD_DOCKABLE_WINDOWS_DELETE, &args.id)?;
        if visible {
            self.tell_visible(&args.id, false);
        }
        Ok(())
    }

    fn show_task_panel(&mut self, request: &[u8]) -> Result<(), Error> {
        let mut panel = decode::<ShowTaskPanelArgs>(METHOD_TASK_PANEL_SHOW, request)?.panel;
        require_names(METHOD_TASK_PANEL_SHOW, &panel.id, &panel.title)?;
        check_controls(METHOD_TASK_PANEL_SHOW, panel.controls.as_deref())?;
        normalize_task_panel(&mut panel);
        upsert(&mut self.specs.task_panels, panel);
        Ok(())
    }

    fn update_task_panel(&mut self, request: &[u8]) -> Result<(), Error> {
        let mut panel = decode::<UpdateTaskPanelArgs>(METHOD_TASK_PANEL_UPDATE, request)?.panel;
        let shown = named(
            &mut self.specs.task_panels,
            METHOD_TASK_PANEL_UPDATE,
            &panel.id,
        )?;
        check_controls(METHOD_TASK_PANEL_UPDATE, panel.controls.as_deref())?;
        normalize_task_panel(&mut panel);
        if panel.title.trim().is_empty() {
            panel.title.clone_from(&shown.title);
        }
        *shown = panel;
        Ok(())
    }

    fn show_modal(&mut self, request: &[u8]) -> Result<(), Error> {
        let mut dialog = decode::<ShowModalDialogArgs>(METHOD_DIALOGS_SHOW_MODAL, request)?.dialog;
        require_names(METHOD_DIALOGS_SHOW_MODAL, &dialog.id, &dialog.title)?;
        check_modal(METHOD_DIALOGS_SHOW_MODAL, &mut dialog)?;
        upsert(&mut self.specs.modals, dialog);
        Ok(())
    }

    fn update_modal(&mut self, request: &[u8]) -> Result<(), Error> {
        let method = METHOD_DIALOGS_UPDATE_MODAL;
        let mut dialog = decode::<UpdateModalDialogArgs>(method, request)?.dialog;
        let shown = named(&mut self.specs.modals, method, &dialog.id)?;
        if dialog.active_page_id.is_empty() {
            dialog.active_page_id.clone_from(&shown.active_page_id);
        }
        if dialog.title.trim().is_empty() {
            dialog.title.clone_from(&shown.title);
        }
        check_modal(method, &mut dialog)?;
        *shown = dialog;
        Ok(())
    }

    /// The control `control` of the window, task panel, or modal dialog `panel`.
    pub(super) fn control(
        &mut self,
        by: &str,
        (panel, control): (&str, &str),
    ) -> Result<&mut PanelControlSpec, Error> {
        let lists = panel_control_lists(&mut self.specs, by, panel)?;
        lists
            .into_iter()
            .flatten()
            .find_map(|controls| find_control(controls, control))
            .ok_or_else(|| {
                Error(format!(
                    "{by}: control {control:?}: expected a control of the panel {panel:?}"
                ))
            })
    }
}

fn panel_control_lists<'a>(
    specs: &'a mut AddInPanelSpecs,
    by: &str,
    panel: &str,
) -> Result<Vec<&'a mut Option<Vec<PanelControlSpec>>>, Error> {
    if let Some(at) = position(&specs.windows, panel) {
        Ok(vec![&mut specs.windows[at].controls])
    } else if let Some(at) = position(&specs.task_panels, panel) {
        Ok(vec![&mut specs.task_panels[at].controls])
    } else {
        Ok(modal_lists(named(&mut specs.modals, by, panel)?))
    }
}

fn modal_lists(dialog: &mut ModalDialogSpec) -> Vec<&mut Option<Vec<PanelControlSpec>>> {
    let pages = dialog.pages.iter_mut().flatten();
    std::iter::once(&mut dialog.controls)
        .chain(pages.map(|page| &mut page.controls))
        .collect()
}

/// A panel that the contract names by its ID.
pub(super) trait NamedPanel {
    fn id(&self) -> &str;
}

macro_rules! named_panels {
    ($($spec:ty),+) => {$(
        impl NamedPanel for $spec {
            fn id(&self) -> &str {
                &self.id
            }
        }
    )+};
}
named_panels!(
    DockableWindowSpec,
    TaskPanelSpec,
    ModalDialogSpec,
    MiniToolbarSpec,
    BrowserPaneSpec,
    ShowFileDialogArgs
);

fn position(panels: &[impl NamedPanel], id: &str) -> Option<usize> {
    panels.iter().position(|panel| panel.id() == id)
}

pub(super) fn named<'a, T: NamedPanel>(
    panels: &'a mut [T],
    by: &str,
    id: &str,
) -> Result<&'a mut T, Error> {
    let known = panels.iter().map(|panel| panel.id().to_owned()).collect();
    let known: Vec<String> = known;
    panels
        .iter_mut()
        .find(|panel| panel.id() == id)
        .ok_or_else(|| Error(format!("{by}: panel {id:?}: expected one of {known:?}")))
}

pub(super) fn upsert<T: NamedPanel>(panels: &mut Vec<T>, panel: T) {
    match position(panels, panel.id()) {
        Some(at) => panels[at] = panel,
        None => panels.push(panel),
    }
}

pub(super) fn remove<T: NamedPanel>(panels: &mut Vec<T>, by: &str, id: &str) -> Result<(), Error> {
    named(panels, by, id)?;
    panels.retain(|panel| panel.id() != id);
    Ok(())
}

pub(super) fn require_names(by: &str, id: &str, title: &str) -> Result<(), Error> {
    if id.trim().is_empty() || title.trim().is_empty() {
        return Err(Error(format!(
            "{by}: id {id:?}, title {title:?}: expected both with text"
        )));
    }
    Ok(())
}
