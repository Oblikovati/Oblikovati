// SPDX-License-Identifier: GPL-2.0-only
//! Persistent associative 2D sketch geometry projections (sketch recipe version 19).
use super::{DocumentSketchId, DocumentSketches, PlacedSketch, PlacedSketchRecipe};
use crate::{
    feature::{FeatureId, work_axis::WorkAxisReference},
    sketch::{SketchConstraintId, SketchEntityId, SketchError},
};

/// Source identity for one associatively projected 2D sketch entity.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub enum SketchProjectionSource {
    /// Entity projected from another 2D sketch in the same document.
    SketchEntity {
        sketch: DocumentSketchId,
        entity: SketchEntityId,
    },
    /// Origin work axis projected into the sketch plane.
    OriginAxis(WorkAxisReference),
    /// Origin center point projected into the sketch plane.
    OriginCenterPoint,
    /// Named solid edge projected into the sketch plane.
    SolidEdge { feature: FeatureId, key: Vec<u8> },
    /// Named solid vertex projected into the sketch plane.
    SolidVertex { feature: FeatureId, key: Vec<u8> },
    /// Cut-edge curve produced by intersecting a visible solid body with the sketch plane.
    CutEdge { feature: FeatureId, index: u32 },
    /// Unfolded sheet-metal face boundary segment created by Project Flat Pattern.
    FlatPatternFace {
        feature: FeatureId,
        key: Vec<u8>,
        index: u32,
    },
    /// One curve of a silhouette: the request as JSON, the position of the curve in the outline, and
    /// the number of curves of that outline (#4405).
    Silhouette {
        request: String,
        index: u32,
        count: u32,
    },
}

/// Authored association for one projected 2D sketch entity and its owned points.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SketchGeometryProjection {
    pub entity: SketchEntityId,
    pub points: Vec<SketchEntityId>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ground_constraint: Option<SketchConstraintId>,
    pub source: SketchProjectionSource,
}

impl PlacedSketch {
    /// Inspect projected geometry associations on this sketch in authored order.
    pub fn geometry_projections(&self) -> &[SketchGeometryProjection] {
        &self.geometry_projections
    }

    /// Whether a linked projection of `source` is in this sketch. The text is as in the references
    /// of `sketch.project`: `sketch:1/entity/4`, `edge:<key>`, or `vertex:<key>`.
    ///
    /// # Example
    /// ```
    /// use oblikovati_sketch::DocumentSketches;
    /// let sketches = DocumentSketches::default();
    /// assert!(!sketches.sketches().iter().any(|it| it.projects("sketch:1/entity/4")));
    /// ```
    pub fn projects(&self, source: &str) -> bool {
        let mut links = self.geometry_projections.iter();
        links.any(|link| match &link.source {
            SketchProjectionSource::SketchEntity { sketch, entity } => {
                source == format!("sketch:{}/entity/{}", sketch.0, entity.0)
            }
            SketchProjectionSource::SolidEdge { key, .. }
            | SketchProjectionSource::SolidVertex { key, .. } => key == source.as_bytes(),
            _ => false,
        })
    }

    /// Whether this sketch explicitly owns any associative `CutEdge` projections.
    pub fn has_cut_edge_projections(&self) -> bool {
        self.geometry_projections
            .iter()
            .any(|p| matches!(p.source, SketchProjectionSource::CutEdge { .. }))
    }

    /// Count of associative `CutEdge` projection records on this sketch.
    pub fn cut_edge_projection_count(&self) -> usize {
        self.geometry_projections
            .iter()
            .filter(|p| matches!(p.source, SketchProjectionSource::CutEdge { .. }))
            .count()
    }

    /// Next monotonic cut-edge index for appending new `CutEdge` projections.
    pub fn next_cut_edge_index(&self) -> u32 {
        self.geometry_projections
            .iter()
            .filter_map(|p| match p.source {
                SketchProjectionSource::CutEdge { index, .. } => Some(index + 1),
                _ => None,
            })
            .max()
            .unwrap_or(0)
    }

    /// Curve entity IDs owned by associative `CutEdge` projections from `feature`.
    pub fn cut_edge_entities_for_feature(&self, feature: FeatureId) -> Vec<SketchEntityId> {
        self.geometry_projections
            .iter()
            .filter(|p| {
                matches!(
                    p.source,
                    SketchProjectionSource::CutEdge { feature: f, .. } if f == feature
                )
            })
            .map(|p| p.entity)
            .collect()
    }

    /// All curve and point entity IDs owned exclusively by `CutEdge` projections (sorted, deduped).
    pub fn cut_edge_owned_entities(&self) -> Vec<SketchEntityId> {
        let mut ids = Vec::new();
        for proj in &self.geometry_projections {
            if matches!(proj.source, SketchProjectionSource::CutEdge { .. }) {
                ids.push(proj.entity);
                ids.extend_from_slice(&proj.points);
            }
        }
        ids.sort_by_key(|id| id.0);
        ids.dedup();
        ids
    }
}

impl PlacedSketch {
    fn link_projection_to(
        &mut self,
        position: usize,
        source: SketchProjectionSource,
    ) -> Result<(), SketchError> {
        if !matches!(source, SketchProjectionSource::SketchEntity { .. }) {
            self.release_projected_geometry(position)?;
        }
        self.geometry_projections[position].source = source;
        self.evaluation = None;
        Ok(())
    }

    /// Let the geometry of one projection record move: remove its ground constraint and its held
    /// points. The points of a record without a ground constraint are anchors of the solve.
    fn release_projected_geometry(&mut self, position: usize) -> Result<(), SketchError> {
        let record = &mut self.geometry_projections[position];
        record.points.clear();
        let ground = record.ground_constraint.take();
        // The user can delete the ground constraint as a relation before the link changes.
        let is_owned = |id| self.geometry.constraints().iter().any(|row| row.id == id);
        if let Some(ground) = ground.filter(|id| is_owned(*id)) {
            self.geometry.remove_geometric_constraint(ground)?;
        }
        Ok(())
    }
}

impl DocumentSketches {
    /// Replace the projected geometry records for one sketch.
    pub fn set_geometry_projections(
        &mut self,
        id: DocumentSketchId,
        projections: Vec<SketchGeometryProjection>,
    ) -> Result<(), SketchError> {
        let index = self.index(id)?;
        if self.sketches[index].geometry_projections == projections {
            return Ok(());
        }
        self.sketches[index].geometry_projections = projections;
        self.sketches[index].evaluation = None;
        Ok(())
    }

    /// Append new associative geometry projection records while preserving all existing records.
    ///
    /// # Examples
    /// ```
    /// use oblikovati_foundation::DocumentSketchId;
    /// use oblikovati_sketch::DocumentSketches;
    ///
    /// let mut sketches = DocumentSketches::default();
    /// assert!(sketches.append_geometry_projections(DocumentSketchId(1), Vec::new()).is_ok());
    /// ```
    pub fn append_geometry_projections(
        &mut self,
        id: DocumentSketchId,
        added: Vec<SketchGeometryProjection>,
    ) -> Result<(), SketchError> {
        if added.is_empty() {
            return Ok(());
        }
        let index = self.index(id)?;
        let mut next = self.sketches[index].geometry_projections.clone();
        next.extend(added);
        self.set_geometry_projections(id, next)
    }

    /// Break the associative link for `entity`, removing its projection record and ground
    /// constraint so the curve becomes editable sketch geometry with its natural DOF.
    ///
    /// # Examples
    /// ```
    /// use oblikovati_foundation::DocumentSketchId;
    /// use oblikovati_sketch::{DocumentSketches, SketchEntityId};
    ///
    /// let mut sketches = DocumentSketches::default();
    /// assert!(sketches.break_geometry_projection_link(DocumentSketchId(1), SketchEntityId(1)).is_err());
    /// ```
    pub fn break_geometry_projection_link(
        &mut self,
        id: DocumentSketchId,
        entity: SketchEntityId,
    ) -> Result<bool, SketchError> {
        let idx = self.index(id)?;
        let sketch = &mut self.sketches[idx];
        let Some(pos) = sketch
            .geometry_projections
            .iter()
            .position(|p| p.entity == entity)
        else {
            return Ok(false);
        };
        sketch.release_projected_geometry(pos)?;
        sketch.geometry_projections.remove(pos);
        sketch.evaluation = None;
        Ok(true)
    }

    /// Replace the associative source reference of an existing projected 2D entity.
    ///
    /// The curve stays at its recorded place. Only a sketch entity can move it to the new source,
    /// thus each other source releases its ground, and the curve gets its natural DOF
    /// (scenario project-geometry-15).
    ///
    /// # Examples
    /// ```no_run
    /// use oblikovati_foundation::DocumentSketchId;
    /// use oblikovati_sketch::DocumentSketches;
    /// let _ = (DocumentSketchId(1), DocumentSketches::default());
    /// ```
    pub fn replace_geometry_projection_source(
        &mut self,
        id: DocumentSketchId,
        entity: SketchEntityId,
        source: SketchProjectionSource,
    ) -> Result<bool, SketchError> {
        let idx = self.index(id)?;
        let sketch = &mut self.sketches[idx];
        let mut projections = sketch.geometry_projections.iter();
        let Some(pos) = projections.position(|p| p.entity == entity) else {
            return Ok(false);
        };
        if sketch.geometry_projections[pos].source != source {
            sketch.link_projection_to(pos, source)?;
        }
        Ok(true)
    }

    /// Parse a reference key (`"origin"`, `"X Axis"`, `"Y Axis"`, `"Z Axis"`, or
    /// `"sketch:<sketch_id>:entity:<entity_id>"`) and replace the associative source of `entity`.
    ///
    /// # Examples
    /// ```
    /// use oblikovati_foundation::DocumentSketchId;
    /// use oblikovati_sketch::{DocumentSketches, SketchEntityId};
    /// let mut sketches = DocumentSketches::default();
    /// assert!(sketches.replace_geometry_projection_source_ref(DocumentSketchId(1), SketchEntityId(1), "Y Axis").is_err());
    /// ```
    pub fn replace_geometry_projection_source_ref(
        &mut self,
        id: DocumentSketchId,
        entity: SketchEntityId,
        source_ref: &str,
    ) -> Result<bool, SketchError> {
        let source = parse_projection_source_ref(source_ref)?;
        self.replace_geometry_projection_source(id, entity, source)
    }

    /// Append new associative `CutEdge` projection records while preserving all existing records.
    pub fn append_cut_edge_projections(
        &mut self,
        id: DocumentSketchId,
        added: Vec<(FeatureId, u32, SketchEntityId, Vec<SketchEntityId>)>,
    ) -> Result<(), SketchError> {
        let index = self.index(id)?;
        let mut next = self.sketches[index].geometry_projections.clone();
        for (feature, cut_idx, entity, points) in added {
            next.push(SketchGeometryProjection {
                entity,
                points,
                ground_constraint: None,
                source: SketchProjectionSource::CutEdge {
                    feature,
                    index: cut_idx,
                },
            });
        }
        self.set_geometry_projections(id, next)
    }

    /// Replace only `CutEdge` projection records while preserving all non-`CutEdge` projections.
    pub fn replace_cut_edge_projections(
        &mut self,
        id: DocumentSketchId,
        cut_edges: Vec<(FeatureId, u32, SketchEntityId, Vec<SketchEntityId>)>,
    ) -> Result<(), SketchError> {
        let index = self.index(id)?;
        let mut next: Vec<_> = self.sketches[index]
            .geometry_projections
            .iter()
            .filter(|p| !matches!(p.source, SketchProjectionSource::CutEdge { .. }))
            .cloned()
            .collect();
        next.extend(cut_edges.into_iter().map(cut_edge_projection));
        self.set_geometry_projections(id, next)
    }

    pub(super) fn restore_geometry_projections(
        &mut self,
        recipe: &PlacedSketchRecipe,
        version: u32,
    ) -> Result<(), SketchError> {
        if version < 19 && !recipe.geometry_projections.is_empty() {
            return Err(SketchError::Definition(format!(
                "sketch {:?} geometry projections in recipe version {version}: expected version 19",
                recipe.id
            )));
        }
        self.set_geometry_projections(recipe.id, recipe.geometry_projections.clone())
    }
}

fn cut_edge_projection(
    (feature, index, entity, points): (FeatureId, u32, SketchEntityId, Vec<SketchEntityId>),
) -> SketchGeometryProjection {
    SketchGeometryProjection {
        entity,
        points,
        ground_constraint: None,
        source: SketchProjectionSource::CutEdge { feature, index },
    }
}

fn parse_projection_source_ref(raw: &str) -> Result<SketchProjectionSource, SketchError> {
    let trimmed = raw.trim();
    if let Some(src) =
        parse_origin_projection_ref(trimmed).or_else(|| parse_sketch_entity_ref(trimmed))
    {
        return Ok(src);
    }
    Err(SketchError::Definition(format!(
        "replace projection source: unsupported reference {raw:?}; expected \"origin\", \"X Axis\", \"Y Axis\", \"Z Axis\", or \"sketch:<id>:entity:<id>\""
    )))
}

fn parse_origin_projection_ref(trimmed: &str) -> Option<SketchProjectionSource> {
    if trimmed.eq_ignore_ascii_case("origin") || trimmed.eq_ignore_ascii_case("Center Point") {
        return Some(SketchProjectionSource::OriginCenterPoint);
    }
    let axis = if trimmed.eq_ignore_ascii_case("X Axis") {
        WorkAxisReference::OriginX
    } else if trimmed.eq_ignore_ascii_case("Y Axis") {
        WorkAxisReference::OriginY
    } else if trimmed.eq_ignore_ascii_case("Z Axis") {
        WorkAxisReference::OriginZ
    } else {
        return None;
    };
    Some(SketchProjectionSource::OriginAxis(axis))
}

fn parse_sketch_entity_ref(trimmed: &str) -> Option<SketchProjectionSource> {
    let (sk_raw, ent_raw) = trimmed.strip_prefix("sketch:")?.split_once(":entity:")?;
    Some(SketchProjectionSource::SketchEntity {
        sketch: DocumentSketchId(sk_raw.parse().ok()?),
        entity: SketchEntityId(ent_raw.parse().ok()?),
    })
}

#[cfg(test)]
#[path = "geometry_projection_tests.rs"]
mod tests;
