// SPDX-License-Identifier: GPL-2.0-only
//! Declarative `oblikovati-command-core` `PropertyPanelSpec` definitions for Class-A
//! Advanced Surfacing tools (F01-F13).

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
    // F09 (#4256): Precision Locators, Deviation & Measurement Tools
    DeviationMap,
    PointLocator,
    CurveCurvatureLocator,
    SurfaceContinuityLocator,
    MeasureDistance,
    MinMaxGap,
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
        Self::DeviationMap,
        Self::PointLocator,
        Self::CurveCurvatureLocator,
        Self::SurfaceContinuityLocator,
        Self::MeasureDistance,
        Self::MinMaxGap,
    ];

    /// Single source of truth for `(command_id, title, prompt)` per surfacing panel.
    const fn meta(self) -> (&'static str, &'static str, &'static str) {
        match self {
            Self::ConstructionPlane => (
                "Surfacing.ConstructionPlane",
                "Construction Plane",
                "Select reference plane or face and specify offset",
            ),
            Self::ConstructionPoint => (
                "Surfacing.ConstructionPoint",
                "Construction Point",
                "Pick 3D position or curve keypoint for construction point",
            ),
            Self::ConstructionVector => (
                "Surfacing.ConstructionVector",
                "Construction Vector",
                "Pick origin and direction for construction vector",
            ),
            Self::PickFilter => (
                "Surfacing.PickFilter",
                "Pick Filter",
                "Choose active surfacing pick filter (Object, CV, Hull, Edge, COS)",
            ),
            Self::StudioCamera => (
                "Surfacing.StudioCamera",
                "Studio Camera",
                "Configure studio camera lens, clipping, and true-scale view",
            ),
            Self::SymmetryPlane => (
                "Surfacing.SymmetryPlane",
                "Symmetry Plane",
                "Select symmetry work plane and centerline continuity",
            ),
            Self::CvSculpt => (
                "Surfacing.CvSculpt",
                "CV Sculpt",
                "Select surface CVs and drag in XYZ, NUV, or Slide frame",
            ),
            Self::MoveCvNormal => (
                "Surfacing.MoveCvNormal",
                "Move CV Normal",
                "Select surface CVs to displace along local surface normal",
            ),
            Self::ProportionalCvMod => (
                "Surfacing.ProportionalCvMod",
                "Proportional CV",
                "Select anchor CV and adjust falloff radius and profile",
            ),
            Self::TransformObject => (
                "Surfacing.TransformObject",
                "Transform Object",
                "Select curves or surfaces to translate, rotate, or scale",
            ),
            Self::SetPivot => (
                "Surfacing.SetPivot",
                "Set Pivot",
                "Pick new object pivot point and local axes orientation",
            ),
            Self::SurfaceArray => (
                "Surfacing.SurfaceArray",
                "Surface Array",
                "Select source geometry and surface or path array count",
            ),
            Self::CvCurve => (
                "Surfacing.CvCurve",
                "CV Curve",
                "Click control vertices in 3D space to author a NURBS curve",
            ),
            Self::EditPointCurve => (
                "Surfacing.EditPointCurve",
                "Edit-Point Curve",
                "Click interpolated edit points to fit a 3D NURBS curve",
            ),
            Self::KeypointCurve => (
                "Surfacing.KeypointCurve",
                "Keypoint Curve",
                "Choose line, 3-point arc, circle, or ellipse keypoint curve",
            ),
            Self::BlendCurve => (
                "Surfacing.BlendCurve",
                "Blend Curve",
                "Select two curves or edges to create a G0-G3 blend curve",
            ),
            Self::CurveFillet => (
                "Surfacing.CurveFillet",
                "Curve Fillet",
                "Select two intersecting curves and specify fillet radius",
            ),
            Self::OffsetCurve => (
                "Surfacing.OffsetCurve",
                "Offset Curve",
                "Select curve and specify planar or normal offset distance",
            ),
            Self::SectionCurve => (
                "Surfacing.SectionCurve",
                "Section Curve",
                "Select surface and cutting plane to extract section curve",
            ),
            Self::Skin => (
                "Surfacing.Skin",
                "Skin Surface",
                "Select two or more section curves to loft a Class-A skin surface",
            ),
            Self::Rail => (
                "Surfacing.Rail",
                "Rail Surface",
                "Select generation profile and one or two rail curves",
            ),
            Self::Square => (
                "Surfacing.Square",
                "Square Surface",
                "Select four closed boundary curves to build a Gordon/Coons patch",
            ),
            Self::SurfaceRevolve => (
                "Surfacing.SurfaceRevolve",
                "Surface Revolve",
                "Select 3D profile curve and revolution axis",
            ),
            Self::SurfacePrimitive => (
                "Surfacing.SurfacePrimitive",
                "Surface Primitive",
                "Choose NURBS plane, cylinder, sphere, cone, torus, or cube",
            ),
            Self::SetPlanar => (
                "Surfacing.SetPlanar",
                "Set Planar",
                "Select closed planar boundary curve to cap with a surface",
            ),
            Self::SurfaceOffset => (
                "Surfacing.SurfaceOffset",
                "Surface Offset",
                "Select surface and specify signed normal offset distance",
            ),
            Self::SurfaceFillet => (
                "Surfacing.SurfaceFillet",
                "Surface Fillet",
                "Select two surfaces for circular, chordal, or G2 Class-A fillet",
            ),
            Self::FreeformBlend => (
                "Surfacing.FreeformBlend",
                "Freeform Blend",
                "Select two surface edges to build a G1-G3 freeform blend",
            ),
            Self::Flange => (
                "Surfacing.Flange",
                "Draft Flange",
                "Select surface edge, pull direction, draft angle, and flange length",
            ),
            Self::BallCorner => (
                "Surfacing.BallCorner",
                "Ball Corner",
                "Select three converging fillets to close with a Class-A ball corner",
            ),
            Self::TubeFlange => (
                "Surfacing.TubeFlange",
                "Tube Flange",
                "Select spine edge and tube radius for automotive tube flange",
            ),
            Self::TrimSurface => (
                "Surfacing.TrimSurface",
                "Trim Surface",
                "Select surface and UV loop, curve, or plane trim boundary",
            ),
            Self::UntrimSurface => (
                "Surfacing.UntrimSurface",
                "Untrim Surface",
                "Select trimmed face to restore its natural NURBS domain",
            ),
            Self::ExtendSurface => (
                "Surfacing.ExtendSurface",
                "Extend Surface",
                "Select boundary edge and specify extend distance and mode",
            ),
            Self::ReverseSurface => (
                "Surfacing.ReverseSurface",
                "Reverse Normal",
                "Select surface or shell faces to reverse normal orientation",
            ),
            Self::ShellBoolean => (
                "Surfacing.ShellBoolean",
                "Shell Boolean",
                "Select two shells and choose union, subtract, or intersect",
            ),
            Self::AlignSurface => (
                "Surfacing.AlignSurface",
                "Align Surface",
                "Select slave and master edges and choose G0-G3 continuity",
            ),
            Self::RebuildSurface => (
                "Surfacing.RebuildSurface",
                "Rebuild Surface",
                "Select surface and specify target UV degrees and span counts",
            ),
            Self::FairSurface => (
                "Surfacing.FairSurface",
                "Fair Surface",
                "Select surface and tune smoothing factor and boundary locks",
            ),
            Self::RebuildCurve => (
                "Surfacing.RebuildCurve",
                "Rebuild Curve",
                "Select curve and specify target NURBS degree and spans",
            ),
            Self::FairCurve => (
                "Surfacing.FairCurve",
                "Fair Curve",
                "Select curve and adjust fairing strength and tangent lock",
            ),
            Self::PlanarizeCurve => (
                "Surfacing.PlanarizeCurve",
                "Planarize Curve",
                "Select 3D curve and optional projection plane",
            ),
            Self::DiagnosticShading => (
                "Surfacing.DiagnosticShading",
                "Diagnostic Shading",
                "Choose viewport diagnostic shader mode and stripe density",
            ),
            Self::CurvatureComb => (
                "Surfacing.CurvatureComb",
                "Curvature Comb",
                "Select curves or edges to inspect curvature comb needles",
            ),
            Self::SurfaceCurvature => (
                "Surfacing.SurfaceCurvature",
                "Surface Curvature",
                "Select surfaces to evaluate Gaussian, mean, or radius maps",
            ),
            Self::DraftAnalysis => (
                "Surfacing.DraftAnalysis",
                "Draft Angle Analysis",
                "Select surfaces and die pull axis to inspect draft angles",
            ),
            Self::ZebraAnalysis => (
                "Surfacing.ZebraAnalysis",
                "Zebra Analysis",
                "Select surfaces to inspect Class-A zebra reflection continuity",
            ),
            Self::ContinuityCheck => (
                "Surfacing.ContinuityCheck",
                "Continuity Check",
                "Select two mating edges to measure G0-G3 continuity gaps",
            ),
            Self::DeviationMap => (
                "Surfacing.DeviationMap",
                "Deviation Map",
                "Select source and target surfaces to compute signed deviation",
            ),
            Self::PointLocator => (
                "Surfacing.PointLocator",
                "Point Locator",
                "Pick a 3D point or surface entity to pin an associative locator",
            ),
            Self::CurveCurvatureLocator => (
                "Surfacing.CurveCurvatureLocator",
                "Curve Curvature Locator",
                "Select an edge or curve to pin curvature and tangent callouts",
            ),
            Self::SurfaceContinuityLocator => (
                "Surfacing.SurfaceContinuityLocator",
                "Surface Continuity Locator",
                "Select mating surface edges to pin G0-G3 continuity gauges",
            ),
            Self::MeasureDistance => (
                "Surfacing.MeasureDistance",
                "Measure Distance",
                "Select two entities or probe points to measure exact clearance",
            ),
            Self::MinMaxGap => (
                "Surfacing.MinMaxGap",
                "Min/Max Gap",
                "Select two curves or surfaces to locate minimum and maximum gaps",
            ),
        }
    }

    /// Canonical command ID for this surfacing panel.
    pub const fn command_id(self) -> &'static str {
        self.meta().0
    }

    /// Resolve a canonical command ID back into its [`SurfacingPanelKind`].
    pub fn from_command_id(id: &str) -> Option<Self> {
        Self::ALL.iter().copied().find(|k| k.command_id() == id)
    }

    /// Human-readable panel title displayed in the docked `Properties` panel and AccessKit tree.
    pub const fn title(self) -> &'static str {
        self.meta().1
    }

    /// Status-bar and AccessKit prompt shown while the panel awaits viewport picks.
    pub const fn prompt(self) -> &'static str {
        self.meta().2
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
