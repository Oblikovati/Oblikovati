// SPDX-License-Identifier: GPL-2.0-only
//! Persistent associative `LocatorRegistry` and `LocatorEntry` definitions for
//! M49 P3 surfacing inspection locators (#4256).

use super::LocatorError;
use super::measurements::{
    CurveRadiusMeasurement, LocatorKind, MinMaxDistanceMeasurement, SectionSliceConfig,
    SurfaceSectionSlice, measure_curve_radius_at, measure_min_max_surface_distance,
    measure_point_to_point, measure_three_point_angle_deg, sample_surface_section_curves,
};
use crate::surfacing::align_rebuild::{
    SurfaceEdgeContinuityReport, measure_surface_edge_continuity,
};
use crate::surfacing::blend_curve::{
    CurveEnd, CurveJunctionContinuity, measure_curve_junction_continuity,
};
use crate::surfacing::curves::NurbsCurve3D;
use crate::surfacing::primary_surfaces::NurbsSurfacePatch;
use crate::surfacing::symmetry::SurfaceBoundaryEdge;
use crate::surfacing::tool_contract::{ClassAContinuityTolerances, ContinuityOrder};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// Associative definition of a persistent locator stored in `LocatorRegistry`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum LocatorDefinition {
    Distance {
        point_a: [f64; 3],
        point_b: [f64; 3],
    },
    Angle {
        point_a: [f64; 3],
        vertex: [f64; 3],
        point_b: [f64; 3],
    },
    Radius {
        curve_id: String,
        parameter: f64,
    },
    MinMaxDistance {
        surface_a_id: String,
        surface_b_id: String,
        nu: usize,
        nv: usize,
    },
    CurveContinuity {
        curve_a_id: String,
        end_a: CurveEnd,
        curve_b_id: String,
        end_b: CurveEnd,
        order: ContinuityOrder,
        tolerances: ClassAContinuityTolerances,
    },
    SurfaceContinuity {
        master_id: String,
        master_edge: SurfaceBoundaryEdge,
        slave_id: String,
        slave_edge: SurfaceBoundaryEdge,
        samples: usize,
        order: ContinuityOrder,
        tolerances: ClassAContinuityTolerances,
    },
    SectionCurvature {
        surface_id: String,
        config: SectionSliceConfig,
    },
}

impl LocatorDefinition {
    /// Return the corresponding `LocatorKind` discriminant.
    ///
    /// Example: `assert_eq!(def.kind(), LocatorKind::Distance);`
    pub fn kind(&self) -> LocatorKind {
        match self {
            Self::Distance { .. } => LocatorKind::Distance,
            Self::Angle { .. } => LocatorKind::Angle,
            Self::Radius { .. } => LocatorKind::Radius,
            Self::MinMaxDistance { .. } => LocatorKind::MinMaxDistance,
            Self::CurveContinuity { .. } => LocatorKind::CurveContinuity,
            Self::SurfaceContinuity { .. } => LocatorKind::SurfaceContinuity,
            Self::SectionCurvature { .. } => LocatorKind::SectionCurvature,
        }
    }
}

/// Evaluated result cached on a `LocatorEntry`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum LocatorValue {
    Distance(f64),
    AngleDeg(f64),
    Radius(CurveRadiusMeasurement),
    MinMaxDistance(MinMaxDistanceMeasurement),
    CurveContinuity {
        report: CurveJunctionContinuity,
        passes: bool,
    },
    SurfaceContinuity {
        report: SurfaceEdgeContinuityReport,
        passes: bool,
    },
    SectionCurvature(Vec<SurfaceSectionSlice>),
}

/// Borrowed geometry lookup table supplied when re-evaluating `LocatorRegistry` entries.
#[derive(Default)]
pub struct LocatorGeometryContext<'a> {
    pub curves: BTreeMap<&'a str, &'a NurbsCurve3D>,
    pub surfaces: BTreeMap<&'a str, &'a NurbsSurfacePatch>,
}

impl<'a> LocatorGeometryContext<'a> {
    /// Create an empty geometry context.
    ///
    /// Example: `let mut ctx = LocatorGeometryContext::new();`
    pub fn new() -> Self {
        Self::default()
    }

    /// Register a curve by identifier for locator evaluation.
    ///
    /// Example: `ctx.insert_curve("c1", &curve);`
    pub fn insert_curve(&mut self, id: &'a str, curve: &'a NurbsCurve3D) {
        self.curves.insert(id, curve);
    }

    /// Register a surface patch by identifier for locator evaluation.
    ///
    /// Example: `ctx.insert_surface("s1", &patch);`
    pub fn insert_surface(&mut self, id: &'a str, surface: &'a NurbsSurfacePatch) {
        self.surfaces.insert(id, surface);
    }
}

/// A persistent 3D inspection locator entry tracked by `LocatorRegistry`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LocatorEntry {
    pub id: String,
    pub name: String,
    pub kind: LocatorKind,
    pub visible: bool,
    pub definition: LocatorDefinition,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_value: Option<LocatorValue>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_error: Option<String>,
}

/// Persistent registry managing surfacing locators (add, remove, visibility, re-evaluation).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LocatorRegistry {
    next_id: u64,
    entries: Vec<LocatorEntry>,
}

impl LocatorRegistry {
    /// Construct an empty `LocatorRegistry`.
    ///
    /// Example: `let mut reg = LocatorRegistry::new();`
    pub fn new() -> Self {
        Self {
            next_id: 1,
            entries: Vec::new(),
        }
    }

    /// Add a new persistent locator and return its assigned unique identifier.
    ///
    /// Example: `let id = reg.add("Gap", LocatorDefinition::Distance { point_a: [0.0; 3], point_b: [1.0, 0.0, 0.0] });`
    pub fn add(&mut self, name: impl Into<String>, definition: LocatorDefinition) -> String {
        let id = format!("loc-{}", self.next_id);
        self.next_id += 1;
        let kind = definition.kind();
        self.entries.push(LocatorEntry {
            id: id.clone(),
            name: name.into(),
            kind,
            visible: true,
            definition,
            last_value: None,
            last_error: None,
        });
        id
    }

    /// Remove a locator by `id`, returning the removed entry if it existed.
    ///
    /// Example: `let removed = reg.remove(&id);`
    pub fn remove(&mut self, id: &str) -> Option<LocatorEntry> {
        let idx = self.entries.iter().position(|e| e.id == id)?;
        Some(self.entries.remove(idx))
    }

    /// Look up a locator entry by `id`.
    ///
    /// Example: `let entry = reg.get(&id);`
    pub fn get(&self, id: &str) -> Option<&LocatorEntry> {
        self.entries.iter().find(|e| e.id == id)
    }

    /// Look up a mutable locator entry by `id` for associative updates.
    ///
    /// Example: `if let Some(entry) = reg.get_mut(&id) { ... }`
    pub fn get_mut(&mut self, id: &str) -> Option<&mut LocatorEntry> {
        self.entries.iter_mut().find(|e| e.id == id)
    }

    /// Return all registered locator entries in insertion order.
    ///
    /// Example: `let all = reg.entries();`
    pub fn entries(&self) -> &[LocatorEntry] {
        &self.entries
    }

    /// Toggle visibility of the locator with `id`, returning the new visibility state.
    ///
    /// Example: `let now_visible = reg.toggle_visibility(&id)?;`
    pub fn toggle_visibility(&mut self, id: &str) -> Result<bool, LocatorError> {
        let entry = self
            .entries
            .iter_mut()
            .find(|e| e.id == id)
            .ok_or_else(|| LocatorError::NotFound(id.into()))?;
        entry.visible = !entry.visible;
        Ok(entry.visible)
    }

    /// Explicitly set visibility of the locator with `id`.
    ///
    /// Example: `reg.set_visibility(&id, false)?;`
    pub fn set_visibility(&mut self, id: &str, visible: bool) -> Result<(), LocatorError> {
        let entry = self
            .entries
            .iter_mut()
            .find(|e| e.id == id)
            .ok_or_else(|| LocatorError::NotFound(id.into()))?;
        entry.visible = visible;
        Ok(())
    }

    /// Re-evaluate every registered locator against `ctx`, updating `last_value` and `last_error`.
    /// Returns the number of locators that evaluated successfully.
    ///
    /// Example: `let ok_count = reg.reevaluate_all(&ctx);`
    pub fn reevaluate_all(&mut self, ctx: &LocatorGeometryContext<'_>) -> usize {
        let mut ok_count = 0usize;
        for entry in &mut self.entries {
            match evaluate_definition(&entry.definition, ctx) {
                Ok(val) => {
                    entry.last_value = Some(val);
                    entry.last_error = None;
                    ok_count += 1;
                }
                Err(err) => {
                    entry.last_error = Some(err.to_string());
                }
            }
        }
        ok_count
    }
}

fn evaluate_definition(
    def: &LocatorDefinition,
    ctx: &LocatorGeometryContext<'_>,
) -> Result<LocatorValue, LocatorError> {
    match def {
        LocatorDefinition::Distance { point_a, point_b } => Ok(LocatorValue::Distance(
            measure_point_to_point(*point_a, *point_b)?,
        )),
        LocatorDefinition::Angle {
            point_a,
            vertex,
            point_b,
        } => Ok(LocatorValue::AngleDeg(measure_three_point_angle_deg(
            *point_a, *vertex, *point_b,
        )?)),
        LocatorDefinition::Radius {
            curve_id,
            parameter,
        } => {
            let curve = lookup_curve(ctx, curve_id)?;
            Ok(LocatorValue::Radius(measure_curve_radius_at(
                curve, *parameter,
            )?))
        }
        LocatorDefinition::MinMaxDistance {
            surface_a_id,
            surface_b_id,
            nu,
            nv,
        } => {
            let a = lookup_surface(ctx, surface_a_id)?;
            let b = lookup_surface(ctx, surface_b_id)?;
            Ok(LocatorValue::MinMaxDistance(
                measure_min_max_surface_distance(a, b, *nu, *nv)?,
            ))
        }
        LocatorDefinition::CurveContinuity {
            curve_a_id,
            end_a,
            curve_b_id,
            end_b,
            order,
            tolerances,
        } => {
            let ca = lookup_curve(ctx, curve_a_id)?;
            let cb = lookup_curve(ctx, curve_b_id)?;
            let report = measure_curve_junction_continuity(ca, *end_a, cb, *end_b);
            let passes = report.satisfies(*order, *tolerances);
            Ok(LocatorValue::CurveContinuity { report, passes })
        }
        LocatorDefinition::SurfaceContinuity {
            master_id,
            master_edge,
            slave_id,
            slave_edge,
            samples,
            order,
            tolerances,
        } => {
            let m = lookup_surface(ctx, master_id)?;
            let s = lookup_surface(ctx, slave_id)?;
            let report = measure_surface_edge_continuity(m, *master_edge, s, *slave_edge, *samples)
                .map_err(LocatorError::EvaluationFailed)?;
            let passes = report.meets(*order, *tolerances);
            Ok(LocatorValue::SurfaceContinuity { report, passes })
        }
        LocatorDefinition::SectionCurvature { surface_id, config } => {
            let surf = lookup_surface(ctx, surface_id)?;
            Ok(LocatorValue::SectionCurvature(
                sample_surface_section_curves(surf, config)?,
            ))
        }
    }
}

fn lookup_curve<'a>(
    ctx: &LocatorGeometryContext<'a>,
    id: &str,
) -> Result<&'a NurbsCurve3D, LocatorError> {
    ctx.curves
        .get(id)
        .copied()
        .ok_or_else(|| LocatorError::MissingGeometry(format!("curve '{id}' not found")))
}

fn lookup_surface<'a>(
    ctx: &LocatorGeometryContext<'a>,
    id: &str,
) -> Result<&'a NurbsSurfacePatch, LocatorError> {
    ctx.surfaces
        .get(id)
        .copied()
        .ok_or_else(|| LocatorError::MissingGeometry(format!("surface '{id}' not found")))
}
