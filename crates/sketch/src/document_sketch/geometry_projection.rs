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
        if let Some(cid) = sketch.geometry_projections.remove(pos).ground_constraint {
            let _ = sketch.geometry.remove_geometric_constraint(cid);
        }
        sketch.evaluation = None;
        Ok(true)
    }

    /// Replace the associative source reference of an existing projected 2D entity.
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
        let projs = sketch.geometry_projections.iter_mut();
        let Some(proj) = projs.into_iter().find(|p| p.entity == entity) else {
            return Ok(false);
        };
        if proj.source != source {
            proj.source = source;
            sketch.evaluation = None;
        }
        Ok(true)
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

#[cfg(test)]
#[path = "geometry_projection_tests.rs"]
mod tests;
