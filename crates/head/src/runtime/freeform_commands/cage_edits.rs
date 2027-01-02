// SPDX-License-Identifier: GPL-2.0-only
//! Insert Edge, Subdivide, Weld Vertices, and Make Uniform of a freeform body (#4405).
use super::{
    bridge_mirror::{shown_count, shown_length, shown_number},
    flatten::shown_choice,
    freeform_specs::WELD_TO_TOLERANCE,
    parse_freeform_ref_id, parse_ref_tail_index,
};
use crate::runtime::DesktopRuntime;
use oblikovati_api::wire::METHOD_FEATURES_ADD;
use oblikovati_command_core::PropertyPanelSpec;
use oblikovati_workspace::DocumentFiles;
use serde_json::{Value, json};

/// Whether `commit_cage_edit` does this command.
pub(super) fn changes_cage(command: &str) -> bool {
    const COMMANDS: [&str; 4] = [
        "Freeform.InsertEdge",
        "Freeform.Subdivide",
        "Freeform.WeldVertices",
        "Freeform.MakeUniform",
    ];
    COMMANDS.contains(&command)
}

impl<F: DocumentFiles> DesktopRuntime<F> {
    /// Add the feature that changes the edges, faces, or vertices of the selected body.
    pub(super) fn commit_cage_edit(&mut self, spec: &PropertyPanelSpec) -> Result<String, String> {
        let (kind, args) = match spec.command_id.as_str() {
            "Freeform.InsertEdge" => ("freeformInsertEdge", self.insertion(spec)?),
            "Freeform.Subdivide" => ("freeformSubdivide", self.division(spec)?),
            "Freeform.WeldVertices" => ("freeformWeldVertices", self.weld(spec)?),
            _ => ("freeformMakeUniform", self.uniform_body()?),
        };
        let request = json!({ "kind": kind, "args": args });
        self.change_form(METHOD_FEATURES_ADD, &request)?;
        Ok(format!("{} is complete", spec.title))
    }

    fn insertion(&self, spec: &PropertyPanelSpec) -> Result<Value, String> {
        let (body, edges) = self.picked_parts(spec, "edge")?;
        Ok(json!({
            "body": body,
            "edges": edges,
            "location": shown_number(spec, "location")?,
            "bothSides": shown_choice(spec, "side") == Some("Both"),
            "exact": is_exact(spec),
        }))
    }

    fn division(&self, spec: &PropertyPanelSpec) -> Result<Value, String> {
        let (body, faces) = self.picked_parts(spec, "face")?;
        Ok(json!({
            "body": body,
            "faces": faces,
            "width": shown_count(spec, "width")?,
            "length": shown_count(spec, "length")?,
            "exact": is_exact(spec),
        }))
    }

    fn weld(&self, spec: &PropertyPanelSpec) -> Result<Value, String> {
        let (body, vertices) = self.picked_parts(spec, "vertex")?;
        let mut args = json!({ "body": body, "vertices": vertices });
        args["mode"] = match shown_choice(spec, "mode") {
            Some("Vertex to Midpoint") => json!("midpoint"),
            Some(WELD_TO_TOLERANCE) => {
                args["tolerance"] = json!(shown_length(spec, "tolerance"));
                json!("tolerance")
            }
            _ => json!("vertex"),
        };
        Ok(args)
    }

    fn uniform_body(&self) -> Result<Value, String> {
        let refs = self.frame.pending_freeform_refs.iter();
        let bodies = refs.filter_map(|item| parse_freeform_ref_id(item));
        let mut bodies: Vec<u64> = bodies.collect();
        bodies.dedup();
        match bodies.as_slice() {
            [body] => Ok(json!({ "body": format!("#{body}") })),
            other => Err(format!(
                "Freeform.MakeUniform: {} bodies, expected one freeform body",
                other.len()
            )),
        }
    }

    /// The selected body and the numbers of its selected parts.
    fn picked_parts(
        &self,
        spec: &PropertyPanelSpec,
        part: &str,
    ) -> Result<(String, Vec<usize>), String> {
        let refs = self.frame.pending_freeform_refs.iter();
        let (id, numbers) = parts_of_one_body(&spec.command_id, refs, part)?;
        Ok((format!("#{id}"), numbers))
    }
}

/// The feature and the numbers of the selected parts of a cage. `selection` names it in the
/// messages.
pub(super) fn parts_of_one_body<'a>(
    selection: &str,
    items: impl Iterator<Item = &'a String>,
    part: &str,
) -> Result<(u64, Vec<usize>), String> {
    let marker = format!("/{part}/");
    let expected = |found: &str| {
        format!("{selection}: {found}, expected freeform/<feature>{marker}<number> of one body")
    };
    let read = |item: &String| {
        let place = parse_freeform_ref_id(item).zip(parse_ref_tail_index(item, &marker));
        place.ok_or_else(|| expected(item))
    };
    let parts = items.map(read).collect::<Result<Vec<_>, _>>()?;
    let id = parts.first().ok_or_else(|| expected("no selection"))?.0;
    match parts.iter().find(|(owner, _)| *owner != id) {
        Some((other, _)) => Err(expected(&format!("the features {id} and {other}"))),
        None => Ok((id, parts.into_iter().map(|(_, number)| number).collect())),
    }
}

fn is_exact(spec: &PropertyPanelSpec) -> bool {
    shown_choice(spec, "mode") == Some("Exact")
}

#[cfg(test)]
#[path = "cage_edits_tests.rs"]
mod tests;
