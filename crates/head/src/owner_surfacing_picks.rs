// SPDX-License-Identifier: GPL-2.0-only
//! Picked document geometry inputs, type/cap validation, and associative builder dispatch
//! for `SurfacingToolSession` (Section 1 / S14; #4248, #4250–#4254, #4261).

#[path = "owner_surfacing_pick_builders.rs"]
mod pick_builders;

use super::SurfacingToolSession;
use super::pick_candidates::classify_pick_input;
use oblikovati_gui::GuiSurfacingToolKind;
use oblikovati_model::{
    feature::surfacing_feature::{SurfacingFeatureDefinition, SurfacingGeometryRef},
    history::DocumentSnapshot,
};

/// A picked existing document geometry input for an interactive `SurfacingToolSession`.
pub type PickedSurfacingInput = SurfacingGeometryRef;

/// Semantic geometry category used to filter and validate surfacing tool picks.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SurfacingCandidateKind {
    Curve,
    Surface,
    Mesh,
    WorkPlane,
}

impl SurfacingCandidateKind {
    pub fn label(self) -> &'static str {
        match self {
            Self::Curve => "curve",
            Self::Surface => "surface",
            Self::Mesh => "mesh",
            Self::WorkPlane => "work plane",
        }
    }
}

impl SurfacingToolSession {
    /// Required minimum number of picked inputs and human-readable prompt when in pick mode.
    pub fn required_picks(&self) -> (usize, &'static str) {
        match self.tool {
            GuiSurfacingToolKind::Skin => (2, "section curves"),
            GuiSurfacingToolKind::Rail => (2, "profile and rail curves"),
            GuiSurfacingToolKind::Square => (4, "four boundary curves"),
            GuiSurfacingToolKind::SurfaceRevolve => (1, "profile curve"),
            GuiSurfacingToolKind::SurfaceFillet => (2, "two support surfaces"),
            GuiSurfacingToolKind::AlignSurface => (2, "master and slave surfaces"),
            GuiSurfacingToolKind::TrimSurface => (2, "target surface and trimming curve"),
            GuiSurfacingToolKind::UntrimSurface
            | GuiSurfacingToolKind::ExtendSurface
            | GuiSurfacingToolKind::RebuildSurface
            | GuiSurfacingToolKind::FairSurface
            | GuiSurfacingToolKind::NurbsToMesh => (1, "target surface"),
            GuiSurfacingToolKind::EditCvs => (1, "target surface or curve"),
            GuiSurfacingToolKind::CvCurve => (2, "control points"),
            GuiSurfacingToolKind::EditPointCurve => (2, "edit points"),
            GuiSurfacingToolKind::KeypointCurve => (2, "keypoints"),
            GuiSurfacingToolKind::SurfacePrimitive | GuiSurfacingToolKind::SubdSurface => {
                (0, "none")
            }
            GuiSurfacingToolKind::BlendCurve => (2, "curves to blend"),
            GuiSurfacingToolKind::CurveFillet => (2, "curves to fillet"),
            GuiSurfacingToolKind::ProjectCos => (2, "curve and target surface"),
            GuiSurfacingToolKind::ReverseCurve
            | GuiSurfacingToolKind::RebuildCurve
            | GuiSurfacingToolKind::FairCurve
            | GuiSurfacingToolKind::PlanarizeCurve
            | GuiSurfacingToolKind::OffsetCurve => (1, "curve"),
            GuiSurfacingToolKind::LatticeFfd
            | GuiSurfacingToolKind::BendDeform
            | GuiSurfacingToolKind::TwistDeform
            | GuiSurfacingToolKind::TaperDeform
            | GuiSurfacingToolKind::StretchDeform => (1, "target surface or curve"),
            GuiSurfacingToolKind::MeshSmooth
            | GuiSurfacingToolKind::MeshReduce
            | GuiSurfacingToolKind::MeshHoleFill
            | GuiSurfacingToolKind::MeshOffset
            | GuiSurfacingToolKind::FitNurbsFromMesh => (1, "target mesh"),
        }
    }

    /// Maximum number of picked inputs allowed for this tool (`None` = unlimited).
    pub fn max_picks(&self) -> Option<usize> {
        use GuiSurfacingToolKind as K;
        match self.tool {
            K::SurfacePrimitive | K::SubdSurface => Some(0),
            K::CvCurve | K::EditPointCurve | K::KeypointCurve | K::Skin => None,
            K::Rail => Some(3),
            K::Square => Some(4),
            K::SurfaceRevolve
            | K::SurfaceFillet
            | K::AlignSurface
            | K::TrimSurface
            | K::BlendCurve
            | K::CurveFillet
            | K::ProjectCos => Some(2),
            K::UntrimSurface
            | K::ExtendSurface
            | K::RebuildSurface
            | K::FairSurface
            | K::EditCvs
            | K::NurbsToMesh
            | K::ReverseCurve
            | K::RebuildCurve
            | K::FairCurve
            | K::PlanarizeCurve
            | K::OffsetCurve
            | K::LatticeFfd
            | K::BendDeform
            | K::TwistDeform
            | K::TaperDeform
            | K::StretchDeform
            | K::MeshSmooth
            | K::MeshReduce
            | K::MeshHoleFill
            | K::MeshOffset
            | K::FitNurbsFromMesh => Some(1),
        }
    }

    /// Geometry candidate categories accepted for the next pick slot on this tool.
    pub fn accepted_next_kinds(&self) -> &'static [SurfacingCandidateKind] {
        use GuiSurfacingToolKind as K;
        use SurfacingCandidateKind as C;
        match self.tool {
            K::Skin
            | K::Rail
            | K::Square
            | K::SurfaceRevolve
            | K::BlendCurve
            | K::CurveFillet
            | K::ReverseCurve
            | K::RebuildCurve
            | K::FairCurve
            | K::PlanarizeCurve
            | K::OffsetCurve => &[C::Curve],
            K::SurfaceFillet
            | K::AlignSurface
            | K::UntrimSurface
            | K::ExtendSurface
            | K::RebuildSurface
            | K::FairSurface
            | K::NurbsToMesh => &[C::Surface],
            K::EditCvs => &[C::Surface, C::Curve],
            K::TrimSurface => {
                if self.picked_inputs.is_empty() {
                    &[C::Surface]
                } else {
                    &[C::Curve, C::WorkPlane]
                }
            }
            K::ProjectCos => {
                if self.picked_inputs.is_empty() {
                    &[C::Curve]
                } else {
                    &[C::Surface]
                }
            }
            K::LatticeFfd
            | K::BendDeform
            | K::TwistDeform
            | K::TaperDeform
            | K::StretchDeform => &[C::Surface, C::Curve],
            K::MeshSmooth
            | K::MeshReduce
            | K::MeshHoleFill
            | K::MeshOffset
            | K::FitNurbsFromMesh => &[C::Mesh],
            K::SurfacePrimitive
            | K::SubdSurface
            | K::CvCurve
            | K::EditPointCurve
            | K::KeypointCurve => &[],
        }
    }

    /// Return `true` when this session has valid pick counts (in pick mode) or is in direct mode.
    pub fn can_accept(&self) -> bool {
        if !self.pick_mode {
            return true;
        }
        let (required, _) = self.required_picks();
        let count = if self.is_point_placement_curve_tool() {
            self.placed_points.len()
        } else {
            self.picked_inputs.len()
        };
        count >= required && self.max_picks().is_none_or(|max| count <= max)
    }

    /// Validate candidate type and pick cap against `snapshot`, then append the pick.
    pub fn try_add_pick(
        &mut self,
        snapshot: &DocumentSnapshot,
        input: PickedSurfacingInput,
    ) -> Result<(), String> {
        if let Some(max) = self.max_picks()
            && self.picked_inputs.len() >= max
        {
            return Err(format!(
                "{:?}: pick limit reached ({max} / {max} picks); clear picks to change selection",
                self.tool
            ));
        }
        let actual = classify_pick_input(snapshot, &input).ok_or_else(|| {
            format!(
                "{:?}: picked geometry reference could not be classified in active document",
                self.tool
            )
        })?;
        let allowed = self.accepted_next_kinds();
        if !allowed.contains(&actual) {
            let expected = allowed
                .iter()
                .map(|k| k.label())
                .collect::<Vec<_>>()
                .join(" or ");
            return Err(format!(
                "{:?}: expected {expected} for pick {}, got {}",
                self.tool,
                self.picked_inputs.len() + 1,
                actual.label()
            ));
        }
        self.picked_inputs.push(input);
        Ok(())
    }

    /// Append a picked existing document geometry reference to this session (test/internal helper).
    #[allow(dead_code)]
    pub fn add_pick(&mut self, input: PickedSurfacingInput) {
        self.picked_inputs.push(input);
    }

    /// Clear all picked inputs and placed points on this session.
    pub fn clear_picks(&mut self) {
        self.picked_inputs.clear();
        self.placed_points.clear();
        self.last_snap_label = None;
    }

    /// Build a `SurfacingFeatureDefinition` using picked document geometry from `snapshot` when
    /// present, or falling back to default parametric geometry when not in pick mode.
    pub fn build_definition_from_snapshot(
        &self,
        snapshot: &DocumentSnapshot,
        origin: [f64; 3],
    ) -> Result<SurfacingFeatureDefinition, String> {
        if !self.can_accept() {
            let (required, label) = self.required_picks();
            if let Some(max) = self.max_picks()
                && self.picked_inputs.len() > max
            {
                return Err(format!(
                    "surfacing tool {:?}: too many picks ({} > max {max}) before Accept",
                    self.tool,
                    self.picked_inputs.len()
                ));
            }
            return Err(format!(
                "surfacing tool {:?}: requires at least {required} picked {label} before Accept",
                self.tool
            ));
        }
        if self.picked_inputs.is_empty() {
            if self.param_expressions.is_empty() {
                return self.build_definition(origin);
            }
            let mut op = self.build_operation(origin)?;
            let mut refs = oblikovati_model::feature::surfacing_feature::SurfacingInputRefs {
                parameter_expressions: self.param_expressions.clone(),
                ..Default::default()
            };
            refs.bind_ids(snapshot);
            oblikovati_model::feature::surfacing_feature::apply_parameter_expressions(
                &mut op,
                &refs.parameter_expressions,
                &snapshot.parameters,
            )?;
            return SurfacingFeatureDefinition::new_with_refs(op, refs);
        }
        let (mut operation, mut refs) = self.build_operation_from_picks(snapshot, origin)?;
        if !self.param_expressions.is_empty() {
            refs.parameter_expressions = self.param_expressions.clone();
            refs.bind_ids(snapshot);
            oblikovati_model::feature::surfacing_feature::apply_parameter_expressions(
                &mut operation,
                &refs.parameter_expressions,
                &snapshot.parameters,
            )?;
        }
        SurfacingFeatureDefinition::new_with_refs(operation, refs)
    }
}

#[cfg(test)]
#[path = "owner_surfacing_picks_tests.rs"]
mod tests;
