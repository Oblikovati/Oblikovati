// SPDX-License-Identifier: GPL-2.0-only
//! Crease Edges and Uncrease Edges of a freeform body (#4405).
use super::{cage_edges_list, parse_ref_tail_index, thicken::shown_text};
use crate::runtime::DesktopRuntime;
use oblikovati_api::wire::{
    CreaseFreeformEdgesArgs, FreeformGetCageResult, METHOD_FREEFORM_CREASE_EDGES,
};
use oblikovati_command_core::PropertyPanelSpec;
use oblikovati_workspace::DocumentFiles;

/// The panel shows a weight up to 10, and the cage keeps a part of 1.
pub(super) const FULL_WEIGHT: f64 = 10.0;

impl<F: DocumentFiles> DesktopRuntime<F> {
    pub(super) fn commit_freeform_crease(
        &mut self,
        spec: &PropertyPanelSpec,
    ) -> Result<String, String> {
        let weight = panel_weight(spec)?;
        let (id, cage) = self.picked_cage()?;
        let edges = selected_cage_edges(&self.frame.pending_freeform_refs, &cage)?;
        self.set_crease(id, edges, weight / FULL_WEIGHT)?;
        Ok(format!("Creased edges on freeform feature {id}"))
    }

    /// An edge without a crease stays as it is, and the message tells how many there are.
    pub(super) fn commit_freeform_uncrease(&mut self) -> Result<String, String> {
        let (id, cage) = self.picked_cage()?;
        let edges = selected_cage_edges(&self.frame.pending_freeform_refs, &cage)?;
        let (creased, smooth): (Vec<_>, Vec<_>) =
            edges.into_iter().partition(|edge| is_creased(&cage, *edge));
        let count = creased.len();
        if count > 0 {
            self.set_crease(id, creased, 0.0)?;
        }
        let skipped = match smooth.len() {
            0 => String::new(),
            smooth => format!("; {smooth} skipped without a crease"),
        };
        Ok(format!(
            "Uncreased {count} edges on freeform feature {id}{skipped}"
        ))
    }

    /// Give the weight of the panel to the creased edges. A smooth edge has no crease to change.
    pub(super) fn commit_freeform_modify_crease(
        &mut self,
        spec: &PropertyPanelSpec,
    ) -> Result<String, String> {
        let weight = panel_weight(spec)?;
        let (id, cage) = self.picked_cage()?;
        let edges = selected_cage_edges(&self.frame.pending_freeform_refs, &cage)?;
        if let Some([a, b]) = edges.iter().find(|edge| !is_creased(&cage, **edge)) {
            return Err(format!(
                "The edge between the vertices {a} and {b} is smooth: expected a creased edge"
            ));
        }
        let count = edges.len();
        self.set_crease(id, edges, weight / FULL_WEIGHT)?;
        Ok(format!(
            "Set sharpness {weight} on {count} edges of freeform feature {id}"
        ))
    }

    fn picked_cage(&mut self) -> Result<(u64, FreeformGetCageResult), String> {
        let id = self.resolve_freeform_feature_id()?;
        Ok((id, self.query_freeform_cage(id)?))
    }

    /// The feature, the ends, and the cage of an edge: `freeform/<feature>/edge/<number>`.
    pub(super) fn cage_edge(
        &mut self,
        item: &str,
    ) -> Option<(u64, [i64; 2], FreeformGetCageResult)> {
        let number = parse_ref_tail_index(item, "/edge/")?;
        let id = item.strip_prefix("freeform/")?.split('/').next()?;
        let id = id.parse().ok()?;
        let cage = self.query_freeform_cage(id).ok()?;
        Some((id, *cage_edges_list(&cage).get(number)?, cage))
    }

    pub(super) fn set_crease(
        &mut self,
        id: u64,
        edges: Vec<[i64; 2]>,
        sharpness: f64,
    ) -> Result<(), String> {
        let args = CreaseFreeformEdgesArgs {
            id,
            edges: Some(edges),
            sharpness,
        };
        self.change_form(METHOD_FREEFORM_CREASE_EDGES, &args)
    }
}

/// The sharpness that the panel shows.
pub(super) fn panel_weight(spec: &PropertyPanelSpec) -> Result<f64, String> {
    crease_weight(shown_text(spec, "sharpness").unwrap_or_default())
}

/// A number with a point or a comma, because the panels show both.
fn crease_weight(text: &str) -> Result<f64, String> {
    let weight = text.trim().replace(',', ".").parse::<f64>().ok();
    let weight = weight.filter(|weight| (0.0..=FULL_WEIGHT).contains(weight));
    weight.ok_or_else(|| format!("Sharpness {text:?}: expected a number from 0 to {FULL_WEIGHT}"))
}

fn is_creased(cage: &FreeformGetCageResult, edge: [i64; 2]) -> bool {
    crease_of(cage, edge).is_some()
}

/// The sharpness of an edge in the cage, or nothing for a smooth edge.
pub(super) fn crease_of(cage: &FreeformGetCageResult, [a, b]: [i64; 2]) -> Option<f64> {
    let ends = [a.min(b), a.max(b)];
    let mut creased = cage.creased_edges.iter().flatten();
    let found = creased.find(|edge| [edge.a.min(edge.b), edge.a.max(edge.b)] == ends);
    found
        .map(|edge| edge.sharpness)
        .filter(|weight| *weight > 0.0)
}

fn selected_cage_edges(
    refs: &[String],
    cage: &FreeformGetCageResult,
) -> Result<Vec<[i64; 2]>, String> {
    let all = cage_edges_list(cage);
    let mut picked = Vec::new();
    for item in refs {
        if let Some(idx) = parse_ref_tail_index(item, "/edge/") {
            let pair = all
                .get(idx)
                .copied()
                .ok_or_else(|| format!("Freeform edge index {idx} out of range"))?;
            picked.push(pair);
        }
    }
    if picked.is_empty() {
        return Err("Select at least one freeform cage edge".into());
    }
    Ok(picked)
}

#[cfg(test)]
#[path = "crease_tests.rs"]
mod tests;
