// SPDX-License-Identifier: GPL-2.0-only
//! Flatten: put the selected cage vertices of a freeform body on one plane (#4405).
use super::{is_plane_ref, parse_freeform_ref_id, parse_ref_tail_index};
use crate::runtime::DesktopRuntime;
use oblikovati_api::wire::{METHOD_FREEFORM_MOVE_VERTICES, MoveFreeformVerticesArgs};
use oblikovati_command_core::{PanelControlSpec, PropertyPanelSpec};
use oblikovati_workspace::DocumentFiles;

impl<F: DocumentFiles> DesktopRuntime<F> {
    pub(super) fn commit_freeform_flatten(
        &mut self,
        spec: &PropertyPanelSpec,
    ) -> Result<String, String> {
        let (id, vertices) = self.picked_cage_vertices()?;
        let normal = match shown_choice(spec, "direction") {
            Some("Parallel Plane") => Some(self.picked_plane_normal()?),
            _ => None,
        };
        let part = self.workspace.active_document().and_then(|d| d.as_part());
        let part = part.ok_or("Freeform.Flatten requires an open Part document")?;
        let (sheet, locks_ends) = (part.document(), is_on(spec, "lock_ends"));
        let moves = sheet.cage_flattening(id, &vertices, normal, locks_ends);
        let moves = moves.map_err(|cause| format!("Freeform.Flatten: {cause}"))?;
        let count = moves.len();
        self.move_cage_vertices(id, moves)?;
        Ok(format!(
            "Flattened freeform feature {id}: {count} vertices moved"
        ))
    }

    pub(super) fn move_cage_vertices(
        &mut self,
        id: u64,
        moves: Vec<(usize, [f64; 3])>,
    ) -> Result<(), String> {
        let request = |(vertex, translation): (usize, [f64; 3])| MoveFreeformVerticesArgs {
            id,
            vertices: Some(vec![vertex as i64]),
            translation,
        };
        let mut requests: Vec<_> = moves.into_iter().map(request).collect();
        let Some(last) = requests.pop() else {
            return Ok(());
        };
        // Two vertices can be at one place until all of them moved, thus only the end counts.
        for args in &requests {
            self.call_freeform_wire(METHOD_FREEFORM_MOVE_VERTICES, args)?;
        }
        self.change_form(METHOD_FREEFORM_MOVE_VERTICES, &last)
    }

    /// The vertices in the order in which the user selected them, all of one body.
    fn picked_cage_vertices(&self) -> Result<(u64, Vec<usize>), String> {
        let refs = self.frame.pending_freeform_refs.iter();
        let picked: Vec<(u64, usize)> = refs
            .filter_map(|item| {
                Some((
                    parse_freeform_ref_id(item)?,
                    parse_ref_tail_index(item, "/vertex/")?,
                ))
            })
            .collect();
        let (id, _) = *picked
            .first()
            .ok_or("Freeform.Flatten: select the vertices of a freeform body")?;
        if let Some((other, _)) = picked.iter().find(|(owner, _)| *owner != id) {
            return Err(format!(
                "Freeform.Flatten: vertices of the features {id} and {other}, expected one body"
            ));
        }
        Ok((id, picked.into_iter().map(|(_, vertex)| vertex).collect()))
    }

    fn picked_plane_normal(&mut self) -> Result<[f64; 3], String> {
        let mut refs = self.frame.pending_freeform_refs.iter();
        let plane = refs.find(|item| is_plane_ref(item)).cloned();
        let plane = plane.ok_or("Freeform.Flatten: select a plane")?;
        Ok(self.resolve_plane_cm(&plane)?.1)
    }
}

pub(super) fn controls(spec: &PropertyPanelSpec) -> impl Iterator<Item = &PanelControlSpec> {
    spec.sections.iter().flat_map(|section| &section.controls)
}

pub(in crate::runtime) fn shown_choice<'a>(
    spec: &'a PropertyPanelSpec,
    field: &str,
) -> Option<&'a str> {
    controls(spec).find_map(|control| match control {
        PanelControlSpec::EnumChoice { id, selected, .. } if id == field => Some(selected.as_str()),
        _ => None,
    })
}

pub(super) fn is_on(spec: &PropertyPanelSpec, field: &str) -> bool {
    controls(spec).any(|control| match control {
        PanelControlSpec::Toggle { id, checked, .. } => id == field && *checked,
        _ => false,
    })
}
