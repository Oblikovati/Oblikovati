// SPDX-License-Identifier: GPL-2.0-only
//! Part feature & datum recipes (`PartFeatureKind`, `PartFeatureRecipe`, `PartFeatureGraph`)
//! restoring ubiquitous domain language while decoding legacy `.opd` `workGeometry` keys.

use oblikovati_foundation::{
    BodyKey, DomainError, EdgeKey, FaceKey, FeatureId, ParameterId, RecipeIdAllocator, SketchId,
    Vec3,
};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

/// Boolean combination mode for solid features.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
pub enum BooleanOp {
    #[default]
    NewSolid,
    Join,
    Cut,
    Intersect,
    Surface,
}

/// All 7 supported datum work plane constructors (Work Plane Uniformity, T07 #4270).
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
pub enum WorkPlaneKind {
    #[default]
    Offset,
    ParallelThroughPoint,
    ThroughThreePoints,
    LineThroughPoint,
    NormalToAxis,
    AtAngleAboutAxis,
    ThroughTwoAxes,
}

/// Exhaustive discriminant over every Part modeling feature and Datum constructor.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd, Serialize, Deserialize)]
pub enum PartFeatureKind {
    Extrude,
    Revolve,
    Sweep,
    Loft,
    Fillet,
    Chamfer,
    Hole,
    Shell,
    MoveBody,
    DeleteBody,
    RectangularPattern,
    CircularPattern,
    Mirror,
    WorkPlane,
    WorkAxis,
    WorkPoint,
}

impl PartFeatureKind {
    pub const ALL: &'static [Self] = &[
        Self::Extrude,
        Self::Revolve,
        Self::Sweep,
        Self::Loft,
        Self::Fillet,
        Self::Chamfer,
        Self::Hole,
        Self::Shell,
        Self::MoveBody,
        Self::DeleteBody,
        Self::RectangularPattern,
        Self::CircularPattern,
        Self::Mirror,
        Self::WorkPlane,
        Self::WorkAxis,
        Self::WorkPoint,
    ];
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ExtrudeRecipe {
    pub sketch_id: Option<SketchId>,
    pub profile_index: usize,
    pub distance_cm: f64,
    pub taper_deg: f64,
    pub symmetric: bool,
    pub operation: BooleanOp,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct RevolveRecipe {
    pub sketch_id: Option<SketchId>,
    pub profile_index: usize,
    pub axis_ref: String,
    pub angle_deg: f64,
    pub radius_cm: f64,
    pub height_cm: f64,
    pub operation: BooleanOp,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct SweepRecipe {
    pub profile_sketch_id: Option<SketchId>,
    pub path_sketch_id: Option<SketchId>,
    pub length_cm: f64,
    pub section_radius_cm: f64,
    pub twist_deg: f64,
    pub taper_deg: f64,
    pub operation: BooleanOp,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct LoftRecipe {
    pub section_sketch_ids: Vec<SketchId>,
    pub centerline_sketch_id: Option<SketchId>,
    pub width_cm: f64,
    pub depth_cm: f64,
    pub height_cm: f64,
    pub closed_solid: bool,
    pub operation: BooleanOp,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct FilletRecipe {
    pub target_body: Option<BodyKey>,
    pub edges: Vec<EdgeKey>,
    pub radius_cm: f64,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ChamferRecipe {
    pub target_body: Option<BodyKey>,
    pub edges: Vec<EdgeKey>,
    pub distance_cm: f64,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct HoleRecipe {
    pub target_body: Option<BodyKey>,
    pub center: Vec3,
    pub diameter_cm: f64,
    pub depth_cm: f64,
    pub through_all: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ShellRecipe {
    pub target_body: Option<BodyKey>,
    pub removed_faces: Vec<FaceKey>,
    pub thickness_cm: f64,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct MoveBodyRecipe {
    pub target_body: Option<BodyKey>,
    pub translation: Vec3,
    pub rotation_deg: Vec3,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct DeleteBodyRecipe {
    pub target_body: BodyKey,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct PatternRecipe {
    pub source_features: Vec<FeatureId>,
    pub count_primary: u32,
    pub spacing_primary_cm: f64,
    pub count_secondary: u32,
    pub spacing_secondary_cm: f64,
    pub angle_deg: f64,
    pub mirror_plane_ref: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct WorkPlaneRecipe {
    pub kind: WorkPlaneKind,
    pub base_ref: String,
    pub offset_cm: f64,
    pub angle_deg: f64,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct WorkAxisRecipe {
    pub start: Vec3,
    pub end: Vec3,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct WorkPointRecipe {
    pub position: Vec3,
    pub reference: Option<String>,
}

/// Typed feature payload stored in `PartFeatureRecipe`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum PartFeaturePayload {
    Extrude(ExtrudeRecipe),
    Revolve(RevolveRecipe),
    Sweep(SweepRecipe),
    Loft(LoftRecipe),
    Fillet(FilletRecipe),
    Chamfer(ChamferRecipe),
    Hole(HoleRecipe),
    Shell(ShellRecipe),
    MoveBody(MoveBodyRecipe),
    DeleteBody(DeleteBodyRecipe),
    RectangularPattern(PatternRecipe),
    CircularPattern(PatternRecipe),
    Mirror(PatternRecipe),
    WorkPlane(WorkPlaneRecipe),
    WorkAxis(WorkAxisRecipe),
    WorkPoint(WorkPointRecipe),
}

impl PartFeaturePayload {
    pub const fn kind(&self) -> PartFeatureKind {
        match self {
            Self::Extrude(_) => PartFeatureKind::Extrude,
            Self::Revolve(_) => PartFeatureKind::Revolve,
            Self::Sweep(_) => PartFeatureKind::Sweep,
            Self::Loft(_) => PartFeatureKind::Loft,
            Self::Fillet(_) => PartFeatureKind::Fillet,
            Self::Chamfer(_) => PartFeatureKind::Chamfer,
            Self::Hole(_) => PartFeatureKind::Hole,
            Self::Shell(_) => PartFeatureKind::Shell,
            Self::MoveBody(_) => PartFeatureKind::MoveBody,
            Self::DeleteBody(_) => PartFeatureKind::DeleteBody,
            Self::RectangularPattern(_) => PartFeatureKind::RectangularPattern,
            Self::CircularPattern(_) => PartFeatureKind::CircularPattern,
            Self::Mirror(_) => PartFeatureKind::Mirror,
            Self::WorkPlane(_) => PartFeatureKind::WorkPlane,
            Self::WorkAxis(_) => PartFeatureKind::WorkAxis,
            Self::WorkPoint(_) => PartFeatureKind::WorkPoint,
        }
    }
}

/// Ordered feature recipe owned by `PartFeatureGraph`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct PartFeatureRecipe {
    pub id: FeatureId,
    pub name: String,
    pub suppressed: bool,
    pub parameter_reads: BTreeSet<ParameterId>,
    pub payload: PartFeaturePayload,
}

impl PartFeatureRecipe {
    pub const fn kind(&self) -> PartFeatureKind {
        self.payload.kind()
    }
}

/// Ordered feature dependency graph replacing the legacy `work_geometry` / `delete_datum` names.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct PartFeatureGraph {
    allocator: RecipeIdAllocator,
    order: Vec<FeatureId>,
    features: BTreeMap<FeatureId, PartFeatureRecipe>,
    end_of_part: Option<usize>,
    earliest_dirty_index: Option<usize>,
}

impl PartFeatureGraph {
    pub fn new() -> Self {
        Self {
            allocator: RecipeIdAllocator::new(),
            order: Vec::new(),
            features: BTreeMap::new(),
            end_of_part: None,
            earliest_dirty_index: None,
        }
    }

    pub fn add_feature(
        &mut self,
        name: Option<String>,
        payload: PartFeaturePayload,
        parameter_reads: BTreeSet<ParameterId>,
    ) -> Result<FeatureId, DomainError> {
        let raw = self.allocator.allocate();
        let id = FeatureId::try_new(raw)?;
        let label = name.unwrap_or_else(|| format!("{:?}{raw}", payload.kind()));
        let idx = self.order.len();
        self.order.push(id);
        self.features.insert(
            id,
            PartFeatureRecipe {
                id,
                name: label,
                suppressed: false,
                parameter_reads,
                payload,
            },
        );
        self.mark_dirty_from(idx);
        Ok(id)
    }

    pub fn get(&self, id: FeatureId) -> Option<&PartFeatureRecipe> {
        self.features.get(&id)
    }

    pub fn ordered(&self) -> Vec<&PartFeatureRecipe> {
        let limit = self
            .end_of_part
            .unwrap_or(self.order.len())
            .min(self.order.len());
        self.order[..limit]
            .iter()
            .filter_map(|id| self.features.get(id))
            .collect()
    }

    pub fn len(&self) -> usize {
        self.order.len()
    }

    pub fn is_empty(&self) -> bool {
        self.order.is_empty()
    }

    pub fn edit_feature(
        &mut self,
        id: FeatureId,
        payload: PartFeaturePayload,
    ) -> Result<(), DomainError> {
        let idx = self.index_of(id)?;
        let feat = self
            .features
            .get_mut(&id)
            .ok_or_else(|| DomainError::NotFound {
                kind: "Feature",
                key: id.to_string(),
            })?;
        feat.payload = payload;
        self.mark_dirty_from(idx);
        Ok(())
    }

    pub fn set_suppressed(&mut self, id: FeatureId, suppressed: bool) -> Result<(), DomainError> {
        let idx = self.index_of(id)?;
        let feat = self
            .features
            .get_mut(&id)
            .ok_or_else(|| DomainError::NotFound {
                kind: "Feature",
                key: id.to_string(),
            })?;
        feat.suppressed = suppressed;
        self.mark_dirty_from(idx);
        Ok(())
    }

    /// Delete a feature by ID (restoring Ubiquitous Language `delete_feature`, retiring `delete_datum`).
    pub fn delete_feature(&mut self, id: FeatureId) -> Result<PartFeatureRecipe, DomainError> {
        let idx = self.index_of(id)?;
        self.order.remove(idx);
        let removed = self
            .features
            .remove(&id)
            .ok_or_else(|| DomainError::NotFound {
                kind: "Feature",
                key: id.to_string(),
            })?;
        self.allocator.retire(id.raw());
        self.mark_dirty_from(idx);
        Ok(removed)
    }

    pub fn earliest_dirty_index(&self) -> Option<usize> {
        self.earliest_dirty_index
    }

    pub fn clear_dirty(&mut self) {
        self.earliest_dirty_index = None;
    }

    pub fn invalidate_for_parameters(&mut self, changed: &[ParameterId]) -> Option<FeatureId> {
        let found = self.order.iter().enumerate().find_map(|(idx, id)| {
            let feat = self.features.get(id)?;
            feat.parameter_reads
                .iter()
                .any(|p| changed.contains(p))
                .then_some((idx, *id))
        });
        if let Some((idx, id)) = found {
            self.mark_dirty_from(idx);
            return Some(id);
        }
        None
    }

    pub fn mark_dirty_from(&mut self, index: usize) {
        self.earliest_dirty_index = Some(
            self.earliest_dirty_index
                .map_or(index, |prev| prev.min(index)),
        );
    }

    fn index_of(&self, id: FeatureId) -> Result<usize, DomainError> {
        self.order
            .iter()
            .position(|item| *item == id)
            .ok_or_else(|| DomainError::NotFound {
                kind: "Feature",
                key: id.to_string(),
            })
    }
}
