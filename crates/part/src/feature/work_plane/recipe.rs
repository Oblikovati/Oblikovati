// SPDX-License-Identifier: GPL-2.0-only

use super::{WorkPlaneDefinition, WorkPlaneDistance, WorkPlaneError, WorkPlaneReference};
use crate::sketch::{SketchPlaneOptions, SketchPlaneRecipe};
#[path = "recipe_helpers.rs"]
mod recipe_helpers;
#[path = "recipe_restore.rs"]
mod recipe_restore;
use recipe_helpers::{
    datum_source_recipe, fixed_frame_recipe, model_feature_source_recipe, offset_source_recipe,
    pattern_sketch_source_recipe, sketch_import_source_recipe, solid_edit_source_recipe,
    surface_body_source_recipe,
};
use recipe_restore::restore_definition;

/// Versioned authored construction data; no evaluated caches are stored.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WorkPlaneRecipe {
    pub version: u32,
    pub definition: WorkPlaneDefinitionRecipe,
}

/// One serialized definition selected by variant; scalar closures are not saved.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub enum WorkPlaneDefinitionRecipe {
    DeleteBody(Vec<u8>),
    Chamfer(crate::feature::chamfer::ChamferRecipe),
    Fillet(crate::feature::fillet::FilletRecipe),
    Hole(crate::feature::hole::HoleRecipe),
    Slot(crate::feature::slot::SlotRecipe),
    Combine(crate::feature::combine::CombineRecipe),
    CopyObject(crate::feature::copy_object::CopyObjectRecipe),
    DirectEdit(crate::feature::direct_edit::DirectEditRecipe),
    Draft(crate::feature::draft::DraftRecipe),
    Thread(crate::feature::thread::ThreadRecipe),
    DeleteFace(crate::feature::delete_face::DeleteFaceRecipe),
    ReplaceFace(crate::feature::replace_face::ReplaceFaceRecipe),
    ThickenOffset(crate::feature::thicken_offset::ThickenOffsetRecipe),
    Stitch(crate::feature::stitch::StitchRecipe),
    Sculpt(crate::feature::sculpt::SculptRecipe),
    Split(crate::feature::split::SplitRecipe),
    SurfaceTrim(crate::feature::surface_trim::SurfaceTrimRecipe),
    Mark(crate::feature::mark::MarkRecipe),
    Finish(crate::feature::finish::FinishRecipe),
    IMate(crate::feature::imate::IMateRecipe),
    RuledSurface(crate::feature::ruled_surface::RuledSurfaceRecipe),
    Ucs(crate::feature::ucs::UcsRecipe),
    ExtendSurface(crate::feature::extend_surface::ExtendSurfaceRecipe),
    BoundaryPatch(crate::feature::boundary_patch::BoundaryPatchRecipe),
    FitMeshFace(crate::feature::fit_mesh_face::FitMeshFaceRecipe),
    BendPart(crate::feature::bend_part::BendPartRecipe),
    Freeform(crate::feature::freeform::FreeformRecipe),
    NonParametricBase(crate::feature::non_parametric_base::NonParametricBaseRecipe),
    Surfacing(Box<crate::feature::surfacing_feature::SurfacingFeatureRecipe>),
    RepairBodies(crate::feature::repair_bodies::RepairBodiesRecipe),
    ZeroTransforms(crate::feature::zero_transforms::ZeroTransformsRecipe),
    Simplify(crate::feature::simplify::SimplifyRecipe),
    MoveBody(crate::feature::move_body::MoveBodyRecipe),
    Shell(crate::feature::shell::ShellRecipe),
    Mirror(crate::feature::mirror::MirrorRecipe),
    CircularPattern(crate::feature::circular_pattern::CircularPatternRecipe),
    RectangularPattern(crate::feature::rectangular_pattern::RectangularPatternRecipe),
    SketchDrivenPattern(crate::feature::sketch_driven_pattern::SketchDrivenPatternRecipe),
    SketchPrism(crate::feature::sketch_prism::SketchPrismRecipe),
    SketchLoft(crate::feature::sketch_loft::SketchLoftRecipe),
    SketchRevolve(crate::feature::sketch_revolve::SketchRevolveRecipe),
    SketchCoil(crate::feature::sketch_coil::SketchCoilRecipe),
    SketchEmboss(crate::feature::sketch_emboss::SketchEmbossRecipe),
    SketchRib(crate::feature::sketch_rib::SketchRibRecipe),
    SketchDecal(crate::feature::sketch_decal::SketchDecalRecipe),
    DerivedPart(crate::feature::derived_part::DerivedPartRecipe),
    ImportedModel(crate::feature::imported_model::ImportedModelRecipe),
    Unwrap(crate::feature::unwrap::UnwrapRecipe),
    SketchSweep(crate::feature::sketch_sweep::SketchSweepRecipe),
    AtAngleAboutAxis(crate::feature::work_geometry::WorkPlaneLineAngle),
    ThroughTwoAxes([crate::feature::work_axis::WorkAxisReference; 2]),
    NormalToAxis(crate::feature::work_geometry::WorkPlaneLinePoint),
    LineThroughPoint(crate::feature::work_geometry::WorkPlaneLinePoint),
    ThroughThreePoints([crate::feature::work_geometry::WorkPointReference; 3]),
    ParallelThroughPoint(crate::feature::work_geometry::WorkPlaneThroughPoint),
    WorkPlaneExtended(Box<super::extended::WorkPlaneExtendedRecipe>),
    Axis(crate::feature::work_axis::WorkAxisLineRecipe),
    Point([crate::feature::work_geometry::DatumLength; 3]),
    AxisThroughPoints(crate::feature::work_geometry::WorkAxisPoints),
    WorkAxis(
        // A tagged value in a tagged value has no form in YAML, thus the part had no save.
        #[serde(with = "serde_yaml_ng::with::singleton_map")]
        Box<crate::feature::work_axis::WorkAxisConstruction>,
    ),
    PointAtReference(
        #[serde(with = "serde_yaml_ng::with::singleton_map")]
        crate::feature::work_geometry::WorkPointReference,
    ),
    WorkPoint(crate::feature::work_point::WorkPointRecipe),
    Fixed {
        frame: SketchPlaneRecipe,
        options: SketchPlaneOptions,
    },
    Offset {
        base: WorkPlaneReference,
        distance: WorkPlaneDistance,
    },
}

impl WorkPlaneDefinition {
    /// Capture authored source without evaluated output; example: `definition.recipe()`.
    pub fn recipe(&self) -> WorkPlaneRecipe {
        let definition = self.source_recipe();
        WorkPlaneRecipe {
            version: definition.source_version(),
            definition,
        }
    }

    fn source_recipe(&self) -> WorkPlaneDefinitionRecipe {
        if let Some(recipe) = solid_edit_source_recipe(self)
            .or_else(|| surface_body_source_recipe(self))
            .or_else(|| model_feature_source_recipe(self))
            .or_else(|| pattern_sketch_source_recipe(self))
            .or_else(|| sketch_import_source_recipe(self))
            .or_else(|| datum_source_recipe(self))
        {
            return recipe;
        }
        match self {
            Self::Fixed(plane) => fixed_frame_recipe(*plane),
            Self::Offset { base, distance } => offset_source_recipe(base.clone(), *distance),
            _ => {
                debug_assert!(false, "unhandled WorkPlaneDefinition variant");
                fixed_frame_recipe(oblikovati_sketch::SketchPlane::xy())
            }
        }
    }

    /// Restore and validate a supported recipe; example: `WorkPlaneDefinition::from_recipe(recipe)?`.
    pub fn from_recipe(recipe: WorkPlaneRecipe) -> Result<Self, WorkPlaneError> {
        let expected = recipe.definition.source_version();
        if recipe.version != expected {
            return Err(WorkPlaneError::RecipeVersion(recipe.version));
        }
        restore_definition(recipe.definition)
    }
}

impl WorkPlaneDefinitionRecipe {
    fn base_reference(&self) -> Option<&WorkPlaneReference> {
        match self {
            Self::Offset { base, .. } => Some(base),
            Self::ParallelThroughPoint(source) => Some(&source.base),
            Self::AtAngleAboutAxis(source) => Some(&source.base),
            _ => None,
        }
    }
    fn has_go_face_reference(&self) -> bool {
        matches!(
            self.base_reference(),
            Some(WorkPlaneReference::GoPrismFace(_))
        )
    }
    fn has_face_reference(&self) -> bool {
        matches!(self.base_reference(), Some(WorkPlaneReference::Face(_)))
    }
}

#[path = "recipe_versions.rs"]
mod recipe_versions;
