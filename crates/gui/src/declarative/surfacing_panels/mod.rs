// SPDX-License-Identifier: GPL-2.0-only
//! Declarative `oblikovati-command-core` `PropertyPanelSpec` definitions for Class-A
//! Advanced Surfacing tools (F01-F13).

mod metadata;
mod metadata_f07_f13;
mod sections;
mod sections_f04_f07;
mod sections_f08_f10;
mod sections_f11_f13;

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
    // F10 (#4257): Subdivision (SubD) Modeling & SubD-to-NURBS Conversion
    SubdPrimitive,
    SubdExtrude,
    SubdCrease,
    SubdBridge,
    SubdToNurbs,
    SubdAlignToCurve,
    // F11 (#4258): Hybrid Mesh Processing, Scan Repair & Mesh-to-NURBS
    NurbsToMesh,
    MeshSmooth,
    MeshReduce,
    MeshHoleFill,
    MeshOffset,
    FitNurbsFromMesh,
    // F12 (#4259): Deformation Rigs, Paint/Markup & Parametric Scripting
    LatticeFfd,
    BendDeform,
    TwistDeform,
    TaperDeform,
    StretchDeform,
    CanvasMarkup,
    // F13 (#4260): Studio Shell, Layers, Display, Visualization, Animation & Menus
    LayerCollections,
    DisplayStyle,
    StudioLighting,
    StageWorkspace,
    TurntableAnimation,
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
        Self::SubdPrimitive,
        Self::SubdExtrude,
        Self::SubdCrease,
        Self::SubdBridge,
        Self::SubdToNurbs,
        Self::SubdAlignToCurve,
        Self::NurbsToMesh,
        Self::MeshSmooth,
        Self::MeshReduce,
        Self::MeshHoleFill,
        Self::MeshOffset,
        Self::FitNurbsFromMesh,
        Self::LatticeFfd,
        Self::BendDeform,
        Self::TwistDeform,
        Self::TaperDeform,
        Self::StretchDeform,
        Self::CanvasMarkup,
        Self::LayerCollections,
        Self::DisplayStyle,
        Self::StudioLighting,
        Self::StageWorkspace,
        Self::TurntableAnimation,
    ];

    /// Canonical command ID for this surfacing panel.
    ///
    /// # Example
    /// ```ignore
    /// assert_eq!(SurfacingPanelKind::Skin.command_id(), "Surfacing.Skin");
    /// ```
    pub const fn command_id(self) -> &'static str {
        metadata::panel_meta(self).0
    }

    /// Resolve a canonical command ID back into its [`SurfacingPanelKind`].
    ///
    /// # Example
    /// ```ignore
    /// assert_eq!(SurfacingPanelKind::from_command_id("Surfacing.Skin"), Some(SurfacingPanelKind::Skin));
    /// ```
    pub fn from_command_id(id: &str) -> Option<Self> {
        Self::ALL.iter().copied().find(|k| k.command_id() == id)
    }

    /// Human-readable panel title displayed in the docked `Properties` panel and AccessKit tree.
    ///
    /// # Example
    /// ```ignore
    /// assert_eq!(SurfacingPanelKind::Skin.title(), "Skin Surface");
    /// ```
    pub const fn title(self) -> &'static str {
        metadata::panel_meta(self).1
    }

    /// Status-bar and AccessKit prompt shown while the panel awaits viewport picks.
    ///
    /// # Example
    /// ```ignore
    /// assert!(!SurfacingPanelKind::Skin.prompt().is_empty());
    /// ```
    pub const fn prompt(self) -> &'static str {
        metadata::panel_meta(self).2
    }

    /// Build the canonical [`PropertyPanelSpec`] rendered by [`super::GenericPropertyPanel`].
    ///
    /// # Example
    /// ```ignore
    /// let spec = SurfacingPanelKind::Skin.panel_spec(ToolLaunchMode::Create);
    /// assert_eq!(spec.command_id, "Surfacing.Skin");
    /// ```
    pub fn panel_spec(self, mode: ToolLaunchMode) -> PropertyPanelSpec {
        let title = super::property_panel::panel_title(&mode, self.title());
        let mut spec = PropertyPanelSpec::new(self.command_id(), title);
        spec.sections = sections::build_sections(self);
        spec
    }
}
