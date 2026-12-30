// SPDX-License-Identifier: GPL-2.0-only
//! Read-only entity constraint queries, and active part section-view
//! state helpers on [`Workspace`] (`#4307`).

use crate::{types::WorkspaceError, workspace::Workspace};
use oblikovati_part::{PartDesignViewSection, SectionPlaneSpec, SectionViewMode};
use oblikovati_sketch::{DocumentSketchId, DocumentSketches, Sketch2D, SketchEntityId};
use oblikovati_storage::DocumentFiles;

impl<F: DocumentFiles> Workspace<F> {
    /// Return `true` when any geometric constraint in `sketch_index` touches `entity_ids`
    /// (including endpoints/centers owned by those entities).
    ///
    /// # Example
    /// ```
    /// let ws = oblikovati_workspace::Workspace::new(
    ///     oblikovati_workspace::MemoryDocumentFiles::default(),
    /// );
    /// assert!(!ws.sketch_entities_have_constraints(0, &[1]));
    /// ```
    pub fn sketch_entities_have_constraints(&self, sketch_index: i64, entity_ids: &[u64]) -> bool {
        let Some(geom) = self.active_sketch_geometry(sketch_index) else {
            return false;
        };
        let expanded = expand_entity_ids(geom, entity_ids);
        !geom.geometric_constraints_touching(&expanded).is_empty()
    }

    /// Update or clear the active Part design view's persisted [`PartDesignViewSection`].
    /// Each plane is `[origin_cm, normal, u_axis]`.
    ///
    /// # Example
    /// ```
    /// let mut ws = oblikovati_workspace::Workspace::new(
    ///     oblikovati_workspace::MemoryDocumentFiles::default(),
    /// );
    /// assert!(ws.set_active_part_section_view(None, &[]).is_err());
    /// ```
    pub fn set_active_part_section_view(
        &mut self,
        mode: Option<&str>,
        planes: &[[[f64; 3]; 3]],
    ) -> Result<(), WorkspaceError> {
        let doc_id = self.state.active_document_id().ok_or_else(|| {
            WorkspaceError::Invalid("section view: expected an active part document".into())
        })?;
        let section = build_section_recipe(mode, planes)?;
        let _ = self.state.edit_part(doc_id, "Section View", |doc| {
            doc.set_active_section_view(section.clone())
        })?;
        Ok(())
    }

    /// Read the active Part design view's section mode label and planes `[origin, normal, u_axis]`.
    ///
    /// # Example
    /// ```
    /// let ws = oblikovati_workspace::Workspace::new(
    ///     oblikovati_workspace::MemoryDocumentFiles::default(),
    /// );
    /// assert!(ws.active_part_section_view().is_none());
    /// ```
    pub fn active_part_section_view(&self) -> Option<(String, Vec<[[f64; 3]; 3]>)> {
        let doc_id = self.state.active_document_id()?;
        let part = self.state.require_part(doc_id).ok()?;
        let section = part.document().design_views().active()?.section_view()?;
        let mode = section_mode_name(section.mode).to_owned();
        let planes = section
            .planes
            .iter()
            .map(|p| [p.origin, p.normal, p.u_axis])
            .collect();
        Some((mode, planes))
    }

    fn active_sketch_geometry(&self, sketch_index: i64) -> Option<&Sketch2D> {
        let sketch = self.active_sketches()?.at_wire_index(sketch_index);
        sketch.ok().map(|item| item.geometry())
    }

    fn active_sketches(&self) -> Option<&DocumentSketches> {
        let document = self.state.document(self.state.active_document_id()?)?;
        let part = document.as_part().map(|part| part.document().sketches());
        part.or_else(|| {
            let assembly = document.as_assembly()?;
            Some(assembly.document().sketches())
        })
    }

    /// The API index of a 2D sketch of the active part or assembly: its position in the list of sketches.
    ///
    /// # Example
    /// ```
    /// let ws = oblikovati_workspace::Workspace::new(
    ///     oblikovati_workspace::MemoryDocumentFiles::default(),
    /// );
    /// assert!(ws.sketch_wire_index(1).is_err());
    /// ```
    pub fn sketch_wire_index(&self, sketch: u64) -> Result<i64, WorkspaceError> {
        let sketches = self.active_sketches();
        let index = sketches.map(|sketches| sketches.wire_index(DocumentSketchId(sketch)));
        let index = index.and_then(Result::ok);
        index.ok_or_else(|| {
            let expected = "expected a 2D sketch of the active part or assembly";
            WorkspaceError::Invalid(format!("sketch {sketch}: {expected}"))
        })
    }

    /// The identity of the 2D sketch at an API index of the active part or assembly.
    ///
    /// # Example
    /// ```
    /// let ws = oblikovati_workspace::Workspace::new(
    ///     oblikovati_workspace::MemoryDocumentFiles::default(),
    /// );
    /// assert_eq!(ws.sketch_at_wire_index(0), None);
    /// ```
    pub fn sketch_at_wire_index(&self, index: i64) -> Option<u64> {
        let sketch = self.active_sketches()?.at_wire_index(index);
        sketch.ok().map(|sketch| sketch.id().0)
    }
}

pub(crate) fn expand_entity_ids(geom: &Sketch2D, entity_ids: &[u64]) -> Vec<SketchEntityId> {
    let mut out: Vec<SketchEntityId> = entity_ids.iter().copied().map(SketchEntityId).collect();
    for line in geom.lines() {
        if entity_ids.contains(&line.id.0) {
            out.extend_from_slice(&line.endpoints);
        }
    }
    for circle in geom.circles() {
        if entity_ids.contains(&circle.id.0) {
            out.push(circle.center);
        }
    }
    for arc in geom.arcs() {
        if entity_ids.contains(&arc.id.0) {
            out.extend_from_slice(&[arc.center, arc.start, arc.end]);
        }
    }
    add_smooth_curve_points(geom, entity_ids, &mut out);
    out
}

/// The centers of ellipses and the points of splines.
fn add_smooth_curve_points(geom: &Sketch2D, entity_ids: &[u64], out: &mut Vec<SketchEntityId>) {
    for ellipse in geom.ellipses() {
        if entity_ids.contains(&ellipse.id().0) {
            out.push(ellipse.center());
        }
    }
    for spline in geom.splines() {
        if entity_ids.contains(&spline.id().0) {
            out.extend_from_slice(spline.points());
        }
    }
}

fn build_section_recipe(
    mode: Option<&str>,
    planes: &[[[f64; 3]; 3]],
) -> Result<Option<PartDesignViewSection>, WorkspaceError> {
    let Some(mode_name) = mode else {
        return Ok(None);
    };
    let section = PartDesignViewSection {
        mode: parse_section_mode(mode_name)?,
        planes: section_plane_specs(planes),
    };
    section.validate().map_err(WorkspaceError::Invalid)?;
    Ok(Some(section))
}

fn section_plane_specs(planes: &[[[f64; 3]; 3]]) -> Vec<SectionPlaneSpec> {
    planes
        .iter()
        .map(|&[origin, normal, u_axis]| SectionPlaneSpec {
            origin,
            normal,
            u_axis,
        })
        .collect()
}

fn parse_section_mode(name: &str) -> Result<SectionViewMode, WorkspaceError> {
    match name {
        "half" => Ok(SectionViewMode::Half),
        "quarter" => Ok(SectionViewMode::Quarter),
        "three_quarter" => Ok(SectionViewMode::ThreeQuarter),
        other => Err(WorkspaceError::Invalid(format!(
            "section mode {other:?}: expected \"half\", \"quarter\", or \"three_quarter\""
        ))),
    }
}

fn section_mode_name(mode: SectionViewMode) -> &'static str {
    match mode {
        SectionViewMode::Half => "half",
        SectionViewMode::Quarter => "quarter",
        SectionViewMode::ThreeQuarter => "three_quarter",
    }
}
