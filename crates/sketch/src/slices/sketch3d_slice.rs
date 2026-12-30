// SPDX-License-Identifier: GPL-2.0-only
//! Vertical `CommandSlice` registration and interactive REPL tool for 3D Sketch commands (#4303).

use super::sketch3d_meta::{SKETCH3D_META, Sketch3DMeta};
use oblikovati_api::types::{LARGE_ICON_BUTTON, PART_RIBBON, SKETCH3_D_ENVIRONMENT};
use oblikovati_command_core::{
    BindableOperation, BindingError, BindingScope, CommandAvailability, CommandBarGrammar,
    CommandCatalog, CommandCoord, CommandDescriptor, CommandError, CommandRepl, CommandSlice,
    CommandToken, InteractiveTool, KeyboardRouter, PanelControlSpec, PanelSection, PanelValue,
    PropertyPanelSpec, Surface, ToolLaunchMode, ToolPick, ToolStepOutcome, TriggerMode,
    WireEndpoint,
};
use std::collections::BTreeMap;

// tol:numerical — minimum positive scalar radius/dimension accepted by 3D sketch REPL tools.
const REPL_SCALAR_MIN_TOL: f64 = 1e-9;

/// Exhaustive enumeration of 3D Sketch commands registered in [`CommandCatalog`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub(super) enum Sketch3DCommandKind {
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

impl Sketch3DCommandKind {
    /// Complete ordered list of all 17 3D Sketch commands.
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

    pub(super) fn accepts_repl_commit(self) -> bool {
        matches!(
            self,
            Self::Point
                | Self::Line
                | Self::Arc
                | Self::Circle
                | Self::Spline
                | Self::ControlPointSpline
        )
    }

    pub(super) fn panel_category(self) -> &'static str {
        match self {
            Self::Dimension | Self::SmoothG2 => "Constrain",
            Self::Transform => "Modify",
            _ => "Draw",
        }
    }
}

/// Vertical [`CommandSlice`] wrapper for one [`Sketch3DCommandKind`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Sketch3DCommandSlice {
    kind: Sketch3DCommandKind,
}

impl Sketch3DCommandSlice {
    pub(super) fn register_slices(catalog: &mut CommandCatalog) -> Result<(), CommandError> {
        for &kind in Sketch3DCommandKind::ALL {
            let slice = Self { kind };
            catalog.register_slice(&slice)?;
        }
        Ok(())
    }

    pub(super) fn register_tool_factories(repl: &mut CommandRepl) {
        for &kind in Sketch3DCommandKind::ALL {
            let meta = SKETCH3D_META[kind as usize];
            repl.register_tool_factory(meta.id, move || {
                Box::new(Sketch3DInteractiveTool::new(kind, ToolLaunchMode::Create))
            });
        }
    }

    pub(super) fn register_bindings(router: &mut KeyboardRouter) -> Result<(), BindingError> {
        for &kind in Sketch3DCommandKind::ALL {
            let slice = Self { kind };
            router.register_slice(&slice)?;
        }
        for operation in super::sketch3d_meta::line_guide_bindings() {
            router.register_operation(operation)?;
        }
        router.register_operation(super::sketch3d_meta::trim_binding())
    }

    pub(super) fn new_tool(
        kind: Sketch3DCommandKind,
        mode: ToolLaunchMode,
    ) -> Box<dyn InteractiveTool> {
        Box::new(Sketch3DInteractiveTool::new(kind, mode))
    }
}

impl CommandSlice for Sketch3DCommandSlice {
    fn command_descriptor(&self) -> Surface<CommandDescriptor> {
        let meta = SKETCH3D_META[self.kind as usize];
        let mut desc = CommandDescriptor::builtin(meta.id, meta.label);
        desc.ribbon = PART_RIBBON;
        desc.tab = "3D Sketch".into();
        desc.category = self.kind.panel_category().into();
        desc.alias = meta.alias.into();
        desc.button_style = LARGE_ICON_BUTTON;
        desc.availability = CommandAvailability::RequiresPartDocument;
        desc.tooltip_title = meta.label.into();
        desc.keywords = meta.keywords.iter().map(|s| (*s).into()).collect();
        Surface::Provided(desc)
    }

    fn bindable_operations(&self) -> Surface<Vec<BindableOperation>> {
        let meta = SKETCH3D_META[self.kind as usize];
        let op = BindableOperation {
            operation_id: meta.id.into(),
            command_id: meta.id.into(),
            display_name: meta.label.into(),
            scope: BindingScope::Environment(SKETCH3_D_ENVIRONMENT),
            trigger: TriggerMode::PressOnce,
            default_chord: None,
        };
        Surface::Provided(vec![op])
    }

    fn command_bar_grammar(&self) -> Surface<CommandBarGrammar> {
        let meta = SKETCH3D_META[self.kind as usize];
        let aliases = meta.keywords.iter().map(|s| (*s).into()).collect();
        Surface::Provided(CommandBarGrammar {
            primary_word: meta.alias.into(),
            aliases,
            syntax: meta.syntax.into(),
            prompt_options: vec!["Done".into()],
        })
    }

    fn ui_panel_spec(&self) -> Surface<PropertyPanelSpec> {
        let meta = SKETCH3D_META[self.kind as usize];
        let mut spec = build_minimal_spec(meta);
        spec.command_id = meta.id.into();
        Surface::Provided(spec)
    }

    fn start_tool(&self, mode: ToolLaunchMode) -> Surface<Box<dyn InteractiveTool>> {
        Surface::Provided(Box::new(Sketch3DInteractiveTool::new(self.kind, mode)))
    }

    fn wire_handler(&self) -> Surface<Vec<WireEndpoint>> {
        let meta = SKETCH3D_META[self.kind as usize];
        let endpoint = WireEndpoint::host_command(meta.wire_method, meta.label);
        let endpoints = vec![endpoint];
        Surface::Provided(endpoints)
    }
}

fn build_minimal_spec(meta: Sketch3DMeta) -> PropertyPanelSpec {
    let mut spec = PropertyPanelSpec::new(meta.id, meta.label);
    let ctrl = PanelControlSpec::TextInput {
        id: "points".into(),
        label: "Points".into(),
        value: String::new(),
        required: false,
    };
    spec.sections.push(PanelSection {
        id: "sketch3d_inputs".into(),
        title: meta.label.into(),
        collapsed: false,
        controls: vec![ctrl],
    });
    spec
}

struct Sketch3DInteractiveTool {
    kind: Sketch3DCommandKind,
    mode: ToolLaunchMode,
    points: Vec<[f64; 3]>,
    radius_expr: Option<String>,
    plane: Option<String>,
    construction: bool,
    closed: bool,
    triad_delta: [f64; 3],
}

impl Sketch3DInteractiveTool {
    fn new(kind: Sketch3DCommandKind, mode: ToolLaunchMode) -> Self {
        Self {
            kind,
            mode,
            points: Vec::new(),
            radius_expr: None,
            plane: None,
            construction: false,
            closed: false,
            triad_delta: [0.0; 3],
        }
    }

    fn has_radius(&self) -> bool {
        self.radius_expr
            .as_ref()
            .is_some_and(|s| !s.trim().is_empty())
    }

    fn resolve_coord(&self, coord: &CommandCoord) -> [f64; 3] {
        if !coord.relative {
            return [coord.x, coord.y, coord.z];
        }
        let base = self.points.last().copied().unwrap_or([0.0; 3]);
        [base[0] + coord.x, base[1] + coord.y, base[2] + coord.z]
    }

    fn push_point(&mut self, pt: [f64; 3]) -> ToolStepOutcome {
        self.points.push(pt);
        let meta = SKETCH3D_META[self.kind as usize];
        let ready = meta.auto_commit_points == Some(self.points.len())
            || (self.kind == Sketch3DCommandKind::Circle
                && self.points.len() >= 2
                && self.has_radius());
        if ready {
            return ToolStepOutcome::Committed {
                message: meta.label.into(),
            };
        }
        ToolStepOutcome::Continue {
            prompt: meta.prompt.into(),
            message: Some(format!("Recorded point {}", self.points.len())),
        }
    }

    fn push_scalar(&mut self, value: f64) -> ToolStepOutcome {
        let meta = SKETCH3D_META[self.kind as usize];
        if !value.is_finite() || value <= REPL_SCALAR_MIN_TOL {
            let reason = format!(
                "{}: invalid value {value} (expected finite positive number)",
                meta.id
            );
            return ToolStepOutcome::Rejected { reason };
        }
        self.radius_expr = Some(format!("{value} cm"));
        if self.kind == Sketch3DCommandKind::Circle && !self.points.is_empty() {
            return ToolStepOutcome::Committed {
                message: meta.label.into(),
            };
        }
        self.continue_with(format!("Recorded value {value}"))
    }

    fn validate_enter(&self) -> Result<(), String> {
        let meta = SKETCH3D_META[self.kind as usize];
        let (id, label, min) = (meta.id, meta.label, meta.min_points);
        if !self.kind.accepts_repl_commit() {
            return Err(format!("{id}: use the {label} panel for interactive picks"));
        }
        let n = self.points.len();
        if n < min {
            return Err(format!("{id}: expected >= {min} 3D point(s), got {n}"));
        }
        if self.kind == Sketch3DCommandKind::Circle && !self.has_radius() {
            return Err(format!("{id}: missing radius (expected <x,y,z> <radius>)"));
        }
        Ok(())
    }

    fn apply_keyword(&mut self, kw: &str) -> ToolStepOutcome {
        let upper = kw.to_ascii_uppercase();
        match upper.as_str() {
            "DONE" => self.on_enter(),
            "CONSTRUCTION" => self.set_construction(!self.construction),
            "CLOSED" => self.set_closed(!self.closed),
            "XY" | "YZ" | "XZ" => self.set_plane(upper),
            _ => self.reject_token(kw),
        }
    }

    fn set_construction(&mut self, value: bool) -> ToolStepOutcome {
        self.construction = value;
        self.continue_with(format!("Construction = {value}"))
    }

    fn set_closed(&mut self, value: bool) -> ToolStepOutcome {
        self.closed = value;
        self.continue_with(format!("Closed = {value}"))
    }

    fn set_plane(&mut self, plane: String) -> ToolStepOutcome {
        let msg = format!("Plane = {plane}");
        self.plane = Some(plane);
        self.continue_with(msg)
    }

    fn reject_token(&self, kw: &str) -> ToolStepOutcome {
        let id = SKETCH3D_META[self.kind as usize].id;
        let reason =
            format!("{id}: unexpected token {kw:?} (expected 3D coordinate x,y,z or Done)");
        ToolStepOutcome::Rejected { reason }
    }

    fn continue_with(&self, msg: String) -> ToolStepOutcome {
        let prompt = SKETCH3D_META[self.kind as usize].prompt;
        ToolStepOutcome::Continue {
            prompt: prompt.into(),
            message: (!msg.is_empty()).then_some(msg),
        }
    }

    fn apply_radius_edit(&mut self, raw: &str) -> ToolStepOutcome {
        let trimmed = raw.trim();
        if trimmed.is_empty() {
            return ToolStepOutcome::Rejected {
                reason: format!(
                    "{}: empty radius (expected positive length)",
                    self.command_id()
                ),
            };
        }
        self.radius_expr = Some(trimmed.to_owned());
        self.continue_with(format!("Radius = {trimmed}"))
    }

    fn apply_points_edit(&mut self, value: &PanelValue) -> ToolStepOutcome {
        match value {
            PanelValue::Text(raw) => self.points = parse_semicolon_points(raw),
            PanelValue::Selection(refs) if refs.is_empty() => self.points.clear(),
            _ => {}
        }
        self.continue_with(format!("Points = {}", self.points.len()))
    }

    fn apply_triad_edit(&mut self, raw: &str) -> ToolStepOutcome {
        self.triad_delta = parse_csv_vec3(raw).unwrap_or([0.0; 3]);
        self.continue_with(format!("Triad = {raw}"))
    }
}

fn parse_semicolon_points(raw: &str) -> Vec<[f64; 3]> {
    let mut out = Vec::new();
    for entry in raw.split(';').filter(|s| !s.trim().is_empty()) {
        if let Some(pt) = parse_csv_vec3(entry) {
            out.push(pt);
        }
    }
    out
}

fn parse_csv_vec3(raw: &str) -> Option<[f64; 3]> {
    let nums: Vec<f64> = raw
        .split(',')
        .filter_map(|p| p.trim().parse::<f64>().ok())
        .filter(|v| v.is_finite())
        .collect();
    let [x, y, z] = nums.as_slice() else {
        return None;
    };
    Some([*x, *y, *z])
}

impl InteractiveTool for Sketch3DInteractiveTool {
    fn command_id(&self) -> &str {
        SKETCH3D_META[self.kind as usize].id
    }

    fn launch_mode(&self) -> ToolLaunchMode {
        self.mode
    }

    fn prompt(&self) -> &str {
        SKETCH3D_META[self.kind as usize].prompt
    }

    fn options(&self) -> &[&str] {
        match self.kind {
            Sketch3DCommandKind::Circle => &["Done", "Radius", "Plane", "Construction"],
            Sketch3DCommandKind::Spline | Sketch3DCommandKind::ControlPointSpline => {
                &["Done", "Closed", "Construction"]
            }
            k if k.accepts_repl_commit() => &["Done", "Construction"],
            _ => &[],
        }
    }

    fn panel_spec(&self) -> PropertyPanelSpec {
        let meta = SKETCH3D_META[self.kind as usize];
        let mut spec = build_minimal_spec(meta);
        spec.command_id = meta.id.into();
        spec
    }

    fn on_command_token(&mut self, token: &CommandToken) -> ToolStepOutcome {
        match token {
            CommandToken::Coord(c) => self.push_point(self.resolve_coord(c)),
            CommandToken::Value(v) => self.push_scalar(*v),
            CommandToken::Keyword(kw) => self.apply_keyword(kw),
        }
    }

    fn on_viewport_pick(&mut self, pick: ToolPick) -> ToolStepOutcome {
        let prompt = SKETCH3D_META[self.kind as usize].prompt;
        match pick {
            ToolPick::Point3D(pt) => self.push_point(pt),
            ToolPick::Point2D([x, y]) => self.push_point([x, y, 0.0]),
            ToolPick::Entity { .. } => ToolStepOutcome::Continue {
                prompt: prompt.into(),
                message: None,
            },
        }
    }

    fn on_panel_edit(&mut self, field_id: &str, value: PanelValue) -> ToolStepOutcome {
        match (field_id, &value) {
            ("construction", PanelValue::Toggle(b)) => self.set_construction(*b),
            ("closed", PanelValue::Toggle(b)) => self.set_closed(*b),
            ("radius", PanelValue::Expression(s) | PanelValue::Text(s)) => {
                self.apply_radius_edit(s)
            }
            ("plane", PanelValue::Choice(s) | PanelValue::Text(s)) => self.set_plane(s.clone()),
            ("triad_delta", PanelValue::Text(s)) => self.apply_triad_edit(s),
            ("points", _) => self.apply_points_edit(&value),
            _ => self.continue_with(String::new()),
        }
    }

    fn on_enter(&mut self) -> ToolStepOutcome {
        if let Err(reason) = self.validate_enter() {
            return ToolStepOutcome::Rejected { reason };
        }
        let label = SKETCH3D_META[self.kind as usize].label;
        ToolStepOutcome::Committed {
            message: label.into(),
        }
    }

    fn on_escape(&mut self) -> ToolStepOutcome {
        let label = SKETCH3D_META[self.kind as usize].label;
        ToolStepOutcome::Cancelled {
            message: format!("Cancelled {label}"),
        }
    }

    fn commit_values(&self) -> BTreeMap<String, PanelValue> {
        let pts = PanelValue::Text(encode_semicolon_points(&self.points));
        let mut out = BTreeMap::from([
            ("points".into(), pts),
            ("construction".into(), PanelValue::Toggle(self.construction)),
            ("closed".into(), PanelValue::Toggle(self.closed)),
        ]);
        if let Some(expr) = &self.radius_expr {
            out.insert("radius".into(), PanelValue::Expression(expr.clone()));
        }
        if let Some(plane) = &self.plane {
            out.insert("plane".into(), PanelValue::Choice(plane.clone()));
        }
        if let Some(delta) = triad_delta_value(self.triad_delta) {
            out.insert("triad_delta".into(), delta);
        }
        out
    }
}

fn triad_delta_value(delta: [f64; 3]) -> Option<PanelValue> {
    let [x, y, z] = delta;
    (delta != [0.0; 3]).then(|| PanelValue::Text(format!("{x},{y},{z}")))
}

fn encode_semicolon_points(points: &[[f64; 3]]) -> String {
    points
        .iter()
        .map(|p| format!("{},{},{}", p[0], p[1], p[2]))
        .collect::<Vec<_>>()
        .join(";")
}
