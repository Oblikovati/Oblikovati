// SPDX-License-Identifier: GPL-2.0-only
//! A click on a member of a group takes the full group (#4405).

use super::{BodyKind, PickChange, Takes, bodies::body_item};
use crate::runtime::{
    DesktopRuntime, body_groups::BodyGroups, model_selection::ClickMode,
    shell_actions::body_visibility::is_picked,
};
use oblikovati_api::wire::BodyInfo;
use oblikovati_gui::GuiBrowserChoice;
use oblikovati_workspace::DocumentFiles;

/// The `hit` items, and the bodies of each group that has one of them.
fn with_members(groups: &BodyGroups, bodies: &[BodyInfo], hit: Vec<String>) -> Vec<String> {
    let is_hit = |body: &BodyInfo, item: &String| is_picked(body, std::slice::from_ref(item));
    let mut items = Vec::new();
    for item in hit {
        let owner = bodies.iter().find(|body| is_hit(body, &item));
        let group = owner.and_then(|body| groups.values().find(|keys| keys.contains(&body.key)));
        let Some(keys) = group else {
            items.push(item);
            continue;
        };
        let members = keys.iter().filter_map(|key| {
            let body = bodies.iter().find(|body| body.key == *key);
            body.map(body_item)
        });
        items.extend(members);
    }
    super::groups::without_repeats(items)
}

const fn change_of(mode: ClickMode) -> PickChange {
    match mode {
        ClickMode::Replace => PickChange::Replace,
        ClickMode::Toggle => PickChange::Toggle,
        ClickMode::Keep => PickChange::Add,
    }
}

impl<F: DocumentFiles> DesktopRuntime<F> {
    /// What the running tool takes together with the `hit` items: the layer or the group.
    pub(super) fn with_companions(&mut self, hit: Vec<String>) -> Result<Vec<String>, String> {
        let hit = self.with_layers(hit)?;
        match self.frame.pick_tools.takes() {
            Some(Takes::Bodies(BodyKind::Reference)) => self.with_reference_level(hit),
            // The lowest level, also in a group.
            Some(Takes::Bodies(BodyKind::Component)) => Ok(hit),
            Some(Takes::Bodies(BodyKind::Set)) => self.with_sets(hit),
            Some(Takes::Bodies(BodyKind::Shader)) => self.with_same_shader(hit),
            None | Some(Takes::Bodies(_)) => self.with_groups(hit),
            Some(_) => Ok(hit),
        }
    }

    /// The members of the groups of the `hit` items; an item without a group stays as it is.
    pub(super) fn with_groups(&mut self, hit: Vec<String>) -> Result<Vec<String>, String> {
        let groups = self.body_groups()?;
        if groups.is_empty() || hit.is_empty() {
            return Ok(hit);
        }
        let bodies = self.shown_bodies()?;
        Ok(with_members(&groups, &bodies, hit))
    }

    /// Pick the full group of a clicked item; `false` when the item is in no group.
    pub(in crate::runtime) fn pick_group_of(
        &mut self,
        item: &str,
        mode: ClickMode,
    ) -> Result<bool, String> {
        if self.section_view_awaits_plane() || self.model_measure_runs() {
            return Ok(false);
        }
        let hit = vec![item.to_owned()];
        let members = self.with_groups(hit.clone())?;
        if members == hit {
            return Ok(false);
        }
        self.change_picks(members, change_of(mode));
        Ok(true)
    }

    /// A click on the row of a group; `None` for each other choice.
    pub(in crate::runtime) fn group_choice(
        &mut self,
        choice: &GuiBrowserChoice,
    ) -> Option<Result<(), String>> {
        match choice {
            GuiBrowserChoice::Group(name) => Some(self.pick_group(name)),
            _ => None,
        }
    }

    /// Pick the members of the group `name`.
    pub(in crate::runtime) fn pick_group(&mut self, name: &str) -> Result<(), String> {
        let mut groups = self.body_groups()?;
        let keys = groups.remove(name).unwrap_or_default();
        let bodies = self.shown_bodies()?;
        let members = bodies.iter().filter(|body| keys.contains(&body.key));
        self.show_picked(members.map(body_item).collect());
        Ok(())
    }
}

#[cfg(test)]
#[path = "members_tests.rs"]
mod tests;
