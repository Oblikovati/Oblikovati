// SPDX-License-Identifier: GPL-2.0-only
//! Declarative 3D Sketch tool panel specs and viewport-interaction state wired from
//! `DesktopRuntime` (#4303).

use oblikovati_command_core::{
    PanelControlSpec, PanelSection, PropertyPanelSpec, SelectorKind, ToolLaunchMode,
};
use oblikovati_foundation::Dimension;

/// Interactive 3D Sketch tool panels wired to `DesktopRuntime` and `GenericPropertyPanel`.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum Sketch3DPanelKind {
    Line,
    Arc,
    Circle,
    Point,
    Spline,
    ControlPointSpline,
    SmoothG2,
    Bend,
    HelicalCurve,
    EquationCurve,
    IntersectionCurve,
    ProjectToSurface,
    CurveOnFace,
    SilhouetteCurve,
    IncludeGeometry,
    Dimension,
    Transform,
}

const SKETCH3D_PANEL_META: &[(&str, &str, &str)] = &[
    (
        "Sketch3D.Line",
        "3D Line",
        "Pick start and end points for 3D line",
    ),
    (
        "Sketch3D.Arc",
        "3D Arc",
        "Pick center, start, and end points for 3D arc",
    ),
    (
        "Sketch3D.Circle",
        "3D Circle",
        "Pick center and radius for 3D circle",
    ),
    ("Sketch3D.Point", "3D Point", "Pick 3D point coordinates"),
    (
        "Sketch3D.Spline",
        "3D Spline",
        "Pick fit points for 3D interpolation spline",
    ),
    (
        "Sketch3D.ControlPointSpline",
        "3D CV Spline",
        "Pick control vertices for 3D CV spline",
    ),
    (
        "Sketch3D.SmoothG2",
        "Smooth (G2)",
        "Select 3D spline and connected curve for G2 continuity",
    ),
    (
        "Sketch3D.Bend",
        "Bend",
        "Select two connected 3D lines and enter bend radius",
    ),
    (
        "Sketch3D.HelicalCurve",
        "Helical Curve",
        "Pick axis and parameters for 3D helical curve",
    ),
    (
        "Sketch3D.EquationCurve",
        "Equation Curve",
        "Select a dimension to reference the parameter",
    ),
    (
        "Sketch3D.IntersectionCurve",
        "3D Intersection Curve",
        "Select face, surface, or plane for 3D intersection curve.",
    ),
    (
        "Sketch3D.ProjectToSurface",
        "Project to Surface",
        "Select target face and 3D curve to project",
    ),
    (
        "Sketch3D.CurveOnFace",
        "Curve on Face",
        "Select face and pick UV points for curve on face",
    ),
    (
        "Sketch3D.SilhouetteCurve",
        "Silhouette Curve",
        "Select faces and pull direction for silhouette curve",
    ),
    (
        "Sketch3D.IncludeGeometry",
        "Include Geometry",
        "Select edge or sketch geometry to include",
    ),
    (
        "Sketch3D.Dimension",
        "3D Dimension",
        "Select geometry to dimension",
    ),
    (
        "Sketch3D.Transform",
        "Transform 3D",
        "Select 3D sketch entities and enter transform vector or angle",
    ),
];

const _: () = assert!(SKETCH3D_PANEL_META.len() == Sketch3DPanelKind::ALL.len());

impl Sketch3DPanelKind {
    /// Complete ordered list of every declarative 3D Sketch tool panel kind.
    pub const ALL: &'static [Self] = &[
        Self::Line,
        Self::Arc,
        Self::Circle,
        Self::Point,
        Self::Spline,
        Self::ControlPointSpline,
        Self::SmoothG2,
        Self::Bend,
        Self::HelicalCurve,
        Self::EquationCurve,
        Self::IntersectionCurve,
        Self::ProjectToSurface,
        Self::CurveOnFace,
        Self::SilhouetteCurve,
        Self::IncludeGeometry,
        Self::Dimension,
        Self::Transform,
    ];

    /// Canonical command ID for this 3D Sketch panel.
    ///
    /// # Example
    /// ```
    /// use oblikovati_gui::Sketch3DPanelKind;
    /// assert_eq!(Sketch3DPanelKind::HelicalCurve.command_id(), "Sketch3D.HelicalCurve");
    /// ```
    pub const fn command_id(self) -> &'static str {
        SKETCH3D_PANEL_META[self as usize].0
    }

    /// Resolve a canonical command ID or catalog alias into its [`Sketch3DPanelKind`].
    ///
    /// # Example
    /// ```
    /// use oblikovati_gui::Sketch3DPanelKind;
    /// assert_eq!(Sketch3DPanelKind::from_command_id("Sketch3D.Line"), Some(Sketch3DPanelKind::Line));
    /// assert_eq!(Sketch3DPanelKind::from_command_id("Sketch3D.Helix"), Some(Sketch3DPanelKind::HelicalCurve));
    /// ```
    pub fn from_command_id(id: &str) -> Option<Self> {
        if let Some(kind) = Self::ALL.iter().copied().find(|k| k.command_id() == id) {
            return Some(kind);
        }
        match id {
            "Sketch3D.Helix" | "Sketch3D.Helical" => Some(Self::HelicalCurve),
            "Sketch3D.Include" => Some(Self::IncludeGeometry),
            "Sketch3D.Smooth" => Some(Self::SmoothG2),
            "Sketch3D.SplineFit" => Some(Self::Spline),
            "Sketch3D.SurfaceCurve" => Some(Self::CurveOnFace),
            _ => None,
        }
    }

    /// Human-readable panel title displayed in the docked `Properties` panel.
    ///
    /// # Example
    /// ```
    /// use oblikovati_gui::Sketch3DPanelKind;
    /// assert_eq!(Sketch3DPanelKind::Bend.title(), "Bend");
    /// ```
    pub const fn title(self) -> &'static str {
        SKETCH3D_PANEL_META[self as usize].1
    }

    /// Status-bar and AccessKit prompt shown while this 3D Sketch tool awaits viewport picks.
    ///
    /// # Example
    /// ```
    /// use oblikovati_gui::Sketch3DPanelKind;
    /// assert!(!Sketch3DPanelKind::Line.prompt().is_empty());
    /// ```
    pub const fn prompt(self) -> &'static str {
        SKETCH3D_PANEL_META[self as usize].2
    }

    /// Build the declarative [`PropertyPanelSpec`] for this 3D Sketch tool panel.
    ///
    /// # Example
    /// ```
    /// use oblikovati_command_core::ToolLaunchMode;
    /// use oblikovati_gui::Sketch3DPanelKind;
    /// let spec = Sketch3DPanelKind::Bend.panel_spec(ToolLaunchMode::Create);
    /// assert_eq!(spec.command_id, "Sketch3D.Bend");
    /// assert!(!spec.sections.is_empty());
    /// ```
    pub fn panel_spec(self, mode: ToolLaunchMode) -> PropertyPanelSpec {
        let title = match mode {
            ToolLaunchMode::Create => self.title().to_owned(),
            ToolLaunchMode::Edit { .. } => format!("Edit {}", self.title()),
        };
        let mut spec = PropertyPanelSpec::new(self.command_id(), title);
        spec.actions.can_apply = !matches!(mode, ToolLaunchMode::Edit { .. });
        spec.sections.push(panel_section_for(self));
        attach_extra_sections(self, &mut spec);
        spec
    }
}

fn attach_extra_sections(kind: Sketch3DPanelKind, spec: &mut PropertyPanelSpec) {
    const HELIX_DISABLED: &[&str] = &[
        "height",
        "startTransitionAngle",
        "startFlatAngle",
        "endTransitionAngle",
        "endFlatAngle",
    ];
    if kind == Sketch3DPanelKind::SilhouetteCurve {
        spec.sections.push(silhouette_exclusion_section());
    } else if kind == Sketch3DPanelKind::HelicalCurve {
        spec.has_pages = true;
        spec.sections.push(helix_ends_section());
        spec.disabled_fields
            .extend(HELIX_DISABLED.iter().map(|s| (*s).into()));
    }
}

fn section(
    id: &str,
    title: &str,
    collapsed: bool,
    controls: Vec<PanelControlSpec>,
) -> PanelSection {
    PanelSection {
        id: id.into(),
        title: title.into(),
        collapsed,
        controls,
    }
}

fn panel_section_for(kind: Sketch3DPanelKind) -> PanelSection {
    let (id, title) = match kind {
        Sketch3DPanelKind::IntersectionCurve => ("sketch3d_inputs", "Define Intersecting Geometry"),
        Sketch3DPanelKind::HelicalCurve => ("helical_shape", "Helical Shape"),
        _ => ("sketch3d_inputs", "Input Geometry"),
    };
    section(id, title, false, panel_controls_for(kind))
}

fn helix_ends_section() -> PanelSection {
    let mut controls = Vec::with_capacity(6);
    for (p, label) in [("start", "Start"), ("end", "End")] {
        let c = format!("{p}Condition");
        let t = format!("{p}TransitionAngle");
        let f = format!("{p}FlatAngle");
        controls.push(enum_choice(&c, label, &["Natural", "Flat"]));
        controls.push(qty(&t, "Transition Angle", Dimension::Angle, "90 deg"));
        controls.push(qty(&f, "Flat Angle", Dimension::Angle, "90 deg"));
    }
    section("helix_ends", "Helix Ends", false, controls)
}

fn silhouette_exclusion_section() -> PanelSection {
    section(
        "silhouette_exclusion",
        "Exclusion",
        false,
        vec![
            selector("excludeFaces", "Faces", SelectorKind::Face, 0, None),
            toggle("excludeStraightFaces", "Exclude straight faces", false),
            toggle("excludeInternalFaces", "Exclude internal faces", false),
        ],
    )
}

fn panel_controls_for(kind: Sketch3DPanelKind) -> Vec<PanelControlSpec> {
    use Sketch3DPanelKind as K;
    match kind {
        K::Line | K::Arc | K::Circle | K::Point => basic_curve_controls(kind),
        K::Spline | K::ControlPointSpline | K::SmoothG2 => spline_controls(kind),
        K::Bend | K::HelicalCurve | K::EquationCurve => parametric_curve_controls(kind),
        K::Dimension | K::Transform => dim_transform_controls(kind),
        _ => surface_and_include_controls(kind),
    }
}

fn basic_curve_controls(kind: Sketch3DPanelKind) -> Vec<PanelControlSpec> {
    let least = match kind {
        Sketch3DPanelKind::Line => 2,
        Sketch3DPanelKind::Arc => 3,
        _ => 1,
    };
    let mut out = vec![selector(
        "points",
        "Points",
        SelectorKind::Vertex,
        least,
        None,
    )];
    if kind == Sketch3DPanelKind::Circle {
        out.push(qty("radius", "Radius", Dimension::Length, "10 mm"));
        out.push(enum_choice("plane", "Plane", &["XY", "YZ", "XZ"]));
    }
    out.push(toggle("construction", "Construction", false));
    out
}

fn spline_controls(kind: Sketch3DPanelKind) -> Vec<PanelControlSpec> {
    if kind == Sketch3DPanelKind::SmoothG2 {
        return vec![
            selector("spline", "Spline", SelectorKind::Edge, 1, Some(1)),
            selector("curve", "Connected Curve", SelectorKind::Edge, 1, Some(1)),
        ];
    }
    vec![
        selector(
            "points",
            "Fit / Control Points",
            SelectorKind::Vertex,
            3,
            None,
        ),
        toggle("closed", "Closed", false),
        toggle("construction", "Construction", false),
    ]
}

fn parametric_curve_controls(kind: Sketch3DPanelKind) -> Vec<PanelControlSpec> {
    match kind {
        Sketch3DPanelKind::Bend => vec![
            selector("lines", "Lines", SelectorKind::Edge, 2, Some(2)),
            qty("radius", "Bend Radius", Dimension::Length, "5.000 mm"),
            toggle("equal", "=", false),
        ],
        Sketch3DPanelKind::HelicalCurve => helical_controls(),
        _ => super::sketch3d_equation::controls(),
    }
}

fn helical_controls() -> Vec<PanelControlSpec> {
    const MODES: &[&str] = &[
        "Pitch and Revolution",
        "Pitch and Height",
        "Revolution and Height",
        "Spiral",
    ];
    vec![
        selector("points", "Center", SelectorKind::Vertex, 1, Some(3)),
        choice_control("helixType", "Type", &["Constant", "Variable"], true),
        enum_choice("mode", "Definition", MODES),
        qty("diameter", "Diameter", Dimension::Length, "10 mm"),
        qty("height", "Height", Dimension::Length, "10 mm"),
        qty("pitch", "Pitch", Dimension::Length, "10 mm"),
        text_input("revolutions", "Revolutions", "1.000"),
        qty("taper", "Taper", Dimension::Angle, "0 deg"),
        toggle("clockwise", "Clockwise", false),
    ]
}

fn surface_and_include_controls(kind: Sketch3DPanelKind) -> Vec<PanelControlSpec> {
    use Sketch3DPanelKind as K;
    match kind {
        K::IntersectionCurve => vec![
            selector("firstSet", "1", SelectorKind::Face, 1, None),
            selector("secondSet", "2", SelectorKind::Face, 1, None),
        ],
        K::ProjectToSurface => project_to_surface_controls(),
        K::CurveOnFace => vec![
            selector("face", "Target Face", SelectorKind::Face, 1, Some(1)),
            selector("points", "Fit Points", SelectorKind::Vertex, 2, None),
        ],
        K::SilhouetteCurve => vec![
            selector("faces", "Body / Faces", SelectorKind::Face, 1, None),
            selector("direction", "Direction", SelectorKind::Axis, 1, Some(1)),
        ],
        _ => include_geometry_controls(),
    }
}

fn include_geometry_controls() -> Vec<PanelControlSpec> {
    let kind = SelectorKind::Edge;
    vec![selector(
        "geometry",
        "Edges / Vertices / Sketch",
        kind,
        1,
        None,
    )]
}

fn project_to_surface_controls() -> Vec<PanelControlSpec> {
    const OUTPUTS: &[&str] = &[
        "Project Along Vector",
        "Project to Closest Point",
        "Wrap to Surface",
    ];
    vec![
        selector("faces", "Faces", SelectorKind::Face, 1, None),
        selector("curves", "Curves", SelectorKind::Edge, 1, None),
        selector("direction", "Direction", SelectorKind::Axis, 0, Some(1)),
        choice_control("output", "Output", OUTPUTS, true),
    ]
}

fn dim_transform_controls(kind: Sketch3DPanelKind) -> Vec<PanelControlSpec> {
    if kind == Sketch3DPanelKind::Dimension {
        return vec![
            selector("entities", "Geometry", SelectorKind::Edge, 1, Some(2)),
            qty("expression", "Value", Dimension::Length, "25 mm"),
            toggle("driven", "Driven", false),
        ];
    }
    vec![
        selector("entities", "Entities", SelectorKind::Edge, 1, None),
        enum_choice("op", "Operation", &["Move", "Copy", "Rotate", "Delete"]),
        qty("angle", "Angle", Dimension::Angle, "0 deg"),
    ]
}

fn selector(
    id: &str,
    label: &str,
    kind: SelectorKind,
    min_count: usize,
    max_count: Option<usize>,
) -> PanelControlSpec {
    let (id, label, selected_count) = (id.into(), label.into(), 0);
    PanelControlSpec::Selector {
        id,
        label,
        kind,
        min_count,
        max_count,
        selected_count,
    }
}

fn qty(id: &str, label: &str, dimension: Dimension, expr: &str) -> PanelControlSpec {
    let (id, label, expression, parameter_menu) = (id.into(), label.into(), expr.into(), true);
    PanelControlSpec::QuantityInput {
        id,
        label,
        dimension,
        expression,
        parameter_menu,
    }
}

fn toggle(id: &str, label: &str, checked: bool) -> PanelControlSpec {
    let (id, label) = (id.into(), label.into());
    PanelControlSpec::Toggle { id, label, checked }
}

pub(super) fn text_input(id: &str, label: &str, value: &str) -> PanelControlSpec {
    let (id, label, value, required) = (id.into(), label.into(), value.into(), true);
    PanelControlSpec::TextInput {
        id,
        label,
        value,
        required,
    }
}

pub(super) fn enum_choice(id: &str, label: &str, options: &[&str]) -> PanelControlSpec {
    choice_control(id, label, options, false)
}

fn choice_control(id: &str, label: &str, options: &[&str], radio: bool) -> PanelControlSpec {
    let selected = options.first().copied().unwrap_or_default().to_owned();
    PanelControlSpec::EnumChoice {
        id: id.into(),
        label: label.into(),
        options: options.iter().map(|s| (*s).to_owned()).collect(),
        selected,
        radio,
    }
}
