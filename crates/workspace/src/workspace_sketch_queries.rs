// SPDX-License-Identifier: GPL-2.0-only
//! Read-only sketch hit-testing, entity constraint queries, and active part section-view
//! state helpers on [`Workspace`] (`#4307`).

use crate::{types::WorkspaceError, workspace::Workspace};
use oblikovati_part::{PartDesignViewSection, SectionPlaneSpec, SectionViewMode};
use oblikovati_sketch::{Sketch2D, SketchEntityId};
use oblikovati_storage::DocumentFiles;

impl<F: DocumentFiles> Workspace<F> {
    /// Hit-test a 2D sketch point (cm) against lines, circles, arcs, and points in `sketch_index`,
    /// returning the closest entity ID within `radius_cm`.
    ///
    /// # Example
    /// ```
    /// let ws = oblikovati_workspace::Workspace::new(
    ///     oblikovati_workspace::MemoryDocumentFiles::default(),
    /// );
    /// assert_eq!(ws.hit_test_sketch_entity(0, [0.0, 0.0], 0.5), None);
    /// ```
    pub fn hit_test_sketch_entity(
        &self,
        sketch_index: i64,
        point_cm: [f64; 2],
        radius_cm: f64,
    ) -> Option<u64> {
        let geom = self.active_sketch_geometry(sketch_index)?;
        let mut best: Option<(u64, f64)> = None;
        consider_lines(geom, point_cm, &mut best);
        consider_circles(geom, point_cm, &mut best);
        consider_arcs_and_points(geom, point_cm, &mut best);
        best.filter(|(_, dist)| *dist <= radius_cm)
            .map(|(id, _)| id)
    }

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

    /// Return `true` when `sketch_index` already has a geometric constraint of `wire_kind`
    /// touching `entity_ids`.
    ///
    /// # Example
    /// ```
    /// let ws = oblikovati_workspace::Workspace::new(
    ///     oblikovati_workspace::MemoryDocumentFiles::default(),
    /// );
    /// assert!(!ws.sketch_has_constraint_kind(0, "horizontal", &[1]));
    /// ```
    pub fn sketch_has_constraint_kind(
        &self,
        sketch_index: i64,
        wire_kind: &str,
        entity_ids: &[u64],
    ) -> bool {
        let Some(geom) = self.active_sketch_geometry(sketch_index) else {
            return false;
        };
        let expanded = expand_entity_ids(geom, entity_ids);
        geom.geometric_constraints_touching(&expanded)
            .iter()
            .any(|(_, _, kind, _)| kind.eq_ignore_ascii_case(wire_kind))
    }

    fn active_sketch_geometry(&self, sketch_index: i64) -> Option<&Sketch2D> {
        let doc_id = self.state.active_document_id()?;
        let part = self.state.require_part(doc_id).ok()?;
        let sketches = part.document().sketches().sketches();
        if sketch_index == 0 {
            return sketches.first().map(|s| s.geometry());
        }
        sketches
            .iter()
            .find(|s| s.id().0 as i64 == sketch_index)
            .or_else(|| {
                usize::try_from(sketch_index)
                    .ok()
                    .and_then(|i| sketches.get(i))
            })
            .map(|s| s.geometry())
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
    out
}

fn consider_lines(geom: &Sketch2D, pt: [f64; 2], best: &mut Option<(u64, f64)>) {
    for line in geom.lines() {
        let Some(a) = geom.points().iter().find(|p| p.id == line.endpoints[0]) else {
            continue;
        };
        let Some(b) = geom.points().iter().find(|p| p.id == line.endpoints[1]) else {
            continue;
        };
        update_best(
            best,
            line.id.0,
            point_to_segment_dist(pt, a.position, b.position),
        );
    }
}

fn consider_circles(geom: &Sketch2D, pt: [f64; 2], best: &mut Option<(u64, f64)>) {
    for circle in geom.circles() {
        let Some(center) = geom.points().iter().find(|p| p.id == circle.center) else {
            continue;
        };
        let dist =
            ((pt[0] - center.position[0]).hypot(pt[1] - center.position[1]) - circle.radius).abs();
        update_best(best, circle.id.0, dist);
    }
}

fn consider_arcs_and_points(geom: &Sketch2D, pt: [f64; 2], best: &mut Option<(u64, f64)>) {
    for arc in geom.arcs() {
        let Some(c) = geom.points().iter().find(|p| p.id == arc.center) else {
            continue;
        };
        let Some(s) = geom.points().iter().find(|p| p.id == arc.start) else {
            continue;
        };
        let r = (s.position[0] - c.position[0]).hypot(s.position[1] - c.position[1]);
        let dist = ((pt[0] - c.position[0]).hypot(pt[1] - c.position[1]) - r).abs();
        update_best(best, arc.id.0, dist);
    }
    for p in geom.points() {
        let dist = (pt[0] - p.position[0]).hypot(pt[1] - p.position[1]);
        update_best(best, p.id.0, dist);
    }
}

fn update_best(best: &mut Option<(u64, f64)>, id: u64, dist: f64) {
    let replace = match *best {
        None => true,
        Some((_, cur)) => dist < cur,
    };
    if replace {
        *best = Some((id, dist));
    }
}

fn point_to_segment_dist(p: [f64; 2], a: [f64; 2], b: [f64; 2]) -> f64 {
    let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
    let len_sq = dx * dx + dy * dy;
    if len_sq <= 1e-12 {
        return (p[0] - a[0]).hypot(p[1] - a[1]);
    }
    let t = (((p[0] - a[0]) * dx + (p[1] - a[1]) * dy) / len_sq).clamp(0.0, 1.0);
    (p[0] - (a[0] + t * dx)).hypot(p[1] - (a[1] + t * dy))
}

fn build_section_recipe(
    mode: Option<&str>,
    planes: &[[[f64; 3]; 3]],
) -> Result<Option<PartDesignViewSection>, WorkspaceError> {
    let Some(mode_name) = mode else {
        return Ok(None);
    };
    let parsed_mode = parse_section_mode(mode_name)?;
    let specs: Vec<SectionPlaneSpec> = planes
        .iter()
        .map(|&[origin, normal, u_axis]| SectionPlaneSpec {
            origin,
            normal,
            u_axis,
        })
        .collect();
    let section = PartDesignViewSection {
        mode: parsed_mode,
        planes: specs,
    };
    section.validate().map_err(WorkspaceError::Invalid)?;
    Ok(Some(section))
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
