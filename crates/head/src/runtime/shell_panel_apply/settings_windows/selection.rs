// SPDX-License-Identifier: GPL-2.0-only
//! Selection Options: which objects a click and a box pick without a tool (#4405).
//!
//! The pick tools have their own switches, thus these options do not change them.

use super::{Changes, section};
use crate::runtime::{DesktopRuntime, shell_actions::body_visibility::is_picked};
use oblikovati_api::wire::BodyInfo;
use oblikovati_command_core::{
    ModelItem, PanelControlSpec as Control, PanelValue, PropertyPanelSpec,
};
use oblikovati_workspace::DocumentFiles;

pub(super) const COMMAND: &str = "Tools.SelectionOptions";
const TITLE: &str = "Selection Options";
pub(super) const SURFACES: &str = "Surfaces";
pub(super) const CURVES: &str = "Curves";
pub(super) const INTERIOR: &str = "Select by Surface Interior";

/// The switches of the window; they stay for the session.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(in crate::runtime) struct SelectionOptions {
    surfaces: bool,
    curves: bool,
    /// A click inside a surface picks it. When this is off, only a click on an edge does.
    interior: bool,
}

impl Default for SelectionOptions {
    fn default() -> Self {
        Self {
            surfaces: true,
            curves: true,
            interior: true,
        }
    }
}

/// A body without a face is a curve.
fn is_curve(body: &BodyInfo) -> bool {
    body.faces == 0
}

/// An open body with faces. The options do not change the picks of a solid.
fn is_surface(body: &BodyInfo) -> bool {
    body.faces > 0 && !body.solid
}

impl SelectionOptions {
    fn takes_body(self, body: &BodyInfo) -> bool {
        (self.curves || !is_curve(body)) && (self.surfaces || !is_surface(body))
    }

    pub(super) fn takes_item(self, body: &BodyInfo, item: &str) -> bool {
        let is_inside = ModelItem::of(item).is_own_face();
        self.takes_body(body) && (self.interior || !is_inside || !is_surface(body))
    }

    pub(super) fn change(&mut self, changes: &Changes) {
        let fields = [
            (SURFACES, &mut self.surfaces),
            (CURVES, &mut self.curves),
            (INTERIOR, &mut self.interior),
        ];
        for (name, on) in fields {
            if let Some(PanelValue::Toggle(wanted)) = changes.get(name) {
                *on = *wanted;
            }
        }
    }
}

impl<F: DocumentFiles> DesktopRuntime<F> {
    pub(super) fn selection_options_panel(&self) -> PropertyPanelSpec {
        let options = self.frame.settings.selection;
        let switch = |name: &str, checked: bool| Control::Toggle {
            id: name.into(),
            label: name.into(),
            checked,
        };
        let objects = vec![
            switch(SURFACES, options.surfaces),
            switch(CURVES, options.curves),
        ];
        let clicks = vec![switch(INTERIOR, options.interior)];
        let mut panel = PropertyPanelSpec::new(COMMAND, TITLE);
        panel.sections = vec![section("Objects", objects), section("Clicks", clicks)];
        panel
    }

    pub(super) fn store_selection_options(&mut self, changes: &Changes) {
        self.frame.settings.selection.change(changes);
    }

    /// The item when the options let a click pick it.
    pub(in crate::runtime) fn allowed_item(
        &mut self,
        item: Option<String>,
    ) -> Result<Option<String>, String> {
        let options = self.frame.settings.selection;
        let items = match item {
            Some(item) if options != SelectionOptions::default() => [item],
            other => return Ok(other),
        };
        let bodies = self.listed_bodies()?;
        let owner = bodies.iter().find(|body| is_picked(body, &items));
        let [item] = items;
        let is_allowed = owner.is_none_or(|body| options.takes_item(body, &item));
        Ok(is_allowed.then_some(item))
    }

    /// Only the bodies that the options let a box pick.
    pub(in crate::runtime) fn allowed_bodies(
        &mut self,
        mut items: Vec<String>,
    ) -> Result<Vec<String>, String> {
        let options = self.frame.settings.selection;
        if options == SelectionOptions::default() {
            return Ok(items);
        }
        let mut refused = self.listed_bodies()?;
        refused.retain(|body| !options.takes_body(body));
        items.retain(|item| {
            let item = std::slice::from_ref(item);
            !refused.iter().any(|body| is_picked(body, item))
        });
        Ok(items)
    }
}
