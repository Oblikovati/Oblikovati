// SPDX-License-Identifier: GPL-2.0-only
use super::{
    work_axis::WorkAxisLine,
    work_geometry::{
        DatumLength, WorkAxisPoints, WorkPlaneLineAngle, WorkPlaneLinePoint, WorkPlaneThroughPoint,
        WorkPointReference,
    },
    work_plane::{WorkPlaneDistance, WorkPlaneReference},
};
use crate::sketch::SketchPlane;
mod bend_part_evaluation;
mod blend_evaluation;
mod body_dependencies;
mod body_lineage;
mod body_outputs;
mod body_placements;
mod body_resolution;
mod boundary_patch_evaluation;
mod builders;
mod checkpoints;
mod circular_pattern_evaluation;
mod circular_pattern_target;
mod combine_evaluation;
mod copy_object_evaluation;
mod delete_face_evaluation;
mod extend_surface_evaluation;
mod failure_text;
mod finish_evaluation;
mod fit_mesh_face_evaluation;
mod freeform_evaluation;
mod imate_evaluation;
mod repair_bodies_evaluation;

mod direct_edit_evaluation;
mod hole_evaluation;
mod incremental;
mod mark_evaluation;
mod mirror_evaluation;
mod mirror_evaluation_sources;
mod mirror_solid_evaluation;
mod move_body_evaluation;
pub use checkpoints::PartReplayCheckpoints;

mod delete;
mod error;
pub use delete::DeleteBodyDefinition;
mod evaluate;
mod evaluate_dispatch;
mod incremental_dirty;
mod perf;
mod projection_evaluation;
pub use evaluate::{PartBlendKind, PartFeatureEvaluation, PartFeatureFailure};
pub use perf::FeaturePerfRecord;
mod extrusion_pattern;
mod extrusion_pattern_sources;
mod pattern_tool_mirror;
mod pattern_tool_sources;
mod pattern_trace;
pub(crate) use pattern_trace::PatternTrace;
mod prefix_replay;
mod prism_multibody_replacement;
mod prism_replacement;
mod prism_surface_bounds;
mod reads;
mod replace_face_evaluation;
mod resolver;
mod split_evaluation;
mod stitch_evaluation;
pub use prefix_replay::BorrowedPartReplay;
mod checkpoint_suffix;
mod mirror_surfacing;
mod non_parametric_base_evaluation;
mod renamed;
mod replay_boundary;
mod replay_observer;
pub(crate) use replay_observer::feature_referenced_sketches;
mod ruled_surface_evaluation;
mod sculpt_evaluation;
mod shell_evaluation;
mod simplify_evaluation;
mod sketch_body_evaluation;
mod sketch_driven_pattern_evaluation;
mod sketch_recompute;
mod source_file_evaluation;
mod surface_trim_evaluation;
mod surfacing_evaluation;
mod thicken_offset_evaluation;
mod work_plane_evaluation;
mod zero_transforms_evaluation;
pub use super::work_plane::{PartFeatureProgramRecipe, PartFeatureProgramRecipeError};
pub use error::PartFeatureProgramError;
/// One owned datum or body input in the common ordered feature program.
#[derive(Clone, Debug, PartialEq)]
pub enum PartFeatureDefinition {
    DeleteBody(DeleteBodyDefinition),
    Chamfer(Box<super::chamfer::ChamferDefinition>),
    Fillet(Box<super::fillet::FilletDefinition>),
    Hole(Box<super::hole::HoleDefinition>),
    Slot(Box<super::slot::SlotDefinition>),
    Combine(Box<super::combine::CombineDefinition>),
    CopyObject(Box<super::copy_object::CopyObjectDefinition>),
    DirectEdit(Box<super::direct_edit::DirectEditDefinition>),
    Draft(Box<super::draft::DraftDefinition>),
    Thread(Box<super::thread::ThreadDefinition>),
    DeleteFace(Box<super::delete_face::DeleteFaceDefinition>),
    ReplaceFace(Box<super::replace_face::ReplaceFaceDefinition>),
    ThickenOffset(Box<super::thicken_offset::ThickenOffsetDefinition>),
    Stitch(Box<super::stitch::StitchDefinition>),
    Sculpt(Box<super::sculpt::SculptDefinition>),
    Split(Box<super::split::SplitDefinition>),
    SurfaceTrim(Box<super::surface_trim::SurfaceTrimDefinition>),
    Mark(Box<super::mark::MarkDefinition>),
    Finish(Box<super::finish::FinishDefinition>),
    IMate(Box<super::imate::IMateDefinition>),
    ExtendSurface(Box<super::extend_surface::ExtendSurfaceDefinition>),
    BoundaryPatch(Box<super::boundary_patch::BoundaryPatchDefinition>),
    RuledSurface(Box<super::ruled_surface::RuledSurfaceDefinition>),
    FitMeshFace(Box<super::fit_mesh_face::FitMeshFaceDefinition>),
    BendPart(Box<super::bend_part::BendPartDefinition>),
    Freeform(Box<super::freeform::FreeformDefinition>),
    NonParametricBase(Box<super::non_parametric_base::NonParametricBaseDefinition>),
    Surfacing(Box<super::surfacing_feature::SurfacingFeatureDefinition>),
    RepairBodies(Box<super::repair_bodies::RepairBodiesDefinition>),
    ZeroTransforms(Box<super::zero_transforms::ZeroTransformsDefinition>),
    Simplify(Box<super::simplify::SimplifyDefinition>),
    MoveBody(Box<super::move_body::MoveBodyDefinition>),
    Shell(Box<super::shell::ShellDefinition>),
    Mirror(Box<super::mirror::MirrorDefinition>),
    CircularPattern(Box<super::circular_pattern::CircularPatternDefinition>),
    RectangularPattern(Box<super::rectangular_pattern::RectangularPatternDefinition>),
    SketchDrivenPattern(Box<super::sketch_driven_pattern::SketchDrivenPatternDefinition>),
    SketchPrism(Box<super::sketch_prism::SketchPrismDefinition>),
    SketchCoil(Box<super::sketch_coil::SketchCoilDefinition>),
    SketchEmboss(Box<super::sketch_emboss::SketchEmbossDefinition>),
    SketchRib(Box<super::sketch_rib::SketchRibDefinition>),
    SketchDecal(Box<super::sketch_decal::SketchDecalDefinition>),
    DerivedPart(Box<super::derived_part::DerivedPartDefinition>),
    ImportedModel(Box<super::imported_model::ImportedModelDefinition>),
    Unwrap(Box<super::unwrap::UnwrapDefinition>),
    SketchLoft(Box<super::sketch_loft::SketchLoftDefinition>),
    SketchRevolve(Box<super::sketch_revolve::SketchRevolveDefinition>),
    SketchSweep(Box<super::sketch_sweep::SketchSweepDefinition>),
    Fixed(SketchPlane),
    Offset {
        base: WorkPlaneReference,
        distance: WorkPlaneDistance,
    },
    ParallelThroughPoint(WorkPlaneThroughPoint),
    ThroughThreePoints([WorkPointReference; 3]),
    LineThroughPoint(WorkPlaneLinePoint),
    NormalToAxis(WorkPlaneLinePoint),
    AtAngleAboutAxis(WorkPlaneLineAngle),
    ThroughTwoAxes([super::work_axis::WorkAxisReference; 2]),
    WorkPlaneExtended(Box<super::work_plane::WorkPlaneExtendedDefinition>),
    Axis(WorkAxisLine),
    Point([DatumLength; 3]),
    PointAtReference(WorkPointReference),
    WorkPoint(Box<super::work_point::WorkPointDefinition>),
    AxisThroughPoints(WorkAxisPoints),
    WorkAxis(Box<super::work_axis::WorkAxisConstruction>),
    Ucs(Box<super::ucs::UcsDefinition>),
}
impl PartFeatureDefinition {
    /// Return the stable feature vocabulary reported by diagnostics; example: `definition.kind() == "extrude"`.
    pub fn kind(&self) -> &'static str {
        self.sketch_or_body_kind()
            .or_else(|| self.surface_or_pattern_kind())
            .unwrap_or_else(|| self.datum_kind())
    }

    fn sketch_or_body_kind(&self) -> Option<&'static str> {
        Some(match self {
            Self::SketchPrism(_) => "extrude",
            Self::SketchCoil(_) => "coil",
            Self::SketchEmboss(_) => "emboss",
            Self::SketchRib(_) => "rib",
            Self::SketchDecal(_) => "decal",
            Self::DerivedPart(_) => "derived",
            Self::ImportedModel(_) => "imported",
            Self::Unwrap(_) => "unwrap",
            Self::SketchSweep(_) => "sweep",
            Self::SketchLoft(_) => "loft",
            Self::SketchRevolve(_) => "revolve",
            Self::DeleteBody(_) => "delete-body",
            Self::Chamfer(_) => "chamfer",
            Self::Fillet(_) => "fillet",
            _ => return None,
        })
    }

    fn surface_or_pattern_kind(&self) -> Option<&'static str> {
        Some(match self {
            Self::Hole(_) => "hole",
            Self::Slot(_) => "slot",
            Self::Combine(_) => "combine",
            Self::CopyObject(_) => "copy-object",
            Self::DirectEdit(_) => "direct-edit",
            Self::Draft(_) => "draft",
            Self::Thread(_) => "thread",
            Self::DeleteFace(_) => "delete-face",
            Self::ReplaceFace(_) => "replace-face",
            Self::ThickenOffset(_) => "thicken-offset",
            Self::Stitch(_) => "stitch",
            Self::Sculpt(_) => "sculpt",
            Self::Split(_) => "split",
            _ => return self.surface_and_dressup_kind(),
        })
    }

    fn surface_and_dressup_kind(&self) -> Option<&'static str> {
        Some(match self {
            Self::SurfaceTrim(_) => "surface-trim",
            Self::Mark(_) => "mark",
            Self::Finish(_) => "finish",
            Self::IMate(_) => "imate",
            Self::ExtendSurface(_) => "extend-surface",
            Self::BoundaryPatch(_) => "boundary-patch",
            Self::RuledSurface(_) => "ruled-surface",
            Self::FitMeshFace(_) => "fit-mesh-face",
            Self::BendPart(_) => "bend-part",
            Self::Freeform(_) => "freeform",
            Self::NonParametricBase(_) => "non-parametric-base",
            Self::Surfacing(copy) if copy.is_instance() => "instance",
            Self::Surfacing(_) => "surfacing",
            _ => return self.extra_body_kind(),
        })
    }

    fn extra_body_kind(&self) -> Option<&'static str> {
        Some(match self {
            Self::RepairBodies(_) => "repair-bodies",
            Self::ZeroTransforms(_) => "zero-transforms",
            Self::Simplify(_) => "simplify",
            Self::MoveBody(_) => "move-body",
            Self::Shell(_) => "shell",
            Self::Mirror(_) => "mirror",
            Self::CircularPattern(_) => "circular-pattern",
            Self::RectangularPattern(_) => "rectangular-pattern",
            Self::SketchDrivenPattern(_) => "sketch-driven-pattern",
            _ => return None,
        })
    }

    fn datum_kind(&self) -> &'static str {
        match self {
            Self::Axis(_) | Self::AxisThroughPoints(_) | Self::WorkAxis(_) => "work-axis",
            Self::Point(_) | Self::PointAtReference(_) | Self::WorkPoint(_) => "work-point",
            Self::Ucs(_) => "ucs",
            _ => "work-plane",
        }
    }

    /// True when this feature must carry plain plane metadata instead of datum-plane flags.
    pub fn requires_plain_plane_metadata(&self) -> bool {
        self.sketch_or_body_kind().is_some() || self.surface_or_pattern_kind().is_some()
    }

    /// Resolve the `(origin, normal)` of a Mirror feature's reflection plane for viewport previews.
    ///
    /// # Example
    /// `if let Some((origin, normal)) = def.mirror_plane_frame(&evaluated) { /* draw quad */ }`
    pub fn mirror_plane_frame(
        &self,
        evaluated: &crate::eval::EvaluatedPart,
    ) -> Option<([f64; 3], [f64; 3])> {
        let Self::Mirror(mirror) = self else {
            return None;
        };
        let recipe = mirror.recipe();
        match recipe.plane_ref {
            Some(super::mirror::MirrorPlaneRef::Origin(plane)) => Some(([0.0; 3], plane.normal())),
            Some(super::mirror::MirrorPlaneRef::Custom { origin, normal }) => {
                Some((origin, normal))
            }
            Some(super::mirror::MirrorPlaneRef::WorkPlane(id)) => {
                let plane = evaluated.datum_plane(id).ok()?;
                Some((plane.recipe().origin, plane.normal()))
            }
            None => Some((recipe.origin, recipe.normal)),
        }
    }
}
impl super::AuthoredFeature<PartFeatureDefinition> {
    /// Attach prism sources to the common program with current document dependencies.
    /// Example: `AuthoredFeature::sketch_prism(id, "Extrude", definition, &snapshot)?`.
    pub fn sketch_prism<S: crate::eval_source::PartEvalSource + ?Sized>(
        id: super::FeatureId,
        name: &str,
        definition: super::sketch_prism::SketchPrismDefinition,
        snapshot: &S,
    ) -> Result<Self, super::sketch_prism::SketchPrismError> {
        let reads = definition.reads(snapshot)?;
        Ok(Self::new(
            id,
            name,
            PartFeatureDefinition::SketchPrism(Box::new(definition)),
            reads,
        ))
    }
}
impl super::FeatureSequence<PartFeatureDefinition> {
    /// Store all authored kinds through the existing versioned program serializer; example: `program.part_recipe()?`.
    pub fn part_recipe(&self) -> Result<PartFeatureProgramRecipe, PartFeatureProgramRecipeError> {
        self.work_plane_recipe()
    }
    /// Restore one common graph and ordered namespace; example: `FeatureSequence::from_part_recipe(&recipe)?`.
    pub fn from_part_recipe(
        recipe: &PartFeatureProgramRecipe,
    ) -> Result<Self, PartFeatureProgramRecipeError> {
        Self::from_work_plane_recipe(recipe)
    }
}
