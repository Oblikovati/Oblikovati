// SPDX-License-Identifier: GPL-2.0-only
//! Spatial `Sketch3D`, Martensite 3D curve evaluation, and `DocumentSketches` container + `.opd` codec.

use crate::model2d::{Sketch2D, SketchPlane};
use martensite_tkmath::gp::Point3;
use oblikovati_foundation::{
    DomainError, ParameterId, RawPackageSections, RecipeIdAllocator, SketchEntityId, SketchId, Vec3,
};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// Spatial 3D sketch geometry entity.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum SketchEntity3D {
    Point3D {
        at: Vec3,
    },
    Line3D {
        start: Vec3,
        end: Vec3,
    },
    Spline3D {
        control_points: Vec<Vec3>,
        closed: bool,
    },
    SurfaceCurve3D {
        face_ref: String,
        samples: Vec<Vec3>,
    },
    IncludedEdge {
        edge_ref: String,
        samples: Vec<Vec3>,
    },
}

/// Evaluated 3D curve path ready for Sweep, Loft, and Surfacing consumers.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct SolvedSketchCurve {
    pub entity_id: SketchEntityId,
    pub points: Vec<Vec3>,
    pub length_cm: f64,
}

/// Spatial 3D sketch owned by `DocumentSketches`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Sketch3D {
    id: SketchId,
    name: String,
    allocator: RecipeIdAllocator,
    entities: BTreeMap<SketchEntityId, SketchEntity3D>,
}

impl Sketch3D {
    pub fn new(id: SketchId, name: impl Into<String>) -> Self {
        Self {
            id,
            name: name.into(),
            allocator: RecipeIdAllocator::new(),
            entities: BTreeMap::new(),
        }
    }

    pub const fn id(&self) -> SketchId {
        self.id
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn entities(&self) -> &BTreeMap<SketchEntityId, SketchEntity3D> {
        &self.entities
    }

    pub fn add_entity(&mut self, entity: SketchEntity3D) -> Result<SketchEntityId, DomainError> {
        let id = SketchEntityId::try_new(self.allocator.allocate())?;
        self.entities.insert(id, entity);
        Ok(id)
    }

    /// Evaluate 3D curve paths using Martensite 3D geometry distances.
    pub fn evaluate_curves(&self) -> Vec<SolvedSketchCurve> {
        self.entities
            .iter()
            .filter_map(|(&entity_id, entity)| {
                let points = match entity {
                    SketchEntity3D::Line3D { start, end } => vec![*start, *end],
                    SketchEntity3D::Spline3D { control_points, .. } => control_points.clone(),
                    SketchEntity3D::SurfaceCurve3D { samples, .. }
                    | SketchEntity3D::IncludedEdge { samples, .. } => samples.clone(),
                    SketchEntity3D::Point3D { .. } => return None,
                };
                if points.len() < 2 {
                    return None;
                }
                let mut length_cm = 0.0;
                for win in points.windows(2) {
                    let a = Point3::new(win[0].x, win[0].y, win[0].z);
                    let b = Point3::new(win[1].x, win[1].y, win[1].z);
                    length_cm += a.distance(&b);
                }
                Some(SolvedSketchCurve {
                    entity_id,
                    points,
                    length_cm,
                })
            })
            .collect()
    }
}

/// Encapsulated container of all 2D and 3D sketches inside a Part or Assembly document,
/// owning its private `.opd` section codec.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct DocumentSketches {
    allocator: RecipeIdAllocator,
    sketches_2d: BTreeMap<SketchId, Sketch2D>,
    sketches_3d: BTreeMap<SketchId, Sketch3D>,
}

impl DocumentSketches {
    pub fn new() -> Self {
        Self {
            allocator: RecipeIdAllocator::new(),
            sketches_2d: BTreeMap::new(),
            sketches_3d: BTreeMap::new(),
        }
    }

    pub fn create_2d(
        &mut self,
        name: Option<String>,
        plane: SketchPlane,
    ) -> Result<SketchId, DomainError> {
        let raw_id = self.allocator.allocate();
        let id = SketchId::try_new(raw_id)?;
        let label = name.unwrap_or_else(|| format!("Sketch{raw_id}"));
        self.sketches_2d.insert(id, Sketch2D::new(id, label, plane));
        Ok(id)
    }

    pub fn create_3d(&mut self, name: Option<String>) -> Result<SketchId, DomainError> {
        let raw_id = self.allocator.allocate();
        let id = SketchId::try_new(raw_id)?;
        let label = name.unwrap_or_else(|| format!("3D Sketch{raw_id}"));
        self.sketches_3d.insert(id, Sketch3D::new(id, label));
        Ok(id)
    }

    pub fn get_2d(&self, id: SketchId) -> Option<&Sketch2D> {
        self.sketches_2d.get(&id)
    }

    pub fn get_2d_mut(&mut self, id: SketchId) -> Option<&mut Sketch2D> {
        self.sketches_2d.get_mut(&id)
    }

    pub fn get_3d(&self, id: SketchId) -> Option<&Sketch3D> {
        self.sketches_3d.get(&id)
    }

    pub fn get_3d_mut(&mut self, id: SketchId) -> Option<&mut Sketch3D> {
        self.sketches_3d.get_mut(&id)
    }

    pub fn list_2d(&self) -> impl Iterator<Item = &Sketch2D> {
        self.sketches_2d.values()
    }

    pub fn list_3d(&self) -> impl Iterator<Item = &Sketch3D> {
        self.sketches_3d.values()
    }

    /// Mark any sketch referencing one of `changed` parameters as dirty and return its `SketchId`.
    pub fn invalidate_for_parameters(&mut self, changed: &[ParameterId]) -> Vec<SketchId> {
        let mut dirty_ids = Vec::new();
        for (&id, sk) in &mut self.sketches_2d {
            let hits = sk
                .constraints()
                .values()
                .any(|c| c.parameter_id.is_some_and(|pid| changed.contains(&pid)));
            if hits {
                sk.mark_dirty();
                dirty_ids.push(id);
            }
        }
        dirty_ids
    }

    /// Private `.opd` section encoder owned by `oblikovati-sketch`.
    pub fn encode_section(&self, raw: &mut RawPackageSections) -> Result<(), DomainError> {
        let yaml = serde_yaml_ng::to_string(self)
            .map_err(|e| DomainError::codec("sketches", format!("YAML encode failed: {e}")))?;
        raw.sections.insert("sketches".into(), yaml);
        Ok(())
    }

    /// Private `.opd` section decoder owned by `oblikovati-sketch`.
    pub fn decode_section(raw: &RawPackageSections) -> Result<Self, DomainError> {
        let Some(yaml) = raw.sections.get("sketches") else {
            return Ok(Self::new());
        };
        serde_yaml_ng::from_str(yaml)
            .map_err(|e| DomainError::codec("sketches", format!("YAML decode failed: {e}")))
    }
}
