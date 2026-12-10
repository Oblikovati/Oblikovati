// SPDX-License-Identifier: GPL-2.0-only
//! Declarative `oblikovati-command-core` `PropertyPanelSpec` definitions for Class-A
//! Advanced Surfacing tools (#4248, #4249).

use oblikovati_command_core::{
    PanelControlSpec, PanelSection, PropertyPanelSpec, SelectorKind, ToolLaunchMode,
};
use oblikovati_foundation::Dimension;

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
        }
    }

    /// Build the canonical [`PropertyPanelSpec`] rendered by [`super::GenericPropertyPanel`].
    pub fn panel_spec(self, mode: ToolLaunchMode) -> PropertyPanelSpec {
        let title = match mode {
            ToolLaunchMode::Create => self.title().to_owned(),
            ToolLaunchMode::Edit { .. } => format!("Edit {}", self.title()),
        };
        let mut spec = PropertyPanelSpec::new(self.command_id(), title);
        spec.sections = build_sections(self);
        spec
    }
}

fn build_sections(kind: SurfacingPanelKind) -> Vec<PanelSection> {
    match kind {
        SurfacingPanelKind::ConstructionPlane => vec![section(
            "plane_ref",
            "Reference",
            vec![
                selector(
                    "reference",
                    "Reference Plane",
                    SelectorKind::WorkPlane,
                    1,
                    Some(1),
                ),
                quantity("offset", "Offset", Dimension::Length, "20 mm"),
                toggle("flip_normal", "Flip Normal", false),
            ],
        )],
        SurfacingPanelKind::ConstructionPoint => vec![section(
            "point_def",
            "Position",
            vec![
                choice(
                    "mode",
                    "Mode",
                    &["Position", "On Curve", "Intersection"],
                    "Position",
                ),
                quantity("x", "X", Dimension::Length, "0 mm"),
                quantity("y", "Y", Dimension::Length, "0 mm"),
                quantity("z", "Z", Dimension::Length, "0 mm"),
            ],
        )],
        SurfacingPanelKind::ConstructionVector => vec![section(
            "vector_def",
            "Vector",
            vec![
                choice(
                    "mode",
                    "Definition",
                    &["Two Points", "Normal to Surface", "Axis"],
                    "Two Points",
                ),
                quantity("length", "Length", Dimension::Length, "50 mm"),
                toggle("reverse", "Reverse Direction", false),
            ],
        )],
        SurfacingPanelKind::PickFilter => vec![section(
            "pick_mode",
            "Filter",
            vec![
                choice(
                    "entity_kind",
                    "Pick Mode",
                    &[
                        "Object",
                        "CV",
                        "Hull",
                        "Edit Point",
                        "Edge",
                        "Curve on Surface",
                        "Face",
                        "SubDiv",
                    ],
                    "Object",
                ),
                toggle("pick_chain", "Tangent Chain", false),
                toggle("pick_visible_only", "Visible Only", true),
            ],
        )],
        SurfacingPanelKind::StudioCamera => vec![section(
            "camera",
            "Camera",
            vec![
                quantity("fov", "Field of View", Dimension::Angle, "45 deg"),
                quantity("near_clip", "Near Clip", Dimension::Length, "1 mm"),
                toggle("true_scale", "1:1 True Scale", false),
            ],
        )],
        SurfacingPanelKind::SymmetryPlane => vec![section(
            "symmetry",
            "Symmetry",
            vec![
                selector(
                    "work_plane",
                    "Work Plane",
                    SelectorKind::WorkPlane,
                    1,
                    Some(1),
                ),
                choice(
                    "continuity",
                    "Centerline Continuity",
                    &["None", "G1", "G2"],
                    "G1",
                ),
                toggle("enabled", "Show Symmetry Mirror", true),
                toggle("show_zebra", "Show Zebra Stripes", false),
            ],
        )],
        SurfacingPanelKind::CvSculpt => vec![section(
            "cv_sculpt",
            "CV Displacement",
            vec![
                selector("surface", "Target Surface", SelectorKind::Face, 1, Some(1)),
                choice("frame", "Move Frame", &["NUV", "XYZ", "Slide"], "NUV"),
                quantity("delta_u", "Delta U", Dimension::Length, "0 mm"),
                quantity("delta_v", "Delta V", Dimension::Length, "0 mm"),
                quantity("delta_n", "Delta N", Dimension::Length, "10 mm"),
            ],
        )],
        SurfacingPanelKind::MoveCvNormal => vec![section(
            "move_cv_normal",
            "Normal Offset",
            vec![
                selector("surface", "Target Surface", SelectorKind::Face, 1, Some(1)),
                quantity("distance", "Normal Distance", Dimension::Length, "5 mm"),
                toggle("preserve_tangent", "Lock Boundary Tangents", true),
            ],
        )],
        SurfacingPanelKind::ProportionalCvMod => vec![section(
            "proportional_cv",
            "Proportional Falloff",
            vec![
                selector("surface", "Target Surface", SelectorKind::Face, 1, Some(1)),
                quantity("radius", "Falloff Radius", Dimension::Length, "40 mm"),
                choice(
                    "falloff",
                    "Falloff Profile",
                    &["Linear", "Smooth", "Bell"],
                    "Smooth",
                ),
                quantity("delta_n", "Crown Offset", Dimension::Length, "10 mm"),
            ],
        )],
        SurfacingPanelKind::TransformObject => vec![section(
            "transform",
            "Transform",
            vec![
                selector("targets", "Objects", SelectorKind::Body, 1, None),
                choice(
                    "mode",
                    "Operation",
                    &["Move", "Rotate", "Uniform Scale", "Non-Proportional Scale"],
                    "Move",
                ),
                quantity("distance", "Distance", Dimension::Length, "10 mm"),
                quantity("angle", "Angle", Dimension::Angle, "0 deg"),
            ],
        )],
        SurfacingPanelKind::SetPivot => vec![section(
            "pivot",
            "Pivot & Local Axes",
            vec![
                selector("target", "Object", SelectorKind::Body, 1, Some(1)),
                choice(
                    "placement",
                    "Placement",
                    &["Center Pivot", "Origin", "Custom Point"],
                    "Center Pivot",
                ),
                toggle("align_to_plane", "Align Local Axes to Work Plane", false),
            ],
        )],
        SurfacingPanelKind::SurfaceArray => vec![section(
            "array",
            "Array Layout",
            vec![
                selector("source", "Source Geometry", SelectorKind::Body, 1, None),
                choice(
                    "kind",
                    "Array Type",
                    &["Linear", "Path", "Surface UV"],
                    "Linear",
                ),
                text("count", "Instance Count", "4"),
                quantity("spacing", "Spacing", Dimension::Length, "25 mm"),
            ],
        )],
    }
}

fn section(id: &str, title: &str, controls: Vec<PanelControlSpec>) -> PanelSection {
    PanelSection {
        id: id.into(),
        title: title.into(),
        collapsed: false,
        controls,
    }
}

fn selector(
    id: &str,
    label: &str,
    kind: SelectorKind,
    min_count: usize,
    max_count: Option<usize>,
) -> PanelControlSpec {
    PanelControlSpec::Selector {
        id: id.into(),
        label: label.into(),
        kind,
        min_count,
        max_count,
        selected_count: 0,
    }
}

fn quantity(id: &str, label: &str, dimension: Dimension, expr: &str) -> PanelControlSpec {
    PanelControlSpec::QuantityInput {
        id: id.into(),
        label: label.into(),
        dimension,
        expression: expr.into(),
        parameter_menu: true,
    }
}

fn choice(id: &str, label: &str, options: &[&str], selected: &str) -> PanelControlSpec {
    PanelControlSpec::EnumChoice {
        id: id.into(),
        label: label.into(),
        options: options.iter().map(|s| (*s).to_owned()).collect(),
        selected: selected.into(),
        radio: false,
    }
}

fn toggle(id: &str, label: &str, checked: bool) -> PanelControlSpec {
    PanelControlSpec::Toggle {
        id: id.into(),
        label: label.into(),
        checked,
    }
}

fn text(id: &str, label: &str, value: &str) -> PanelControlSpec {
    PanelControlSpec::TextInput {
        id: id.into(),
        label: label.into(),
        value: value.into(),
        required: true,
    }
}
