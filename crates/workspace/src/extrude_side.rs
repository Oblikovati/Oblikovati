// SPDX-License-Identifier: GPL-2.0-only
//! Turn a new cut to the side of its sketch that has the solid (#4424).

use crate::Workspace;
use oblikovati_command_core::{PanelValue, ToolLaunchMode};
use oblikovati_storage::DocumentFiles;
use std::collections::BTreeMap;

const COMMAND: &str = "Create.Extrude";
const DIRECTION: &str = "direction";
/// The fields that tell which operation the extrusion does, and where. The extent does this only
/// when it makes a cut of a join; otherwise it must not replace the direction of the user.
const CAUSES: [&str; 2] = ["boolean", "profiles"];
const EXTENT: &str = "extent";

impl<F: DocumentFiles> Workspace<F> {
    /// A sketch on a face has the solid behind it, thus a cut or an intersection in the default
    /// direction finds no material there. A join and a new solid go away from the solid again.
    /// The user can change the direction after that.
    pub(crate) fn follow_extrude_side(&mut self, field_id: &str) {
        let is_new_cut = field_id == EXTENT && self.cut_through_all();
        if !is_new_cut && !CAUSES.contains(&field_id) {
            return;
        }
        let Some((wanted, profile)) = self.other_direction() else {
            return;
        };
        if self.has_solid_behind(&profile) {
            let value = PanelValue::Choice(wanted.into());
            self.state.repl.apply_panel_edit(DIRECTION, value);
        }
    }

    /// Only a cut or an intersection can go through all material: a join has no end there.
    /// True when the operation is a cut because of this.
    fn cut_through_all(&mut self) -> bool {
        let Some((values, profile)) = self.new_extrusion() else {
            return false;
        };
        let is = |id: &str, name: &str| values.get(id) == Some(&PanelValue::Choice(name.into()));
        let is_join = is("boolean", "Join") || !values.contains_key("boolean");
        let becomes_cut = is(EXTENT, "Through All") && is_join && self.has_solid_behind(&profile);
        if becomes_cut {
            let value = PanelValue::Choice("Cut".into());
            self.state.repl.apply_panel_edit("boolean", value);
        }
        becomes_cut
    }

    /// The values and the first profile of the panel of a new extrusion.
    fn new_extrusion(&self) -> Option<(BTreeMap<String, PanelValue>, String)> {
        let tool = self.repl().active_tool()?;
        if tool.command_id() != COMMAND || tool.launch_mode() != ToolLaunchMode::Create {
            return None;
        }
        let values = tool.commit_values();
        let profile = match values.get("profiles") {
            Some(PanelValue::Selection(profiles)) => profiles.first()?.clone(),
            _ => return None,
        };
        Some((values, profile))
    }

    /// The direction that the operation of a new extrusion needs when the solid is behind the
    /// sketch, and its first profile. `None` when the panel has that direction, or another one
    /// such as "Symmetric".
    fn other_direction(&self) -> Option<(&'static str, String)> {
        let (mut values, profile) = self.new_extrusion()?;
        let mut choice = |id: &str| match values.remove(id) {
            Some(PanelValue::Choice(choice)) => choice,
            _ => String::new(),
        };
        let removes = matches!(choice("boolean").as_str(), "Cut" | "Intersect");
        let wanted = match (removes, choice(DIRECTION).as_str()) {
            (true, "" | "Default") => "Flipped",
            (false, "Flipped") => "Default",
            _ => return None,
        };
        Some((wanted, profile))
    }

    /// Without an answer the direction stays, and the preview tells what is wrong with the profile.
    fn has_solid_behind(&mut self, profile: &str) -> bool {
        let Ok(id) = self.picked_part() else {
            return false;
        };
        let side = self
            .part_with_result(id)
            .map(|(evaluated, part)| evaluated.is_material_behind(part, profile));
        matches!(side, Ok(Ok(true)))
    }
}
