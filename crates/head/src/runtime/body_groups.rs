// SPDX-License-Identifier: GPL-2.0-only
//! Group and Ungroup: the user picks the members of a group together (#4405). A member keeps its
//! layer, because the document keeps the group as attributes of the member.

use super::{
    DesktopRuntime,
    body_flags::BodyAttribute,
    object_looks::{options_panel, text_of},
    shell_actions::body_visibility::is_picked,
};
use oblikovati_api::{types::VariantValue, wire::BodyInfo};
use oblikovati_command_core::{PanelControlSpec, PropertyPanelSpec};
use oblikovati_foundation::{Diagnostic, Severity};
use oblikovati_gui::{GuiBrowserBody, GuiBrowserGroup, GuiModelBrowser};
use oblikovati_workspace::DocumentFiles;
use std::collections::{BTreeMap, BTreeSet};

const GROUP: &str = "Edit.Group";
const UNGROUP: &str = "Edit.Ungroup";
const TITLE: &str = "Group";
/// The label of the field, which is also its name.
const NAME: &str = "Name";
const GROUP_NAME: BodyAttribute = ["oblikovati.group", "name"];
/// The place of the member in its group.
const PLACE: BodyAttribute = ["oblikovati.group", "place"];

/// The keys of the members in their order, for each name.
pub(super) type BodyGroups = BTreeMap<String, Vec<String>>;

fn groups_of(
    names: BTreeMap<String, VariantValue>,
    places: &BTreeMap<String, VariantValue>,
) -> BodyGroups {
    let place = |key: &String| match places.get(key) {
        Some(VariantValue::Integer(place)) => *place,
        _ => i64::MAX,
    };
    let mut groups = BodyGroups::new();
    for (key, name) in names {
        if let VariantValue::String(name) = name {
            groups.entry(name).or_default().push(key);
        }
    }
    for members in groups.values_mut() {
        members.sort_by_key(place);
    }
    groups
}

/// The first of "Group1", "Group2", ... that is free.
fn free_name(groups: &BodyGroups) -> String {
    let mut names = (1..).map(|number| format!("{TITLE}{number}"));
    let free = names.find(|name| !groups.contains_key(name));
    free.unwrap_or_default()
}

fn group_panel(name: String) -> PropertyPanelSpec {
    let name = PanelControlSpec::TextInput {
        id: NAME.into(),
        label: NAME.into(),
        value: name,
        required: true,
    };
    options_panel([GROUP, TITLE], vec![name])
}

/// Take the row of one body out of the lists of bodies and curves.
fn take_row(browser: &mut GuiModelBrowser, key: &str) -> Option<GuiBrowserBody> {
    let lists = [
        &mut browser.bodies,
        &mut browser.surface_bodies,
        &mut browser.curve_bodies,
    ];
    lists.into_iter().find_map(|list| {
        let at = list.iter().position(|body| body.key == key)?;
        Some(list.remove(at))
    })
}

/// All curves have the same automatic name, thus a member has the name of its feature.
fn take_members(
    browser: &mut GuiModelBrowser,
    keys: &[String],
    named: &BTreeSet<String>,
) -> Vec<GuiBrowserBody> {
    let mut members = Vec::new();
    for key in keys {
        let Some(mut member) = take_row(browser, key) else {
            continue;
        };
        let own = browser.features.iter().find(|it| it.id == member.feature);
        if let Some(feature) = own.filter(|_| !named.contains(key)) {
            member.name.clone_from(&feature.name);
        }
        members.push(member);
    }
    members
}

/// Put the rows of the members below the row of their group.
/// `named` has the keys of the bodies that have a name from the user.
fn nest_groups(browser: &mut GuiModelBrowser, groups: BodyGroups, named: &BTreeSet<String>) {
    let groups = groups.into_iter().map(|(name, keys)| GuiBrowserGroup {
        name,
        members: take_members(browser, &keys, named),
    });
    // A member can be away, because an undo or an edit removed its feature.
    let shown = groups.filter(|group| !group.members.is_empty());
    browser.groups = shown.collect();
}

impl<F: DocumentFiles> DesktopRuntime<F> {
    pub(super) fn try_group_command(&mut self, command: &str) -> Result<bool, String> {
        match command {
            GROUP => self.start_group()?,
            UNGROUP => self.ungroup_picked()?,
            _ => return Ok(false),
        }
        Ok(true)
    }

    pub(super) fn body_groups(&mut self) -> Result<BodyGroups, String> {
        let names = self.body_attributes(GROUP_NAME)?;
        if names.is_empty() {
            return Ok(BodyGroups::new());
        }
        let places = self.body_attributes(PLACE)?;
        Ok(groups_of(names, &places))
    }

    /// Put the groups into the rows of the open part.
    pub(super) fn nest_group_rows(&mut self, browser: &mut GuiModelBrowser) -> Result<(), String> {
        let groups = self.body_groups()?;
        let part = self.workspace.active_document().and_then(|it| it.as_part());
        let has_name = |key: &&String| {
            part.is_some_and(|part| part.document().body_name(key.as_str()).is_some())
        };
        let named = groups.values().flatten().filter(has_name).cloned();
        let named = named.collect();
        nest_groups(browser, groups, &named);
        Ok(())
    }

    fn start_group(&mut self) -> Result<(), String> {
        if !self.is_active_part() {
            return Err("Group: expected an open part".into());
        }
        let name = free_name(&self.body_groups()?);
        self.dismiss_all_domain_panels(true);
        self.shell.open_property_panel(group_panel(name));
        Ok(())
    }

    pub(super) fn group_panel_is_open(&self) -> bool {
        let spec = self.shell.property_panel().active_spec();
        spec.is_some_and(|spec| spec.command_id == GROUP)
    }

    /// `false` when another panel is open. A refused name keeps the panel open.
    pub(super) fn commit_group_panel(&mut self) -> bool {
        let spec = self.shell.property_panel().active_spec().cloned();
        let Some(panel) = spec.filter(|_| self.group_panel_is_open()) else {
            return false;
        };
        let name = text_of(&panel, NAME).map(str::to_owned);
        match name.and_then(|name| self.group_picked(&name)) {
            Err(cause) => {
                let diagnostic = Diagnostic::new(Severity::Error, GROUP, &cause);
                self.shell.property_panel_mut().push_diagnostic(diagnostic);
                self.status_message = cause;
            }
            Ok(()) => self.shell.close_property_panel(),
        }
        true
    }

    /// The members have the order of the picks. A member of another group goes to the new one.
    fn group_picked(&mut self, name: &str) -> Result<(), String> {
        if name.is_empty() || self.body_groups()?.contains_key(name) {
            return Err(format!("Group name {name:?}: expected a new name"));
        }
        let keys = self.keys_in_pick_order()?;
        if keys.is_empty() {
            return Err("Group: nothing selected".into());
        }
        self.in_one_step(TITLE, |rt| rt.write_group(name, &keys))?;
        self.pick_group(name)?;
        self.status_message = format!("{name}: {} objects", keys.len());
        Ok(())
    }

    fn write_group(&mut self, name: &str, keys: &[String]) -> Result<(), String> {
        for (place, key) in (0_i64..).zip(keys) {
            let text = VariantValue::String(name.into());
            self.write_body_attribute(GROUP_NAME, key, Some(text))?;
            self.write_body_attribute(PLACE, key, Some(VariantValue::Integer(place)))?;
        }
        Ok(())
    }

    fn keys_in_pick_order(&mut self) -> Result<Vec<String>, String> {
        let items = self.picked_items()?;
        let bodies = self.picked_bodies()?;
        let place = |body: &BodyInfo| {
            let is_own = |item: &String| is_picked(body, std::slice::from_ref(item));
            items.iter().position(is_own)
        };
        let mut placed: Vec<_> = bodies.iter().map(|body| (place(body), body)).collect();
        placed.sort_by_key(|(place, _)| *place);
        Ok(placed
            .into_iter()
            .map(|(_, body)| body.key.clone())
            .collect())
    }

    fn ungroup_picked(&mut self) -> Result<(), String> {
        let picked: Vec<String> = self.picked_bodies()?.into_iter().map(|it| it.key).collect();
        let mut groups = self.body_groups()?;
        groups.retain(|_, keys| keys.iter().any(|key| picked.contains(key)));
        if groups.is_empty() {
            self.status_message = "Ungroup: pick a group".into();
            return Ok(());
        }
        self.in_one_step("Ungroup", |rt| {
            for key in groups.values().flatten() {
                rt.write_body_attribute(GROUP_NAME, key, None)?;
                rt.write_body_attribute(PLACE, key, None)?;
            }
            Ok(())
        })?;
        self.status_message = format!("{} groups removed", groups.len());
        Ok(())
    }
}

#[cfg(test)]
#[path = "body_groups_tests.rs"]
mod tests;
