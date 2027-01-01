// SPDX-License-Identifier: GPL-2.0-only
//! Pick Selection Set: a click on a member takes all members of its set (#4405).

use super::{BodyKind, PickChange, Takes, bodies::body_item};
use crate::runtime::{
    DesktopRuntime,
    object_looks::options_panel,
    shell_actions::{
        body_visibility::is_picked,
        selection_sets::{option_of, radio},
    },
};
use oblikovati_workspace::DocumentFiles;

const CHOOSER: &str = "Select.ChooseSet";
const SET: &str = "Set";

impl<F: DocumentFiles> DesktopRuntime<F> {
    /// The hit of Pick Selection Set with the other members of its sets; the hit of another tool
    /// stays as it is. An object without a set gives nothing.
    pub(super) fn with_sets(&mut self, hit: Vec<String>) -> Result<Vec<String>, String> {
        if self.frame.pick_tools.takes() != Some(Takes::Bodies(BodyKind::Set)) {
            return Ok(hit);
        }
        let keys = self.keys_of(&hit)?;
        let sets = self.selection_sets()?;
        let names: Vec<&str> = sets.with_any(&keys).map(|set| set.name.as_str()).collect();
        self.members_of(&names)
    }

    fn keys_of(&mut self, hit: &[String]) -> Result<Vec<String>, String> {
        let bodies = self.shown_bodies()?.into_iter();
        let own = bodies.filter(|body| is_picked(body, hit));
        Ok(own.map(|body| body.key).collect())
    }

    /// The items of the sets, without the hidden members and the members on a locked layer.
    fn members_of(&mut self, names: &[&str]) -> Result<Vec<String>, String> {
        let sets = self.selection_sets()?;
        let sets: Vec<_> = names.iter().filter_map(|name| sets.get(name)).collect();
        let mut bodies = self.bodies_of(BodyKind::Set)?;
        self.leave_out_locked_layers(&mut bodies);
        bodies.retain(|body| sets.iter().any(|set| set.members.contains(&body.key)));
        Ok(bodies.iter().map(body_item).collect())
    }

    /// Ask for one set when the clicked object is in more than one. `false` when there is no
    /// question.
    pub(super) fn asks_for_set(
        &mut self,
        hit: &[String],
        change: PickChange,
    ) -> Result<bool, String> {
        if self.frame.pick_tools.takes() != Some(Takes::Bodies(BodyKind::Set)) {
            return Ok(false);
        }
        let keys = self.keys_of(hit)?;
        let sets = self.selection_sets()?;
        let names: Vec<String> = sets.with_any(&keys).map(|set| set.name.clone()).collect();
        let [first, _, ..] = &names[..] else {
            return Ok(false);
        };
        let choice = radio(SET, names.clone(), first);
        self.frame.pick_tools.set_change = Some(change);
        let panel = options_panel([CHOOSER, "Choose Selection Set"], vec![choice]);
        self.shell.open_property_panel(panel);
        Ok(true)
    }

    /// Pick the set that the user chose. `false` when another panel is open.
    pub(in crate::runtime) fn commit_set_choice(&mut self) -> bool {
        let spec = self.shell.property_panel().active_spec().cloned();
        let Some(panel) = spec.filter(|spec| spec.command_id == CHOOSER) else {
            return false;
        };
        self.shell.close_property_panel();
        let change = self.frame.pick_tools.set_change.take();
        match self.members_of(&[&option_of(&panel, SET)]) {
            Ok(items) => self.change_picks(items, change.unwrap_or(PickChange::Toggle)),
            Err(cause) => self.status_message = cause,
        }
        true
    }
}
