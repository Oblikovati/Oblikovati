// SPDX-License-Identifier: GPL-2.0-only
//! Typed `PartFeatureRecipe` and `PartFeatureProgramRecipe` replacing legacy `WorkPlaneProgramRecipe`.

use super::kind::{BooleanOp, ExtendedFeatureKind, PartFeatureKind, ScalarExpr};
use oblikovati_foundation::{FeatureId, ParameterId, ReferenceKey, SketchId};
use serde::{Deserialize, Serialize};

/// Typed authored recipe for one Part feature or datum constructor.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", content = "data")]
pub enum PartFeatureRecipe {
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
    Combine(CombineRecipe),
    Draft(DraftRecipe),
    Split(SplitRecipe),
    ThickenOffset(ThickenOffsetRecipe),
    Mirror(MirrorRecipe),
    RectangularPattern(RectangularPatternRecipe),
    CircularPattern(CircularPatternRecipe),
    WorkPlane(WorkPlaneRecipe),
    WorkAxis(WorkAxisRecipe),
    WorkPoint(WorkPointRecipe),
    Extended(ExtendedFeatureRecipe),
}

impl PartFeatureRecipe {
    /// Classify this authored recipe into its canonical [`PartFeatureKind`].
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
            Self::Combine(_) => PartFeatureKind::Combine,
            Self::Draft(_) => PartFeatureKind::Draft,
            Self::Split(_) => PartFeatureKind::Split,
            Self::ThickenOffset(_) => PartFeatureKind::ThickenOffset,
            Self::Mirror(_) => PartFeatureKind::Mirror,
            Self::RectangularPattern(_) => PartFeatureKind::RectangularPattern,
            Self::CircularPattern(_) => PartFeatureKind::CircularPattern,
            Self::WorkPlane(_) => PartFeatureKind::WorkPlane,
            Self::WorkAxis(_) => PartFeatureKind::WorkAxis,
            Self::WorkPoint(_) => PartFeatureKind::WorkPoint,
            Self::Extended(ext) => PartFeatureKind::Extended(ext.kind),
        }
    }

    /// Construct a [`PartFeatureRecipe::Revolve`].
    pub fn revolve(
        sketch_id: SketchId,
        axis_origin: [f64; 3],
        axis_direction: [f64; 3],
        angle_rad: ScalarExpr,
        operation: BooleanOp,
        target_body: Option<FeatureId>,
    ) -> Self {
        Self::Revolve(RevolveRecipe {
            sketch_id,
            axis_origin,
            axis_direction,
            angle_rad,
            operation,
            target_body,
        })
    }

    /// Construct a [`PartFeatureRecipe::Sweep`].
    pub fn sweep(
        profile_sketch_id: SketchId,
        path_points: Vec<[f64; 3]>,
        operation: BooleanOp,
        target_body: Option<FeatureId>,
    ) -> Self {
        Self::Sweep(SweepRecipe {
            profile_sketch_id,
            path_points,
            operation,
            target_body,
        })
    }

    /// Construct a [`PartFeatureRecipe::Loft`].
    pub fn loft(
        section_sketches: Vec<SketchId>,
        solid: bool,
        ruled: bool,
        operation: BooleanOp,
        target_body: Option<FeatureId>,
    ) -> Self {
        Self::Loft(LoftRecipe {
            section_sketches,
            solid,
            ruled,
            operation,
            target_body,
        })
    }

    /// Construct a [`PartFeatureRecipe::MoveBody`].
    pub fn move_body(
        target_body: FeatureId,
        translation: [ScalarExpr; 3],
        rotation_axis: Option<([f64; 3], [f64; 3], ScalarExpr)>,
    ) -> Self {
        Self::MoveBody(MoveBodyRecipe {
            target_body,
            translation,
            rotation_axis,
        })
    }

    /// Construct a [`PartFeatureRecipe::DeleteBody`].
    pub fn delete_body(target_body: FeatureId) -> Self {
        Self::DeleteBody(DeleteBodyRecipe { target_body })
    }

    /// Construct a [`PartFeatureRecipe::Combine`].
    pub fn combine(
        base_body: FeatureId,
        tool_bodies: Vec<FeatureId>,
        operation: BooleanOp,
        keep_tools: bool,
    ) -> Self {
        Self::Combine(CombineRecipe {
            base_body,
            tool_bodies,
            operation,
            keep_tools,
        })
    }

    /// Construct a [`PartFeatureRecipe::Draft`].
    pub fn draft(target_body: FeatureId, pull_direction: [f64; 3], angle_rad: ScalarExpr) -> Self {
        Self::Draft(DraftRecipe {
            target_body,
            pull_direction,
            angle_rad,
        })
    }

    /// Construct a [`PartFeatureRecipe::Split`].
    pub fn split(
        target_body: FeatureId,
        plane_origin: [f64; 3],
        plane_normal: [f64; 3],
        keep_negative_side: bool,
    ) -> Self {
        Self::Split(SplitRecipe {
            target_body,
            plane_origin,
            plane_normal,
            keep_negative_side,
        })
    }

    /// Construct a [`PartFeatureRecipe::ThickenOffset`].
    pub fn thicken_offset(target_body: FeatureId, thickness: ScalarExpr) -> Self {
        Self::ThickenOffset(ThickenOffsetRecipe {
            target_body,
            thickness,
        })
    }

    /// Construct a [`PartFeatureRecipe::Mirror`].
    pub fn mirror(
        target_body: FeatureId,
        plane_origin: [f64; 3],
        plane_normal: [f64; 3],
        join_result: bool,
    ) -> Self {
        Self::Mirror(MirrorRecipe {
            target_body,
            plane_origin,
            plane_normal,
            join_result,
        })
    }

    /// Construct a [`PartFeatureRecipe::RectangularPattern`].
    #[allow(clippy::too_many_arguments)]
    pub fn rectangular_pattern(
        target_body: FeatureId,
        direction_1: [f64; 3],
        count_1: u32,
        spacing_1: ScalarExpr,
        direction_2: [f64; 3],
        count_2: u32,
        spacing_2: ScalarExpr,
        join_result: bool,
    ) -> Self {
        Self::RectangularPattern(RectangularPatternRecipe {
            target_body,
            direction_1,
            count_1,
            spacing_1,
            direction_2,
            count_2,
            spacing_2,
            join_result,
        })
    }

    /// Construct a [`PartFeatureRecipe::CircularPattern`].
    pub fn circular_pattern(
        target_body: FeatureId,
        axis_origin: [f64; 3],
        axis_direction: [f64; 3],
        count: u32,
        total_angle_rad: ScalarExpr,
        join_result: bool,
    ) -> Self {
        Self::CircularPattern(CircularPatternRecipe {
            target_body,
            axis_origin,
            axis_direction,
            count,
            total_angle_rad,
            join_result,
        })
    }
}

/// Authored planar-profile extrusion along sketch normal (optional symmetric, taper, boolean).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ExtrudeRecipe {
    pub sketch_id: SketchId,
    pub distance: ScalarExpr,
    pub symmetric: bool,
    pub taper_angle_rad: Option<ScalarExpr>,
    pub operation: BooleanOp,
    pub target_body: Option<FeatureId>,
}

/// Authored planar-profile revolution around a 3D axis line.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct RevolveRecipe {
    pub sketch_id: SketchId,
    pub axis_origin: [f64; 3],
    pub axis_direction: [f64; 3],
    pub angle_rad: ScalarExpr,
    pub operation: BooleanOp,
    pub target_body: Option<FeatureId>,
}

/// Authored profile sweep along a 3D spine path from a second sketch or explicit points.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct SweepRecipe {
    pub profile_sketch_id: SketchId,
    pub path_points: Vec<[f64; 3]>,
    pub operation: BooleanOp,
    pub target_body: Option<FeatureId>,
}

/// Authored multi-section loft across ordered sketch profiles.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct LoftRecipe {
    pub section_sketches: Vec<SketchId>,
    pub solid: bool,
    pub ruled: bool,
    pub operation: BooleanOp,
    pub target_body: Option<FeatureId>,
}

/// Authored constant-radius edge fillet referencing semantic edge keys or all edges.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct FilletRecipe {
    pub target_body: FeatureId,
    pub edge_keys: Vec<ReferenceKey>,
    pub radius: ScalarExpr,
}

/// Authored equal-distance edge chamfer referencing semantic edge keys or all edges.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ChamferRecipe {
    pub target_body: FeatureId,
    pub edge_keys: Vec<ReferenceKey>,
    pub distance: ScalarExpr,
}

/// Authored cylindrical bore (plain, counterbore, or countersink) cut into a target body.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct HoleRecipe {
    pub target_body: FeatureId,
    pub face_key: Option<ReferenceKey>,
    pub center: [f64; 3],
    pub direction: [f64; 3],
    pub diameter: ScalarExpr,
    pub depth: ScalarExpr,
    pub counterbore_diameter: Option<ScalarExpr>,
    pub counterbore_depth: Option<ScalarExpr>,
}

/// Authored hollowing shell removing selected faces with uniform wall thickness.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ShellRecipe {
    pub target_body: FeatureId,
    pub removed_face_keys: Vec<ReferenceKey>,
    pub thickness: ScalarExpr,
}

/// Authored rigid translation + axis-angle rotation applied to one body.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct MoveBodyRecipe {
    pub target_body: FeatureId,
    pub translation: [ScalarExpr; 3],
    pub rotation_axis: Option<([f64; 3], [f64; 3], ScalarExpr)>,
}

/// Authored deletion of an existing live solid body by producer feature ID.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct DeleteBodyRecipe {
    pub target_body: FeatureId,
}

/// Authored multi-body solid Boolean (`Join`, `Cut`, or `Intersect`).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct CombineRecipe {
    pub base_body: FeatureId,
    pub tool_bodies: Vec<FeatureId>,
    pub operation: BooleanOp,
    pub keep_tools: bool,
}

/// Authored planar face draft around a pull direction and neutral plane.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct DraftRecipe {
    pub target_body: FeatureId,
    pub pull_direction: [f64; 3],
    pub angle_rad: ScalarExpr,
}

/// Authored solid split cutting away the positive half-space of a plane.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct SplitRecipe {
    pub target_body: FeatureId,
    pub plane_origin: [f64; 3],
    pub plane_normal: [f64; 3],
    pub keep_negative_side: bool,
}

/// Authored uniform thicken/offset scaling or solid shell thickening.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ThickenOffsetRecipe {
    pub target_body: FeatureId,
    pub thickness: ScalarExpr,
}

/// Authored mirror reflection of a body across an explicit or datum plane.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct MirrorRecipe {
    pub target_body: FeatureId,
    pub plane_origin: [f64; 3],
    pub plane_normal: [f64; 3],
    pub join_result: bool,
}

/// Authored rectangular grid pattern of a solid body.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct RectangularPatternRecipe {
    pub target_body: FeatureId,
    pub direction_1: [f64; 3],
    pub count_1: u32,
    pub spacing_1: ScalarExpr,
    pub direction_2: [f64; 3],
    pub count_2: u32,
    pub spacing_2: ScalarExpr,
    pub join_result: bool,
}

/// Authored circular pattern of a solid body around a 3D axis.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct CircularPatternRecipe {
    pub target_body: FeatureId,
    pub axis_origin: [f64; 3],
    pub axis_direction: [f64; 3],
    pub count: u32,
    pub total_angle_rad: ScalarExpr,
    pub join_result: bool,
}

/// Authored work plane constructors covering all 7 Part plane definitions.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "planeKind")]
pub enum WorkPlaneRecipe {
    Fixed {
        origin: [f64; 3],
        x_axis: [f64; 3],
        y_axis: [f64; 3],
    },
    Offset {
        base_plane: Option<FeatureId>,
        base_origin: [f64; 3],
        base_normal: [f64; 3],
        distance: ScalarExpr,
    },
    ParallelThroughPoint {
        base_plane: Option<FeatureId>,
        base_normal: [f64; 3],
        point: [f64; 3],
    },
    ThroughThreePoints {
        points: [[f64; 3]; 3],
    },
    LineThroughPoint {
        line_origin: [f64; 3],
        line_dir: [f64; 3],
        point: [f64; 3],
    },
    NormalToAxis {
        axis_origin: [f64; 3],
        axis_dir: [f64; 3],
        point: [f64; 3],
    },
    AtAngleAboutAxis {
        axis_origin: [f64; 3],
        axis_dir: [f64; 3],
        base_normal: [f64; 3],
        angle_rad: ScalarExpr,
    },
    ThroughTwoAxes {
        axis_1: ([f64; 3], [f64; 3]),
        axis_2: ([f64; 3], [f64; 3]),
    },
}

/// Authored work axis constructors.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "axisKind")]
pub enum WorkAxisRecipe {
    Line {
        origin: [f64; 3],
        direction: [f64; 3],
    },
    ThroughPoints {
        start: [f64; 3],
        end: [f64; 3],
    },
}

/// Authored work point constructors.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "pointKind", content = "data")]
pub enum WorkPointRecipe {
    Coordinates([ScalarExpr; 3]),
    AtReference {
        source_feature: Option<FeatureId>,
        position: [f64; 3],
    },
}

/// Lossless payload preserving extended legacy `.opd` v2..v88 feature definitions on round-trip.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ExtendedFeatureRecipe {
    pub kind: ExtendedFeatureKind,
    pub legacy_version: u32,
    pub legacy_tag: String,
    pub raw_payload: serde_json::Value,
    pub referenced_sketches: Vec<SketchId>,
    pub referenced_features: Vec<FeatureId>,
    pub referenced_parameters: Vec<ParameterId>,
}

/// Persisted representation of one feature node inside [`PartFeatureProgramRecipe`].
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct PartFeatureNodeRecipe {
    pub id: FeatureId,
    pub name: String,
    pub recipe: PartFeatureRecipe,
    pub suppressed: bool,
    pub visible: bool,
    pub construction: bool,
    pub normal_flipped: bool,
    pub owned_scalars: Vec<ParameterId>,
}

/// Canonical Part feature program recipe replacing legacy `WorkPlaneProgramRecipe`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct PartFeatureProgramRecipe {
    pub version: u32,
    pub features: Vec<PartFeatureNodeRecipe>,
    pub end_of_part: Option<usize>,
}
