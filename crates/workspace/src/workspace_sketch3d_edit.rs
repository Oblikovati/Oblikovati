// SPDX-License-Identifier: GPL-2.0-only
//! Direct 3D sketch line trim and extend operations with single-step undo (#4431).

use crate::{types::WorkspaceError, workspace::Workspace};
use oblikovati_foundation::{DocumentId, DocumentSketchId, DomainError, RecipeIdAllocator};
use oblikovati_sketch::{DocumentSketches, PlacedSketch, Sketch3D, SketchEntityId, SketchPlane};
use oblikovati_storage::DocumentFiles;
use std::cell::OnceCell;

const SPATIAL_EDIT_TOL: f64 = 1e-3;
/// tol:screen - a part of the pick radius of some pixels: a hand cannot point more exactly.
const SAME_PLACE: f64 = 0.4;

impl<F: DocumentFiles> Workspace<F> {
    /// Trim a 3D sketch line at `pick_point` to the nearest intersecting sketch curves as one undo
    /// step. Returns `Ok(false)` when no interior boundary exists on the line.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let mut ws = Workspace::new(MemoryDocumentFiles::default());
    /// assert!(ws.trim_spatial_line(1, [0.0; 3]).is_err());
    /// ```
    pub fn trim_spatial_line(
        &mut self,
        line_id: u64,
        pick_point: [f64; 3],
    ) -> Result<bool, WorkspaceError> {
        self.run_spatial_line_edit("Trim 3D Sketch", line_id, &|sketch, alloc| {
            sketch.trim_line(SketchEntityId(line_id), pick_point, SPATIAL_EDIT_TOL, alloc)
        })
    }

    /// Extend a 3D sketch line from the end nearest `pick_point` to the nearest intersecting
    /// boundary curve as one undo step. Returns `Ok(false)` when no boundary lies ahead.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let mut ws = Workspace::new(MemoryDocumentFiles::default());
    /// assert!(ws.extend_spatial_line(1, [0.0; 3]).is_err());
    /// ```
    pub fn extend_spatial_line(
        &mut self,
        line_id: u64,
        pick_point: [f64; 3],
    ) -> Result<bool, WorkspaceError> {
        self.run_spatial_line_edit("Extend 3D Sketch", line_id, &|sketch, alloc| {
            sketch.extend_line(SketchEntityId(line_id), pick_point, SPATIAL_EDIT_TOL, alloc)
        })
    }

    /// Toggle construction format on `entity_ids` in the open 3D sketch as one undo step.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let mut ws = Workspace::new(MemoryDocumentFiles::default());
    /// assert!(ws.toggle_spatial_construction(&[1]).is_err());
    /// ```
    pub fn toggle_spatial_construction(
        &mut self,
        entity_ids: &[u64],
    ) -> Result<bool, WorkspaceError> {
        let ids: Vec<SketchEntityId> = entity_ids.iter().copied().map(SketchEntityId).collect();
        self.run_spatial_line_edit("Construction 3D Sketch", 0, &|sketch, _| {
            Ok(sketch.toggle_construction(&ids))
        })
    }

    /// Toggle control-polygon visibility for the CV spline matching `entity_id` as one undo step.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let mut ws = Workspace::new(MemoryDocumentFiles::default());
    /// assert!(ws.toggle_spatial_polygon_visibility(1).is_err());
    /// ```
    pub fn toggle_spatial_polygon_visibility(
        &mut self,
        entity_id: u64,
    ) -> Result<bool, WorkspaceError> {
        let id = SketchEntityId(entity_id);
        self.run_spatial_line_edit("Polygon Visibility", entity_id, &|sketch, _| {
            Ok(sketch.toggle_spline_polygon_visibility(id))
        })
    }

    /// Change the spline `entity_id` of the open 3D sketch as one undo step: it goes
    /// through its points (`interpolates`), or has them as control vertices. Returns `Ok(false)`
    /// when it is so already.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let mut ws = Workspace::new(MemoryDocumentFiles::default());
    /// assert!(ws.convert_spatial_spline(1, false).is_err());
    /// ```
    pub fn convert_spatial_spline(
        &mut self,
        entity_id: u64,
        interpolates: bool,
    ) -> Result<bool, WorkspaceError> {
        let id = SketchEntityId(entity_id);
        self.run_spatial_line_edit("Convert Spline", entity_id, &|sketch, _| {
            Ok(sketch.with_converted_spline(id, interpolates))
        })
    }

    /// The points and then the curves of the visible 2D sketches near the pick ray `line`, for a
    /// click while a 3D sketch is open. Each one has its panel reference and its name in a list.
    /// The pick radius is `aperture[0]` at the start of the ray, and it grows by `aperture[1]`
    /// for each centimeter.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let mut ws = Workspace::new(MemoryDocumentFiles::default());
    /// let line = [[0.0, 0.0, 10.0], [0.0, 0.0, -1.0]];
    /// assert!(ws.pick_visible_planar_items(line, [0.1, 0.0]).is_empty());
    /// ```
    pub fn pick_visible_planar_items(
        &mut self,
        line: [[f64; 3]; 2],
        aperture: [f64; 2],
    ) -> Vec<(String, String)> {
        let part = self.picked_part();
        let Ok((evaluated, part)) = part.and_then(|id| self.part_with_result(id)) else {
            return Vec::new();
        };
        let all = OnceCell::new();
        let planes = |placed: &PlacedSketch| {
            let all = all.get_or_init(|| evaluated.sketch_planes(part));
            all.get(&placed.id()).copied()
        };
        planar_rows_near(part.sketches(), &planes, (line, aperture))
    }

    /// Return whether `a` and `b` are two lines in the open 3D sketch that share no endpoint.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let ws = Workspace::new(MemoryDocumentFiles::default());
    /// assert!(!ws.is_separate_spatial_line_pair(1, 2));
    /// ```
    pub fn is_separate_spatial_line_pair(&self, a: u64, b: u64) -> bool {
        let Some(open) = self
            .require_open_spatial_sketch("Pair")
            .ok()
            .and_then(|(doc, sk)| self.state.sketches_of(doc)?.spatial(sk))
        else {
            return false;
        };
        let (Some(la), Some(lb)) = (
            open.lines().iter().find(|l| l.id.0 == a),
            open.lines().iter().find(|l| l.id.0 == b),
        ) else {
            return false;
        };
        !la.endpoints
            .iter()
            .any(|&pa| lb.endpoints.iter().any(|&pb| same_endpoint(open, pa, pb)))
    }

    /// Inspect context-menu capabilities for `entity_id` in the open 3D sketch:
    /// `(is_equation_curve, is_cv_spline, is_interp_spline, polygon_visible, construction, has_curvature)`.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let ws = Workspace::new(MemoryDocumentFiles::default());
    /// assert!(!ws.spatial_entity_menu_flags(1, false).0);
    /// ```
    pub fn spatial_entity_menu_flags(
        &self,
        entity_id: u64,
        is_point: bool,
    ) -> (bool, bool, bool, Option<bool>, Option<bool>, bool) {
        let sketch = self
            .require_open_spatial_sketch("Menu")
            .ok()
            .and_then(|(doc, sk)| self.state.sketches_of(doc)?.spatial(sk));
        let Some(sketch) = sketch else {
            return (false, false, false, None, None, false);
        };
        let id = SketchEntityId(entity_id);
        match is_point {
            true => point_menu_flags(sketch, id),
            false => curve_menu_flags(sketch, id),
        }
    }

    fn run_spatial_line_edit(
        &mut self,
        label: &str,
        _line_id: u64,
        edit: &SpatialLineEdit<'_>,
    ) -> Result<bool, WorkspaceError> {
        let (doc_id, sketch_id) = self.require_open_spatial_sketch(label)?;
        if !self.spatial_edit_changes(doc_id, sketch_id, edit) {
            return Ok(false);
        }
        self.apply_spatial_line_edit(doc_id, sketch_id, label, edit)
    }

    fn require_open_spatial_sketch(
        &self,
        label: &str,
    ) -> Result<(DocumentId, DocumentSketchId), WorkspaceError> {
        let doc_id = self
            .active_document_id()
            .ok_or_else(|| WorkspaceError::Invalid(format!("{label}: expected an open part")))?;
        let sketch_id = self
            .state
            .sketches_of(doc_id)
            .and_then(|all| all.spatial_sketches().iter().find(|s| s.editing()))
            .map(Sketch3D::id)
            .ok_or_else(|| {
                WorkspaceError::Invalid(format!("{label}: expected an open 3D sketch"))
            })?;
        Ok((doc_id, sketch_id))
    }

    fn spatial_edit_changes(
        &self,
        doc_id: DocumentId,
        sketch_id: DocumentSketchId,
        edit: &SpatialLineEdit<'_>,
    ) -> bool {
        let sketches = self.state.sketches_of(doc_id);
        let Some(sketch) = sketches.and_then(|all| all.spatial(sketch_id)) else {
            return false;
        };
        let mut probe = 1_000_000u64;
        let mut alloc = || {
            probe += 1;
            Ok(SketchEntityId(probe))
        };
        matches!(edit(sketch, &mut alloc), Ok(Some(_)))
    }

    fn apply_spatial_line_edit(
        &mut self,
        doc_id: DocumentId,
        sketch_id: DocumentSketchId,
        label: &str,
        edit: &SpatialLineEdit<'_>,
    ) -> Result<bool, WorkspaceError> {
        self.state.edit_sketch_owner(doc_id, label, |part| {
            part.edit_spatial_sketches(|sketches, _, ids| {
                edit_open_spatial_sketch(sketches, ids, sketch_id, label, edit)
            })
        })
    }
}

type SpatialLineEdit<'a> = dyn Fn(
        &Sketch3D,
        &mut dyn FnMut() -> Result<SketchEntityId, String>,
    ) -> Result<Option<Sketch3D>, String>
    + 'a;

fn edit_open_spatial_sketch(
    sketches: &mut oblikovati_sketch::DocumentSketches,
    ids: &mut RecipeIdAllocator,
    sketch_id: DocumentSketchId,
    label: &str,
    edit: &SpatialLineEdit<'_>,
) -> Result<bool, DomainError> {
    let current = sketches
        .spatial(sketch_id)
        .ok_or_else(|| validation_err(label, "an open 3D sketch"))?;
    let mut alloc = || alloc_id(ids);
    let Some(next) = edit(current, &mut alloc).map_err(|e| validation_err(label, e))? else {
        return Ok(false);
    };
    sketches
        .replace_spatial(next)
        .map(|()| true)
        .map_err(|e| validation_err(label, e))
}

fn validation_err(label: &str, cause: impl ToString) -> DomainError {
    DomainError::Validation {
        subject: label.into(),
        expected: cause.to_string(),
    }
}

fn alloc_id(ids: &mut RecipeIdAllocator) -> Result<SketchEntityId, String> {
    ids.allocate()
        .map(SketchEntityId)
        .map_err(|cause| cause.to_string())
}

/// The rows of [`Workspace::pick_visible_planar_items`] for a pick ray with its aperture.
fn planar_rows_near(
    sketches: &DocumentSketches,
    planes: &dyn Fn(&PlacedSketch) -> Option<SketchPlane>,
    (line, aperture): ([[f64; 3]; 2], [f64; 2]),
) -> Vec<(String, String)> {
    let near = |at| share_of_pick_radius(line, aperture, at);
    let points = sketches.visible_planar_points_at(planes, near);
    let mut curves = sketches.visible_planar_curves_at(line, planes, near);
    sort_crossing_curves(&mut curves);
    let points = points.into_iter().map(|it| ("Point", it.0, it.1, it.2));
    let curves = curves.into_iter().map(|it| ("Curve", it.0, it.1, it.2));
    points.chain(curves).map(planar_row).collect()
}

/// The panel reference of a 2D sketch item and its name in a list.
fn planar_row(item: (&str, DocumentSketchId, String, u64)) -> (String, String) {
    let (word, sketch, name, id) = item;
    let reference = format!("sketch:{}/entity/{id}", sketch.0);
    (reference, format!("{word} ({name})"))
}

/// The order of the curves at a crossing must not depend on a part of a pixel, thus the curves that
/// are almost as near as the nearest one have the order of their creation.
fn sort_crossing_curves(curves: &mut [(DocumentSketchId, String, u64, f64)]) {
    let nearest = curves.iter().map(|row| row.3).fold(f64::INFINITY, f64::min);
    let rank = |distance: f64| match distance <= nearest + SAME_PLACE {
        true => 0.0,
        false => distance,
    };
    curves.sort_by(|a, b| {
        let by_distance = rank(a.3).total_cmp(&rank(b.3));
        by_distance.then(a.0.cmp(&b.0)).then(a.2.cmp(&b.2))
    });
}

/// The distance of `at` from the ray as a part of the pick radius there; `None` for a position that
/// a click does not select.
fn share_of_pick_radius(
    [origin, dir]: [[f64; 3]; 2],
    aperture: [f64; 2],
    at: [f64; 3],
) -> Option<f64> {
    let rel = [at[0] - origin[0], at[1] - origin[1], at[2] - origin[2]];
    let depth = rel[0] * dir[0] + rel[1] * dir[1] + rel[2] * dir[2];
    if depth < 0.0 {
        return None;
    }
    let perp = [
        rel[0] - depth * dir[0],
        rel[1] - depth * dir[1],
        rel[2] - depth * dir[2],
    ];
    let dist = (perp[0] * perp[0] + perp[1] * perp[1] + perp[2] * perp[2]).sqrt();
    let radius = aperture[0] + depth * aperture[1];
    (dist <= radius && radius > 0.0).then_some(dist / radius)
}

fn same_endpoint(sketch: &Sketch3D, pa: SketchEntityId, pb: SketchEntityId) -> bool {
    if pa == pb {
        return true;
    }
    let (Some(a), Some(b)) = (sketch.point(pa), sketch.point(pb)) else {
        return false;
    };
    (0..3).all(|i| (a.position[i] - b.position[i]).abs() < 1e-6)
}

fn point_menu_flags(
    sketch: &Sketch3D,
    id: SketchEntityId,
) -> (bool, bool, bool, Option<bool>, Option<bool>, bool) {
    let poly = sketch
        .splines()
        .iter()
        .find(|s| !s.is_interpolation() && s.control_vertices.contains(&id))
        .map(|s| s.polygon_visible);
    (false, false, false, poly, None, false)
}

fn curve_menu_flags(
    sketch: &Sketch3D,
    id: SketchEntityId,
) -> (bool, bool, bool, Option<bool>, Option<bool>, bool) {
    let spline = sketch.splines().iter().find(|s| s.id == id);
    let is_interp = spline.is_some_and(|s| s.is_interpolation());
    let is_cv = spline.is_some_and(|s| !s.is_interpolation());
    let is_eq = sketch.equation_curves().iter().any(|c| c.id == id);
    let has_curv = is_eq || spline.is_some() || sketch.arcs().iter().any(|a| a.id == id);
    (
        is_eq,
        is_cv,
        is_interp,
        is_cv.then(|| spline.map(|s| s.polygon_visible)).flatten(),
        sketch.is_entity_construction(id),
        has_curv,
    )
}
