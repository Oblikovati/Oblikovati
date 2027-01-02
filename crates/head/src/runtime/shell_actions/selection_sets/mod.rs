// SPDX-License-Identifier: GPL-2.0-only
//! Create Selection Set and the Selection Sets lister (#4405).
//!
//! The part has the sets: undo, save and open include them.

use crate::runtime::{
    DesktopRuntime,
    object_looks::{options_panel, text_of},
    shell_actions::WireRequest,
};
use oblikovati_api::wire::{
    METHOD_SELECTION_SETS_CREATE, METHOD_SELECTION_SETS_DELETE, METHOD_SELECTION_SETS_DUPLICATE,
    METHOD_SELECTION_SETS_SET_EXCLUSIVE, METHOD_SELECTION_SETS_SET_MEMBERS, SelectionSet,
    SelectionSetNameArgs, SelectionSetResult, SelectionSetsCreateArgs,
    SelectionSetsSetExclusiveArgs, SelectionSetsSetMembersArgs,
};
use oblikovati_command_core::{PanelControlSpec, PanelValue, PropertyPanelSpec};
use oblikovati_foundation::{Diagnostic, Severity};
use oblikovati_workspace::DocumentFiles;
use serde::Serialize;

const CREATE: &str = "Select.CreateSet";
const LISTER: &str = "Select.SelectionSets";
/// The labels of the fields, which are also their names.
const NAME: &str = "Set Name";
const MEMBERS: &str = "Members";
const MULTIPLE: &str = "Multiple";
const EXCLUSIVE: &str = "Exclusive";
const UPDATE: &str = "Update";
const AUTO: &str = "Auto Update";
const MANUAL: &str = "Manual Update";
const SET: &str = "Set";
const VISIBLE: &str = "Visible";
const ADD: &str = "Add Set";
const DUPLICATE: &str = "Duplicate Set";
const DELETE: &str = "Delete Set";
const ASSIGN: &str = "Assign Members";
const PICK: &str = "Update Selection";

/// What the lister shows. It is not a part of the document.
#[derive(Debug, Default)]
pub(in crate::runtime) struct SetLister {
    chosen: String,
    /// A click on a set also picks its members. Without this, Update Selection picks them.
    picks_at_once: bool,
}

/// A field with buttons for the `options`.
pub(in crate::runtime) fn radio(
    label: &str,
    options: Vec<String>,
    selected: &str,
) -> PanelControlSpec {
    PanelControlSpec::EnumChoice {
        id: label.into(),
        label: label.into(),
        options,
        selected: selected.into(),
        radio: true,
    }
}

fn toggle(label: &str, checked: bool) -> PanelControlSpec {
    PanelControlSpec::Toggle {
        id: label.into(),
        label: label.into(),
        checked,
    }
}

fn button(label: &str, enabled: bool) -> PanelControlSpec {
    PanelControlSpec::Button {
        id: label.into(),
        label: label.into(),
        enabled,
    }
}

/// The option that a radio field of the panel has.
pub(in crate::runtime) fn option_of(panel: &PropertyPanelSpec, field: &str) -> String {
    let mut controls = panel.sections.iter().flat_map(|section| &section.controls);
    let found = controls.find_map(|control| match control {
        PanelControlSpec::EnumChoice { id, selected, .. } if id == field => Some(selected.clone()),
        _ => None,
    });
    found.unwrap_or_default()
}

fn named(set: &str) -> SelectionSetNameArgs {
    SelectionSetNameArgs { name: set.into() }
}

fn create_panel(name: String) -> PropertyPanelSpec {
    let name = PanelControlSpec::TextInput {
        id: NAME.into(),
        label: NAME.into(),
        value: name,
        required: false,
    };
    let members = radio(
        MEMBERS,
        [MULTIPLE, EXCLUSIVE].map(Into::into).into(),
        MULTIPLE,
    );
    options_panel([CREATE, "Create Selection Set"], vec![name, members])
}

fn set_named<'a>(sets: &'a [SelectionSet], name: &str) -> Option<&'a SelectionSet> {
    sets.iter().find(|set| set.name == name)
}

fn lister_panel(lister: &SetLister, sets: &[SelectionSet], is_visible: bool) -> PropertyPanelSpec {
    let update = if lister.picks_at_once { AUTO } else { MANUAL };
    let mut controls = vec![radio(UPDATE, [AUTO, MANUAL].map(Into::into).into(), update)];
    let names: Vec<String> = sets.iter().map(|set| set.name.clone()).collect();
    controls.push(match names.is_empty() {
        true => PanelControlSpec::Note {
            id: SET.into(),
            text: "No selection sets to display.".into(),
        },
        false => radio(SET, names, &lister.chosen),
    });
    let chosen = set_named(sets, &lister.chosen);
    if let Some(set) = chosen {
        controls.push(toggle(EXCLUSIVE, set.exclusive));
        controls.push(toggle(VISIBLE, is_visible));
    }
    controls.push(button(ADD, true));
    controls.extend([DUPLICATE, DELETE, ASSIGN, PICK].map(|it| button(it, chosen.is_some())));
    options_panel([LISTER, "Selection Sets"], controls)
}

impl<F: DocumentFiles> DesktopRuntime<F> {
    /// `false` when `command` is another command.
    pub(super) fn try_selection_set_command(&mut self, command: &str) -> Result<bool, String> {
        let panel = match command {
            CREATE => create_panel(self.free_set_name()),
            LISTER => self.set_lister_panel()?,
            _ => return Ok(false),
        };
        self.dismiss_all_domain_panels(true);
        self.shell.close_property_panel();
        self.shell.open_property_panel(panel);
        Ok(true)
    }

    fn set_panel_command(&self) -> Option<&'static str> {
        let open = &self.shell.property_panel().active_spec()?.command_id;
        [CREATE, LISTER].into_iter().find(|command| command == open)
    }

    /// The view stays free, because Assign Members takes the picks of the user.
    pub(in crate::runtime) fn set_lister_is_open(&self) -> bool {
        self.set_panel_command() == Some(LISTER)
    }

    /// The sets of the active document. A document that is no part has none.
    pub(in crate::runtime) fn selection_sets(&self) -> Vec<SelectionSet> {
        let part = self.workspace.active_document().and_then(|it| it.as_part());
        part.map_or_else(Vec::new, |part| part.document().selection_sets())
    }

    fn free_set_name(&self) -> String {
        let part = self.workspace.active_document().and_then(|it| it.as_part());
        part.map_or_else(String::new, |it| it.document().free_selection_set_name())
    }

    /// Send the same request as an add-in, as the undo step `step`.
    fn send_set_request(
        &mut self,
        step: &str,
        (method, args): (&'static str, &impl Serialize),
    ) -> Result<Vec<u8>, String> {
        let request = WireRequest::new(method, args)?;
        let mut reply = Vec::new();
        self.in_one_step(step, |rt| {
            reply = rt.request_reply(&request)?;
            Ok(())
        })?;
        Ok(reply)
    }

    /// The name of the set that the request made.
    fn made_set(
        &mut self,
        step: &str,
        request: (&'static str, &impl Serialize),
    ) -> Result<String, String> {
        let reply = self.send_set_request(step, request)?;
        let reply: SelectionSetResult = serde_json::from_slice(&reply)
            .map_err(|cause| format!("{} reply: expected its API result: {cause}", request.0))?;
        Ok(reply.set.name)
    }

    fn set_lister_panel(&mut self) -> Result<PropertyPanelSpec, String> {
        let sets = self.selection_sets();
        let chosen = set_named(&sets, &self.frame.set_lister.chosen);
        let members = chosen.and_then(|set| set.members.clone());
        let members = members.unwrap_or_default();
        let mut bodies = self.listed_bodies()?.into_iter();
        let is_visible = !bodies.any(|body| members.contains(&body.key) && !body.visible);
        Ok(lister_panel(&self.frame.set_lister, &sets, is_visible))
    }

    /// `false` when another panel is open. A refused name keeps the panel open.
    pub(in crate::runtime) fn commit_set_panel(&mut self) -> bool {
        let spec = self.shell.property_panel().active_spec().cloned();
        let Some((panel, command)) = spec.zip(self.set_panel_command()) else {
            return false;
        };
        if command == CREATE
            && let Err(cause) = self.create_selection_set(&panel)
        {
            let diagnostic = Diagnostic::new(Severity::Error, command, &cause);
            self.shell.property_panel_mut().push_diagnostic(diagnostic);
            self.status_message = cause;
            return true;
        }
        self.shell.close_property_panel();
        true
    }

    fn create_selection_set(&mut self, panel: &PropertyPanelSpec) -> Result<(), String> {
        let members = self.picked_members()?;
        let count = members.len();
        let args = SelectionSetsCreateArgs {
            name: text_of(panel, NAME)?.into(),
            exclusive: option_of(panel, MEMBERS) == EXCLUSIVE,
            members: Some(members),
        };
        let request = (METHOD_SELECTION_SETS_CREATE, &args);
        let name = self.made_set("Create Selection Set", request)?;
        self.status_message = format!("{name}: {count} members");
        self.frame.set_lister.chosen = name;
        Ok(())
    }

    fn picked_members(&mut self) -> Result<Vec<String>, String> {
        let keys = self.picked_keys()?;
        match keys.is_empty() {
            true => Err("Pick one or more objects for the selection set".into()),
            false => Ok(keys),
        }
    }

    /// A change in the lister has its effect at once. `false` when another panel is open.
    pub(in crate::runtime) fn edit_set_lister(&mut self, field: &str, value: &PanelValue) -> bool {
        if !self.set_lister_is_open() {
            return false;
        }
        let done = self.change_lister(field, value).and_then(|()| {
            // Add Set opened its own panel.
            if self.set_lister_is_open() {
                let panel = self.set_lister_panel()?;
                self.shell.update_property_panel(panel);
            }
            Ok(())
        });
        if let Err(cause) = done {
            self.status_message = cause;
        }
        true
    }

    fn change_lister(&mut self, field: &str, value: &PanelValue) -> Result<(), String> {
        let chosen = self.frame.set_lister.chosen.clone();
        match (field, value) {
            (UPDATE, PanelValue::Choice(mode)) => {
                self.frame.set_lister.picks_at_once = mode == AUTO;
                Ok(())
            }
            (SET, PanelValue::Choice(name)) => self.choose_set(name),
            (EXCLUSIVE, PanelValue::Toggle(on)) => self.make_exclusive(chosen, *on),
            (VISIBLE, PanelValue::Toggle(on)) => self.show_members(&chosen, *on),
            (ADD, _) => self.try_selection_set_command(CREATE).map(drop),
            (button, _) => self.run_set_button(button, &chosen),
        }
    }

    fn run_set_button(&mut self, button: &str, chosen: &str) -> Result<(), String> {
        match button {
            DUPLICATE => {
                let request = (METHOD_SELECTION_SETS_DUPLICATE, &named(chosen));
                self.frame.set_lister.chosen = self.made_set(DUPLICATE, request)?;
                Ok(())
            }
            DELETE => {
                let request = (METHOD_SELECTION_SETS_DELETE, &named(chosen));
                self.send_set_request(DELETE, request).map(drop)
            }
            ASSIGN => self.assign_picks(chosen),
            PICK => self.pick_set(chosen),
            _ => Err(format!("Selection Sets: unknown field {button:?}")),
        }
    }

    fn make_exclusive(&mut self, name: String, exclusive: bool) -> Result<(), String> {
        let args = SelectionSetsSetExclusiveArgs { name, exclusive };
        let request = (METHOD_SELECTION_SETS_SET_EXCLUSIVE, &args);
        self.send_set_request("Exclusive Set", request).map(drop)
    }

    fn assign_picks(&mut self, set: &str) -> Result<(), String> {
        let args = SelectionSetsSetMembersArgs {
            name: set.into(),
            members: Some(self.picked_members()?),
        };
        let request = (METHOD_SELECTION_SETS_SET_MEMBERS, &args);
        self.send_set_request(ASSIGN, request).map(drop)
    }

    fn choose_set(&mut self, name: &str) -> Result<(), String> {
        self.frame.set_lister.chosen = name.into();
        match self.frame.set_lister.picks_at_once {
            true => self.pick_set(name),
            false => Ok(()),
        }
    }

    fn pick_set(&mut self, name: &str) -> Result<(), String> {
        let items = self.workspace.selection_set_items(name);
        let (items, note) = items.map_err(|cause| cause.to_string())?;
        self.show_picked(items);
        if let Some(note) = note {
            self.status_message = note;
        }
        Ok(())
    }

    /// The bodies have the state, and not the set.
    fn show_members(&mut self, name: &str, visible: bool) -> Result<(), String> {
        let sets = self.selection_sets();
        let members = set_named(&sets, name).and_then(|set| set.members.clone());
        let members = members.unwrap_or_default();
        let mut bodies = self.listed_bodies()?;
        bodies.retain(|body| members.contains(&body.key) && body.visible != visible);
        self.in_one_step("Visibility of a Set", |rt| {
            let mut bodies = bodies.iter();
            bodies.try_for_each(|body| rt.set_body_state(body, visible))
        })
    }
}

#[cfg(test)]
mod tests;
