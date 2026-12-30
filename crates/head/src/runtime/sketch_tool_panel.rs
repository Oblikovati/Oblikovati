// SPDX-License-Identifier: GPL-2.0-only
//! The property panel of the active 2D sketch tool, with the state of the live sketch.

use super::{DesktopRuntime, sketch_tool_input::RegionLoopSelection};
use oblikovati_command_core::{PanelControlSpec, PropertyPanelSpec};
use oblikovati_workspace::DocumentFiles;

impl<F: DocumentFiles> DesktopRuntime<F> {
    /// Build the active REPL tool's property panel spec, refined with live sketch context.
    pub(super) fn active_tool_panel_spec(&self) -> Option<PropertyPanelSpec> {
        let mut spec = self.workspace.repl().active_tool()?.panel_spec();
        self.refine_mirror_panel(&mut spec);
        self.refine_region_properties_panel(&mut spec);
        self.refine_transform_panel(&mut spec);
        self.refine_equation_panel(&mut spec);
        self.refine_auto_dimension_panel(&mut spec);
        Some(spec)
    }

    fn refine_region_properties_panel(&self, spec: &mut PropertyPanelSpec) {
        if spec.command_id != "Sketch.RegionProperties" {
            return;
        }
        if let Some(section) = spec.sections.first_mut() {
            section.controls.extend(region_loop_controls(
                self.frame.sketch_input.region_loop.as_ref(),
            ));
        }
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

fn region_loop_controls(selected: Option<&RegionLoopSelection>) -> Vec<PanelControlSpec> {
    let calc = |enabled| PanelControlSpec::Button {
        id: "calculate".into(),
        label: "Calculate".into(),
        enabled,
    };
    let Some(loop_sel) = selected else {
        return vec![calc(false)];
    };
    let mut controls = vec![region_note("selected_loop", &loop_sel.label), calc(true)];
    if let Some(report) = &loop_sel.calculated_report {
        controls.push(region_note("region_report", report));
    }
    controls
}

fn region_note(id: &str, text: &str) -> PanelControlSpec {
    PanelControlSpec::Note {
        id: id.into(),
        text: text.into(),
    }
}
