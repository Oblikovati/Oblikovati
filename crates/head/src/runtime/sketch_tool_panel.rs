// SPDX-License-Identifier: GPL-2.0-only
//! The property panel of the active 2D sketch tool, with the state of the live sketch.

use super::DesktopRuntime;
use oblikovati_command_core::PropertyPanelSpec;
use oblikovati_workspace::DocumentFiles;

impl<F: DocumentFiles> DesktopRuntime<F> {
    /// Build the active REPL tool's property panel spec, refined with live sketch context.
    pub(super) fn active_tool_panel_spec(&self) -> Option<PropertyPanelSpec> {
        if self.places_known_block() {
            return None;
        }
        let mut spec = self.workspace.repl().active_tool()?.panel_spec();
        self.refine_mirror_panel(&mut spec);
        self.refine_region_properties_panel(&mut spec);
        self.refine_transform_panel(&mut spec);
        self.refine_equation_panel(&mut spec);
        self.refine_auto_dimension_panel(&mut spec);
        Some(spec)
    }

    fn refine_mirror_panel(&self, spec: &mut PropertyPanelSpec) {
        if spec.command_id != "Sketch.Mirror" {
            return;
        }
        let ids: Vec<u64> = self
            .sketch_picks("entities")
            .iter()
            .filter_map(|raw| raw.split('@').next()?.parse::<u64>().ok())
            .collect();
        let allowed = self.mirror_selection_allows_self_symmetric(&ids);
        spec.set_enabled("self_symmetric", allowed);
        let has_mirror_line = self.last_pick_is_line(&ids);
        spec.actions.can_apply &= has_mirror_line;
        spec.actions.can_ok &= has_mirror_line;
    }

    /// The last pick is the mirror line, thus a circle at this place gives no result.
    fn last_pick_is_line(&self, ids: &[u64]) -> bool {
        let sketch = self.active_sketch().and_then(|sketch| {
            let part = self.workspace.active_document()?.as_part()?;
            part.document().sketches().get(sketch).ok()
        });
        let lines = sketch.map(|sketch| sketch.geometry().lines());
        lines
            .zip(ids.last())
            .is_some_and(|(lines, last)| lines.iter().any(|line| line.id.0 == *last))
    }

    fn mirror_selection_allows_self_symmetric(&self, ids: &[u64]) -> bool {
        if ids.len() < 2 {
            return false;
        }
        let Some(placed) = self.active_sketch().and_then(|sid| {
            let part = self.workspace.active_document()?.as_part()?;
            part.document().sketches().get(sid).ok()
        }) else {
            return false;
        };
        let geom = placed.geometry();
        let has_spline = ids.iter().any(|&id| {
            geom.splines()
                .iter()
                .any(|s| s.id().0 == id || s.points().iter().any(|p| p.0 == id))
        });
        has_spline
            || (!geom.splines().is_empty() && geom.lines().iter().any(|l| ids.contains(&l.id.0)))
    }
}
