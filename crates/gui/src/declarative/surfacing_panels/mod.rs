// SPDX-License-Identifier: GPL-2.0-only
//! Declarative `oblikovati-command-core` `PropertyPanelSpec` definitions for Class-A
//! Advanced Surfacing tools (#4248, #4249, #4250).

mod sections;
mod sections_f04_f07;
mod sections_f08_f13;

use oblikovati_command_core::{PropertyPanelSpec, ToolLaunchMode};

/// Declarative Class-A Surfacing tool panels rendered by [`super::GenericPropertyPanel`].
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum SurfacingPanelKind {
    // F01 (#4248): Foundations, Construction Aids, Pick Filters & Viewport Navigation
    ConstructionPlane,
    ConstructionPoint,
    ConstructionVector,
    PickFilter,
    StudioCamera,
    // F02 (#4249): Transforms, CV Manipulation & Symmetry Modeling
    SymmetryPlane,
    CvSculpt,
    MoveCvNormal,
    ProportionalCvMod,
    TransformObject,
    SetPivot,
    SurfaceArray,
    // F03 (#4250): 3D NURBS Curves, Keypoint Curves & Blend Curves
    CvCurve,
    EditPointCurve,
    KeypointCurve,
    BlendCurve,
    CurveFillet,
    OffsetCurve,
    SectionCurve,
    // F04 (#4251): Primary Surface Generation
    Skin,
    Rail,
    Square,
    SurfaceRevolve,
    SurfacePrimitive,
    SetPlanar,
    SurfaceOffset,
    // F05 (#4252): Class-A Fillets, Blends, Corners & Automotive Flanges
    SurfaceFillet,
    FreeformBlend,
    Flange,
    BallCorner,
    TubeFlange,
    // F06 (#4253): Surface Trimming, Extending, Orientation & Shell Booleans
    TrimSurface,
    UntrimSurface,
    ExtendSurface,
    ReverseSurface,
    ShellBoolean,
    // F07 (#4254): Curve Editing & Surface Continuity Alignment, Rebuild & Fairing
    AlignSurface,
    RebuildSurface,
    FairSurface,
    RebuildCurve,
    FairCurve,
    PlanarizeCurve,
    // F08 (#4255): Diagnostic Shading, Curvature & Class-A Visual Evaluation
    DiagnosticShading,
    CurvatureComb,
    SurfaceCurvature,
    DraftAnalysis,
    ZebraAnalysis,
    ContinuityCheck,
}

impl SurfacingPanelKind {
    /// Complete ordered list of every declarative Surfacing panel kind.
    pub const ALL: &'static [Self] = &[
        Self::ConstructionPlane,
        Self::ConstructionPoint,
        Self::ConstructionVector,
        Self::PickFilter,
        Self::StudioCamera,
        Self::SymmetryPlane,
        Self::CvSculpt,
        Self::MoveCvNormal,
        Self::ProportionalCvMod,
        Self::TransformObject,
        Self::SetPivot,
        Self::SurfaceArray,
        Self::CvCurve,
        Self::EditPointCurve,
        Self::KeypointCurve,
        Self::BlendCurve,
        Self::CurveFillet,
        Self::OffsetCurve,
        Self::SectionCurve,
        Self::Skin,
        Self::Rail,
        Self::Square,
        Self::SurfaceRevolve,
        Self::SurfacePrimitive,
        Self::SetPlanar,
        Self::SurfaceOffset,
        Self::SurfaceFillet,
        Self::FreeformBlend,
        Self::Flange,
        Self::BallCorner,
        Self::TubeFlange,
        Self::TrimSurface,
        Self::UntrimSurface,
        Self::ExtendSurface,
        Self::ReverseSurface,
        Self::ShellBoolean,
        Self::AlignSurface,
        Self::RebuildSurface,
        Self::FairSurface,
        Self::RebuildCurve,
        Self::FairCurve,
        Self::PlanarizeCurve,
        Self::DiagnosticShading,
        Self::CurvatureComb,
        Self::SurfaceCurvature,
        Self::DraftAnalysis,
        Self::ZebraAnalysis,
        Self::ContinuityCheck,
    ];

    /// Canonical command ID for this surfacing panel.
    pub const fn command_id(self) -> &'static str {
        match self {
            Self::ConstructionPlane => "Surfacing.ConstructionPlane",
            Self::ConstructionPoint => "Surfacing.ConstructionPoint",
            Self::ConstructionVector => "Surfacing.ConstructionVector",
            Self::PickFilter => "Surfacing.PickFilter",
            Self::StudioCamera => "Surfacing.StudioCamera",
            Self::SymmetryPlane => "Surfacing.SymmetryPlane",
            Self::CvSculpt => "Surfacing.CvSculpt",
            Self::MoveCvNormal => "Surfacing.MoveCvNormal",
            Self::ProportionalCvMod => "Surfacing.ProportionalCvMod",
            Self::TransformObject => "Surfacing.TransformObject",
            Self::SetPivot => "Surfacing.SetPivot",
            Self::SurfaceArray => "Surfacing.SurfaceArray",
            Self::CvCurve => "Surfacing.CvCurve",
            Self::EditPointCurve => "Surfacing.EditPointCurve",
            Self::KeypointCurve => "Surfacing.KeypointCurve",
            Self::BlendCurve => "Surfacing.BlendCurve",
            Self::CurveFillet => "Surfacing.CurveFillet",
            Self::OffsetCurve => "Surfacing.OffsetCurve",
            Self::SectionCurve => "Surfacing.SectionCurve",
            Self::Skin => "Surfacing.Skin",
            Self::Rail => "Surfacing.Rail",
            Self::Square => "Surfacing.Square",
            Self::SurfaceRevolve => "Surfacing.SurfaceRevolve",
            Self::SurfacePrimitive => "Surfacing.SurfacePrimitive",
            Self::SetPlanar => "Surfacing.SetPlanar",
            Self::SurfaceOffset => "Surfacing.SurfaceOffset",
            Self::SurfaceFillet => "Surfacing.SurfaceFillet",
            Self::FreeformBlend => "Surfacing.FreeformBlend",
            Self::Flange => "Surfacing.Flange",
            Self::BallCorner => "Surfacing.BallCorner",
            Self::TubeFlange => "Surfacing.TubeFlange",
            Self::TrimSurface => "Surfacing.TrimSurface",
            Self::UntrimSurface => "Surfacing.UntrimSurface",
            Self::ExtendSurface => "Surfacing.ExtendSurface",
            Self::ReverseSurface => "Surfacing.ReverseSurface",
            Self::ShellBoolean => "Surfacing.ShellBoolean",
            Self::AlignSurface => "Surfacing.AlignSurface",
            Self::RebuildSurface => "Surfacing.RebuildSurface",
            Self::FairSurface => "Surfacing.FairSurface",
            Self::RebuildCurve => "Surfacing.RebuildCurve",
            Self::FairCurve => "Surfacing.FairCurve",
            Self::PlanarizeCurve => "Surfacing.PlanarizeCurve",
            Self::DiagnosticShading => "Surfacing.DiagnosticShading",
            Self::CurvatureComb => "Surfacing.CurvatureComb",
            Self::SurfaceCurvature => "Surfacing.SurfaceCurvature",
            Self::DraftAnalysis => "Surfacing.DraftAnalysis",
            Self::ZebraAnalysis => "Surfacing.ZebraAnalysis",
            Self::ContinuityCheck => "Surfacing.ContinuityCheck",
        }
    }

    /// Resolve a canonical command ID back into its [`SurfacingPanelKind`].
    pub fn from_command_id(id: &str) -> Option<Self> {
        Self::ALL.iter().copied().find(|k| k.command_id() == id)
    }

    /// Human-readable panel title displayed in the docked `Properties` panel and AccessKit tree.
    pub const fn title(self) -> &'static str {
        match self {
            Self::ConstructionPlane => "Construction Plane",
            Self::ConstructionPoint => "Construction Point",
            Self::ConstructionVector => "Construction Vector",
            Self::PickFilter => "Pick Filter",
            Self::StudioCamera => "Studio Camera",
            Self::SymmetryPlane => "Symmetry Plane",
            Self::CvSculpt => "CV Sculpt",
            Self::MoveCvNormal => "Move CV Normal",
            Self::ProportionalCvMod => "Proportional CV",
            Self::TransformObject => "Transform Object",
            Self::SetPivot => "Set Pivot",
            Self::SurfaceArray => "Surface Array",
            Self::CvCurve => "CV Curve",
            Self::EditPointCurve => "Edit-Point Curve",
            Self::KeypointCurve => "Keypoint Curve",
            Self::BlendCurve => "Blend Curve",
            Self::CurveFillet => "Curve Fillet",
            Self::OffsetCurve => "Offset Curve",
            Self::SectionCurve => "Section Curve",
            Self::Skin => "Skin Surface",
            Self::Rail => "Rail Surface",
            Self::Square => "Square Surface",
            Self::SurfaceRevolve => "Surface Revolve",
            Self::SurfacePrimitive => "Surface Primitive",
            Self::SetPlanar => "Set Planar",
            Self::SurfaceOffset => "Surface Offset",
            Self::SurfaceFillet => "Surface Fillet",
            Self::FreeformBlend => "Freeform Blend",
            Self::Flange => "Draft Flange",
            Self::BallCorner => "Ball Corner",
            Self::TubeFlange => "Tube Flange",
            Self::TrimSurface => "Trim Surface",
            Self::UntrimSurface => "Untrim Surface",
            Self::ExtendSurface => "Extend Surface",
            Self::ReverseSurface => "Reverse Normal",
            Self::ShellBoolean => "Shell Boolean",
            Self::AlignSurface => "Align Surface",
            Self::RebuildSurface => "Rebuild Surface",
            Self::FairSurface => "Fair Surface",
            Self::RebuildCurve => "Rebuild Curve",
            Self::FairCurve => "Fair Curve",
            Self::PlanarizeCurve => "Planarize Curve",
            Self::DiagnosticShading => "Diagnostic Shading",
            Self::CurvatureComb => "Curvature Comb",
            Self::SurfaceCurvature => "Surface Curvature",
            Self::DraftAnalysis => "Draft Analysis",
            Self::ZebraAnalysis => "Zebra Analysis",
            Self::ContinuityCheck => "Continuity Check",
        }
    }

    /// Status-bar and AccessKit prompt shown while the panel awaits viewport picks.
    pub const fn prompt(self) -> &'static str {
        match self {
            Self::ConstructionPlane => "Select reference plane or face and specify offset",
            Self::ConstructionPoint => "Pick 3D position or curve keypoint for construction point",
            Self::ConstructionVector => "Pick origin and direction for construction vector",
            Self::PickFilter => "Choose active surfacing pick filter (Object, CV, Hull, Edge, COS)",
            Self::StudioCamera => "Configure studio camera lens, clipping, and true-scale view",
            Self::SymmetryPlane => "Select symmetry work plane and centerline continuity",
            Self::CvSculpt => "Select surface CVs and drag in XYZ, NUV, or Slide frame",
            Self::MoveCvNormal => "Select surface CVs to displace along local surface normal",
            Self::ProportionalCvMod => "Select anchor CV and adjust falloff radius and profile",
            Self::TransformObject => "Select curves or surfaces to translate, rotate, or scale",
            Self::SetPivot => "Pick new object pivot point and local axes orientation",
            Self::SurfaceArray => "Select source geometry and surface or path array count",
            Self::CvCurve => "Click control vertices in 3D space to author a NURBS curve",
            Self::EditPointCurve => "Click interpolated edit points to fit a 3D NURBS curve",
            Self::KeypointCurve => "Choose line, 3-point arc, circle, or ellipse keypoint curve",
            Self::BlendCurve => "Select two curves or edges to create a G0-G3 blend curve",
            Self::CurveFillet => "Select two intersecting curves and specify fillet radius",
            Self::OffsetCurve => "Select curve and specify planar or normal offset distance",
            Self::SectionCurve => "Select surface and cutting plane to extract section curve",
            Self::Skin => "Select two or more section curves to loft a Class-A skin surface",
            Self::Rail => "Select generation profile and one or two rail curves",
            Self::Square => "Select four closed boundary curves to build a Gordon/Coons patch",
            Self::SurfaceRevolve => "Select 3D profile curve and revolution axis",
            Self::SurfacePrimitive => "Choose NURBS plane, cylinder, sphere, cone, torus, or cube",
            Self::SetPlanar => "Select closed planar boundary curve to cap with a surface",
            Self::SurfaceOffset => "Select surface and specify signed normal offset distance",
            Self::SurfaceFillet => {
                "Select two surfaces for circular, chordal, or G2 Class-A fillet"
            }
            Self::FreeformBlend => "Select two surface edges to build a G1-G3 freeform blend",
            Self::Flange => "Select surface edge, pull direction, draft angle, and flange length",
            Self::BallCorner => {
                "Select three converging fillets to close with a Class-A ball corner"
            }
            Self::TubeFlange => "Select spine edge and tube radius for automotive tube flange",
            Self::TrimSurface => "Select surface and UV loop, curve, or plane trim boundary",
            Self::UntrimSurface => "Select trimmed face to restore its natural NURBS domain",
            Self::ExtendSurface => "Select boundary edge and specify extend distance and mode",
            Self::ReverseSurface => "Select surface or shell faces to reverse normal orientation",
            Self::ShellBoolean => "Select two shells and choose union, subtract, or intersect",
            Self::AlignSurface => "Select slave and master edges and choose G0-G3 continuity",
            Self::RebuildSurface => "Select surface and specify target UV degrees and span counts",
            Self::FairSurface => "Select surface and tune smoothing factor and boundary locks",
            Self::RebuildCurve => "Select curve and specify target NURBS degree and spans",
            Self::FairCurve => "Select curve and adjust fairing strength and tangent lock",
            Self::PlanarizeCurve => "Select 3D curve and optional projection plane",
            Self::DiagnosticShading => "Choose viewport diagnostic shader mode and stripe density",
            Self::CurvatureComb => "Select curves or edges to inspect curvature comb needles",
            Self::SurfaceCurvature => "Select surfaces to evaluate Gaussian, mean, or radius maps",
            Self::DraftAnalysis => "Select surfaces and die pull axis to inspect draft angles",
            Self::ZebraAnalysis => "Select surfaces to inspect Class-A zebra reflection continuity",
            Self::ContinuityCheck => "Select two mating edges to measure G0-G3 continuity gaps",
        }
    }

    /// Build the canonical [`PropertyPanelSpec`] rendered by [`super::GenericPropertyPanel`].
    pub fn panel_spec(self, mode: ToolLaunchMode) -> PropertyPanelSpec {
        let title = match mode {
            ToolLaunchMode::Create => self.title().to_owned(),
            ToolLaunchMode::Edit { .. } => format!("Edit {}", self.title()),
        };
        let mut spec = PropertyPanelSpec::new(self.command_id(), title);
        spec.sections = sections::build_sections(self);
        spec
    }
}
