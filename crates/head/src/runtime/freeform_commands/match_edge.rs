// SPDX-License-Identifier: GPL-2.0-only
//! Match Edge: put an edge of a freeform body on an edge of the part (#4405).
use super::{
    cage_edges_list,
    flatten::{controls, shown_choice},
    freeform_specs::note,
    parse_freeform_ref_id, parse_ref_tail_index,
    thicken::shown_text,
};
use crate::runtime::DesktopRuntime;
use oblikovati_command_core::{PanelControlSpec, PropertyPanelSpec};
use oblikovati_foundation::Dimension;
use oblikovati_workspace::DocumentFiles;

const MATCH_EDGE: &str = "Freeform.MatchEdge";
const FAILED: &str = "Match failed";
/// A length of the document is in cm.
const MM: f64 = 10.0;

impl<F: DocumentFiles> DesktopRuntime<F> {
    /// OK accepts only a match inside the tolerance of the panel.
    pub(super) fn commit_freeform_match_edge(
        &mut self,
        spec: &PropertyPanelSpec,
    ) -> Result<String, String> {
        let failed = |cause: String| format!("{FAILED}: {cause}");
        let limit = self.match_tolerance_mm(spec).map_err(failed)?;
        let gap = self.apply_edge_match(spec).map_err(failed)?;
        if gap > limit {
            return Err(failed(format!(
                "the edge stays {gap:.5} mm from the target, expected at most {limit:.5} mm"
            )));
        }
        Ok(format!("Matched the edge with a tolerance of {gap:.5} mm"))
    }

    /// The preview shows also a match outside the tolerance, and the panel tells the result.
    pub(in crate::runtime) fn preview_edge_match(
        &mut self,
        spec: &PropertyPanelSpec,
    ) -> Result<String, String> {
        let gap = self.apply_edge_match(spec);
        let shown = gap
            .as_ref()
            .map_or("N/A".into(), |gap| format!("{gap:.5} mm"));
        self.show_achieved_tolerance(&shown);
        gap.map(|_| shown)
    }

    fn show_achieved_tolerance(&mut self, shown: &str) {
        let Some(mut spec) = self.shell.property_panel().active_spec().cloned() else {
            return;
        };
        let mut all = spec.sections.iter_mut().flat_map(|it| &mut it.controls);
        let found = all.find(|control| control.id() == "achieved_tolerance");
        if let Some(PanelControlSpec::Note { text, .. }) = found {
            *text = format!("Achieved Tolerance: {shown}");
            self.shell.update_property_panel(spec);
        }
    }

    /// Move the vertices, and give the largest distance that stays, in mm.
    fn apply_edge_match(&mut self, spec: &PropertyPanelSpec) -> Result<f64, String> {
        let (id, edge, target) = self.picked_match_edges()?;
        let document = self.workspace.active_document_id();
        let document = document.ok_or("expected an open Part document")?;
        let evaluated = self.workspace.evaluate_part(document);
        let evaluated = evaluated.map_err(|cause| cause.to_string())?;
        let part = self.workspace.active_document().and_then(|d| d.as_part());
        let part = part.ok_or("expected an open Part document")?.document();
        let continuity = shown_choice(spec, "continuity").unwrap_or_default();
        let (moves, gap) = part.cage_edge_match(&evaluated, (id, edge), &target, continuity)?;
        self.move_cage_vertices(id, moves)?;
        Ok(gap)
    }

    /// The freeform body, the vertices of its edge, and the target edge.
    fn picked_match_edges(&mut self) -> Result<(u64, [usize; 2], String), String> {
        let refs = self.frame.pending_freeform_refs.clone();
        let (own, other): (Vec<String>, Vec<String>) = refs
            .into_iter()
            .partition(|item| item.starts_with("freeform/"));
        let ([own], [target]) = (own.as_slice(), other.as_slice()) else {
            return Err(format!(
                "{} freeform edges and {} target edges: expected one of each",
                own.len(),
                other.len()
            ));
        };
        let expected = || format!("{own:?}: expected an edge of a freeform body");
        let id = parse_freeform_ref_id(own).ok_or_else(expected)?;
        let index = parse_ref_tail_index(own, "/edge/").ok_or_else(expected)?;
        let cage = self.query_freeform_cage(id)?;
        let edge = cage_edges_list(&cage).get(index).copied();
        let edge = edge.and_then(|[a, b]| Some([a.try_into().ok()?, b.try_into().ok()?]));
        Ok((id, edge.ok_or_else(expected)?, target.clone()))
    }

    fn match_tolerance_mm(&self, spec: &PropertyPanelSpec) -> Result<f64, String> {
        let text = shown_text(spec, "tolerance").unwrap_or_default();
        let part = self.workspace.active_document().and_then(|d| d.as_part());
        let parameters = part
            .ok_or("expected an open Part document")?
            .document()
            .parameters();
        let read = parameters.evaluate_expression(text);
        let read = read.map_err(|cause| format!("tolerance {text:?}: {cause}"))?;
        let length = match read.dimension {
            Dimension::Length => read.value,
            Dimension::Unitless => {
                let units = parameters.units();
                units.from_preferred(read.value, Dimension::Length).value
            }
            other => {
                return Err(format!(
                    "tolerance {text:?} is {other:?}: expected a length"
                ));
            }
        };
        match length > 0.0 {
            true => Ok(length * MM),
            false => Err(format!("tolerance {text:?}: expected more than zero")),
        }
    }

    /// Edit takes the failure away and shows the preview again.
    pub(super) fn offer_edit_of_match(&mut self, command_id: &str, reason: &str) {
        let spec = self.shell.property_panel().active_spec().cloned();
        let Some(mut spec) = spec.filter(|_| command_id == MATCH_EDGE) else {
            return;
        };
        let is_shown = controls(&spec).any(|control| control.id() == "edit");
        if let Some(section) = spec.sections.first_mut().filter(|_| !is_shown) {
            section.controls.push(note("match_error", reason));
            section.controls.push(PanelControlSpec::Button {
                id: "edit".into(),
                label: "Edit".into(),
                enabled: true,
            });
            self.shell.update_property_panel(spec);
        }
    }
}

#[cfg(test)]
#[path = "match_edge_tests.rs"]
mod tests;
