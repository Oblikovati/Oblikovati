// SPDX-License-Identifier: GPL-2.0-only
//! Authored Part Modify Mark feature recipe, validation, and 3D curve resolution (#3918).
use super::{
    FeatureId, FeatureReadFootprint, FeatureReadKey, fillet::reference_identity,
    work_geometry::WorkGeometryEvaluation,
};
use crate::{
    document_sketch::DocumentSketchId,
    history::DocumentSnapshot,
    sketch::{Sketch2D, SketchEntityId, SketchPlane},
};
use std::collections::BTreeSet;

/// The reason when the body of a mark is not a solid.
pub(crate) const NO_VOLUME: &str = "Mark failed. The selected component has no volume.";

/// Marking depth mode applied to one geometry set.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum MarkType {
    /// Etch or imprint onto the target surface only.
    #[default]
    MarkSurface,
    /// Project and mark through the target solid onto opposing faces.
    MarkThrough,
}

impl MarkType {
    /// User-facing label shown in the Mark Properties panel dropdown.
    pub fn label(self) -> &'static str {
        match self {
            Self::MarkSurface => "Mark Surface",
            Self::MarkThrough => "Mark Through",
        }
    }
}

/// Target surface projection method for Mark.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum MarkMethod {
    /// Method 1: project sketch geometry onto the closest solid face.
    #[default]
    ProjectToClosestFace,
    /// Method 2: wrap sketch geometry onto explicitly selected faces (with optional face chain).
    WrapToFace,
}

impl MarkMethod {
    /// User-facing label shown in the Mark Properties panel.
    pub fn label(self) -> &'static str {
        match self {
            Self::ProjectToClosestFace => "Project to Closest Face",
            Self::WrapToFace => "Wrap to Face",
        }
    }
}

/// Projection direction relative to the source sketch plane normal.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum MarkDirection {
    #[default]
    Positive,
    Negative,
    Symmetric,
}

/// One authored Mark Geometry Set referencing sketch entities and its marking type.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MarkGeometrySet {
    pub sketch: DocumentSketchId,
    pub curves: Vec<SketchEntityId>,
    #[serde(default)]
    pub mark_type: MarkType,
}

/// Persisted Part Modify Mark recipe (source version 54 / Part program version 64).
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MarkRecipe {
    pub version: u32,
    pub body: Vec<u8>,
    pub geometry_sets: Vec<MarkGeometrySet>,
    #[serde(default)]
    pub method: MarkMethod,
    #[serde(default)]
    pub faces: Vec<Vec<u8>>,
    #[serde(default)]
    pub automatic_face_chain: bool,
    #[serde(default)]
    pub direction: MarkDirection,
}

/// Validated authored Mark definition.
#[derive(Clone, Debug, PartialEq)]
pub struct MarkDefinition {
    recipe: MarkRecipe,
    body_source: FeatureId,
    face_sources: Vec<FeatureId>,
}

/// Resolved 3D geometry for one Mark Geometry Set ready for Martensite evaluation.
#[derive(Clone, Debug, PartialEq)]
pub struct ResolvedMarkGeometrySet {
    pub mark_type: MarkType,
    pub plane: SketchPlane,
    pub polylines_3d: Vec<Vec<[f64; 3]>>,
}

/// Resolved Mark inputs ready for certified Martensite evaluation (model units: cm).
#[derive(Clone, Debug, PartialEq)]
pub struct ResolvedMark {
    pub body: Vec<u8>,
    pub geometry_sets: Vec<ResolvedMarkGeometrySet>,
    pub method: MarkMethod,
    pub faces: Vec<Vec<u8>>,
    pub automatic_face_chain: bool,
    pub direction: MarkDirection,
}

fn validate_mark_curves(index: usize, curves: &[SketchEntityId]) -> Result<(), String> {
    if curves.is_empty() {
        return Err(format!(
            "mark geometry set {index}: expected at least one sketch curve"
        ));
    }
    let mut unique = BTreeSet::new();
    for curve in curves {
        if curve.0 == 0 || !unique.insert(*curve) {
            return Err(format!(
                "mark geometry set {index} curve {curve:?}: expected unique nonzero curve id"
            ));
        }
    }
    Ok(())
}

fn validate_mark_version(version: u32) -> Result<(), String> {
    if version != 1 {
        return Err(format!("mark recipe version {version}: expected 1"));
    }
    Ok(())
}

fn validate_mark_geometry_sets(sets: &[MarkGeometrySet]) -> Result<(), String> {
    if sets.is_empty() {
        return Err("mark geometry sets: expected at least one geometry set".into());
    }
    for (i, s) in sets.iter().enumerate() {
        validate_mark_geometry_set(i, s)?;
    }
    Ok(())
}

fn extend_mark_sketch_reads(
    part: &crate::eval_source::PartEvalSnapshot,
    sketch_id: DocumentSketchId,
    keys: &mut BTreeSet<FeatureReadKey>,
) -> Result<bool, String> {
    let sketch = part
        .sketches
        .get(sketch_id)
        .map_err(|c| format!("mark sketch {sketch_id:?}: {c}"))?;
    keys.extend(sketch.read_footprint().keys().iter().copied());
    Ok(sketch.read_footprint().has_unattributed_reads())
}

fn validate_mark_geometry_set(index: usize, set: &MarkGeometrySet) -> Result<(), String> {
    if set.sketch.0 == 0 {
        let sk = set.sketch;
        return Err(format!(
            "mark geometry set {index} sketch {sk:?}: expected nonzero sketch id"
        ));
    }
    validate_mark_curves(index, &set.curves)
}

fn validate_mark_faces(
    method: MarkMethod,
    faces: &[Vec<u8>],
    document: oblikovati_foundation::DocumentGuid,
) -> Result<Vec<FeatureId>, String> {
    if method == MarkMethod::WrapToFace && faces.is_empty() {
        return Err("mark wrap faces: expected at least one target face for Wrap to Face".into());
    }
    let mut seen = BTreeSet::new();
    faces
        .iter()
        .map(|face| validate_one_mark_face(face, document, &mut seen))
        .collect()
}

fn validate_one_mark_face<'a>(
    face: &'a [u8],
    document: oblikovati_foundation::DocumentGuid,
    seen: &mut BTreeSet<&'a [u8]>,
) -> Result<FeatureId, String> {
    let (face_doc, face_source) = reference_identity(face, 1, "mark face")?;
    if face_doc != document {
        return Err(format!(
            "mark face document {face_doc:?}: expected body document {document:?}"
        ));
    }
    if !seen.insert(face) {
        return Err("mark faces: expected unique face reference keys".into());
    }
    Ok(face_source)
}

impl MarkDefinition {
    /// Validate and construct a Mark definition from its serialized recipe.
    /// Example: `MarkDefinition::from_recipe(recipe)?`.
    pub fn from_recipe(recipe: MarkRecipe) -> Result<Self, String> {
        validate_mark_version(recipe.version)?;
        let (document, body_source) = reference_identity(&recipe.body, 4, "mark body")?;
        validate_mark_geometry_sets(&recipe.geometry_sets)?;
        let face_sources = validate_mark_faces(recipe.method, &recipe.faces, document)?;
        Ok(Self {
            recipe,
            body_source,
            face_sources,
        })
    }

    /// Copy authored inputs for persistence; example: `mark.recipe()`.
    pub fn recipe(&self) -> MarkRecipe {
        self.recipe.clone()
    }

    /// Inspect the target solid body reference key; example: `mark.body()`.
    pub fn body(&self) -> &[u8] {
        &self.recipe.body
    }

    /// Inspect the producer feature of the target body; example: `mark.body_source()`.
    pub fn body_source(&self) -> FeatureId {
        self.body_source
    }

    /// Inspect the authored geometry sets; example: `mark.geometry_sets()`.
    pub fn geometry_sets(&self) -> &[MarkGeometrySet] {
        &self.recipe.geometry_sets
    }

    /// Inspect the authored projection method; example: `mark.method()`.
    pub fn method(&self) -> MarkMethod {
        self.recipe.method
    }

    /// Inspect the authored target faces; example: `mark.faces()`.
    pub fn faces(&self) -> &[Vec<u8>] {
        &self.recipe.faces
    }

    /// Inspect whether Automatic Face Chain is enabled; example: `mark.automatic_face_chain()`.
    pub fn automatic_face_chain(&self) -> bool {
        self.recipe.automatic_face_chain
    }

    /// Inspect the projection direction; example: `mark.direction()`.
    pub fn direction(&self) -> MarkDirection {
        self.recipe.direction
    }

    /// Collect feature and sketch read dependencies; example: `mark.reads(snapshot)?`.
    pub fn reads<S: crate::eval_source::PartEvalSource + ?Sized>(
        &self,
        snapshot: &S,
    ) -> Result<FeatureReadFootprint, String> {
        let part = snapshot.to_part_eval_snapshot();
        let mut keys = BTreeSet::from([FeatureReadKey::Feature(self.body_source)]);
        keys.extend(
            self.face_sources
                .iter()
                .copied()
                .map(FeatureReadKey::Feature),
        );
        let mut unattributed = false;
        for set in &self.recipe.geometry_sets {
            unattributed |= extend_mark_sketch_reads(&part, set.sketch, &mut keys)?;
        }
        Ok(FeatureReadFootprint::new(keys, unattributed))
    }

    /// Resolve all geometry sets to 3D world polylines for replay.
    /// Example: `mark.resolve_for_replay(snapshot, datums)?`.
    pub fn resolve_for_replay(
        &self,
        snapshot: &DocumentSnapshot,
        datums: &WorkGeometryEvaluation,
    ) -> Result<ResolvedMark, String> {
        let geometry_sets = self
            .recipe
            .geometry_sets
            .iter()
            .map(|set| resolve_mark_set(set, snapshot, datums))
            .collect::<Result<Vec<_>, _>>()?;
        Ok(ResolvedMark {
            body: self.recipe.body.clone(),
            geometry_sets,
            method: self.recipe.method,
            faces: self.recipe.faces.clone(),
            automatic_face_chain: self.recipe.automatic_face_chain,
            direction: self.recipe.direction,
        })
    }
}

fn resolve_mark_set(
    set: &MarkGeometrySet,
    snapshot: &DocumentSnapshot,
    datums: &WorkGeometryEvaluation,
) -> Result<ResolvedMarkGeometrySet, String> {
    let sketch = snapshot
        .require_converged_sketch_with_datums(set.sketch, datums)
        .map_err(|cause| format!("mark sketch {}: {cause}", set.sketch.0))?;
    let polylines_3d =
        sample_sketch_curves_3d(sketch.sketch.geometry(), sketch.plane, &set.curves)?;
    Ok(ResolvedMarkGeometrySet {
        mark_type: set.mark_type,
        plane: sketch.plane,
        polylines_3d,
    })
}

fn sample_sketch_curves_3d(
    geometry: &Sketch2D,
    plane: SketchPlane,
    curves: &[SketchEntityId],
) -> Result<Vec<Vec<[f64; 3]>>, String> {
    let mut polylines = Vec::with_capacity(curves.len());
    for &curve_id in curves {
        let pts_2d = sample_one_curve_2d(geometry, curve_id)?;
        let pts_3d = pts_2d
            .into_iter()
            .map(|pt| plane_to_world(plane, pt))
            .collect();
        polylines.push(pts_3d);
    }
    Ok(polylines)
}

fn sample_circle_2d(center: [f64; 2], radius: f64) -> Vec<[f64; 2]> {
    let steps = 32usize;
    (0..=steps)
        .map(|i| {
            let theta = (i as f64 / steps as f64) * std::f64::consts::TAU;
            [
                center[0] + radius * theta.cos(),
                center[1] + radius * theta.sin(),
            ]
        })
        .collect()
}

fn sample_arc_points(center: [f64; 2], start: [f64; 2], end: [f64; 2], ccw: bool) -> Vec<[f64; 2]> {
    let radius = (start[0] - center[0])
        .hypot(start[1] - center[1])
        .max(crate::tolerances::DIRECTION_TOL);
    let a0 = (start[1] - center[1]).atan2(start[0] - center[0]);
    let mut a1 = (end[1] - center[1]).atan2(end[0] - center[0]);
    if ccw && a1 <= a0 {
        a1 += std::f64::consts::TAU;
    } else if !ccw && a1 >= a0 {
        a1 -= std::f64::consts::TAU;
    }
    (0..=20)
        .map(|i| {
            let a = a0 + (a1 - a0) * (i as f64 / 20.0);
            [center[0] + radius * a.cos(), center[1] + radius * a.sin()]
        })
        .collect()
}

fn sample_arc_2d(geometry: &Sketch2D, id: SketchEntityId) -> Result<Vec<[f64; 2]>, String> {
    let arc = geometry
        .arc(id)
        .map_err(|c| format!("mark arc {id:?}: {c}"))?;
    let pt = |pid| {
        geometry
            .point(pid)
            .map(|p| p.position)
            .map_err(|c| format!("mark arc {id:?}: {c}"))
    };
    Ok(sample_arc_points(
        pt(arc.center)?,
        pt(arc.start)?,
        pt(arc.end)?,
        arc.counter_clockwise,
    ))
}

fn sample_line_2d(geometry: &Sketch2D, id: SketchEntityId) -> Result<Vec<[f64; 2]>, String> {
    let line = geometry
        .line(id)
        .map_err(|c| format!("mark line {id:?}: {c}"))?;
    let a = geometry
        .point(line.endpoints[0])
        .map_err(|c| format!("mark line {id:?}: {c}"))?;
    let b = geometry
        .point(line.endpoints[1])
        .map_err(|c| format!("mark line {id:?}: {c}"))?;
    Ok(vec![a.position, b.position])
}

fn sample_one_curve_2d(geometry: &Sketch2D, id: SketchEntityId) -> Result<Vec<[f64; 2]>, String> {
    if geometry.line(id).is_ok() {
        return sample_line_2d(geometry, id);
    }
    if let Ok(circle) = geometry.circle(id) {
        let c = geometry
            .point(circle.center)
            .map_err(|e| format!("mark circle {id:?}: {e}"))?;
        return Ok(sample_circle_2d(c.position, circle.radius));
    }
    if geometry.arc(id).is_ok() {
        return sample_arc_2d(geometry, id);
    }
    Err(format!(
        "mark curve {id:?}: expected a line, circle, or arc in the selected sketch"
    ))
}

fn plane_to_world(plane: SketchPlane, pt: [f64; 2]) -> [f64; 3] {
    let recipe = plane.recipe();
    [
        recipe.origin[0] + pt[0] * recipe.x_axis[0] + pt[1] * recipe.y_axis[0],
        recipe.origin[1] + pt[0] * recipe.x_axis[1] + pt[1] * recipe.y_axis[1],
        recipe.origin[2] + pt[0] * recipe.x_axis[2] + pt[1] * recipe.y_axis[2],
    ]
}

#[cfg(test)]
#[path = "mark_tests.rs"]
mod tests;
