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
        Ok(())
    }

    pub(super) fn new_tool(
        kind: Sketch3DCommandKind,
        mode: ToolLaunchMode,
    ) -> Box<dyn InteractiveTool> {
        let tool = Sketch3DInteractiveTool {
            kind,
            mode,
            points: Vec::new(),
            scalar: None,
        };
        Box::new(tool)
    }
}

impl CommandSlice for Sketch3DCommandSlice {
    fn command_descriptor(&self) -> Surface<CommandDescriptor> {
        let meta = SKETCH3D_META[self.kind as usize];
        let mut desc = CommandDescriptor::builtin(meta.id, meta.label);
        desc.ribbon = PART_RIBBON;
        desc.tab = "3D Sketch".into();
        desc.category = "3D Sketch".into();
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
        let tool = Sketch3DInteractiveTool {
            kind: self.kind,
            mode,
            points: Vec::new(),
            scalar: None,
        };
        Surface::Provided(Box::new(tool))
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
    scalar: Option<f64>,
}

impl Sketch3DInteractiveTool {
    fn new(kind: Sketch3DCommandKind, mode: ToolLaunchMode) -> Self {
        Self {
            kind,
            mode,
            points: Vec::new(),
            scalar: None,
        }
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
            || (self.kind == Sketch3DCommandKind::Circle && self.scalar.is_some());
        if ready {
            return ToolStepOutcome::Committed {
                message: format!("Committed {}", meta.label),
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
            return ToolStepOutcome::Rejected {
                reason: format!(
                    "{}: invalid value {value} (expected finite positive number)",
                    meta.id
                ),
            };
        }
        self.scalar = Some(value);
        if self.kind == Sketch3DCommandKind::Circle && !self.points.is_empty() {
            return ToolStepOutcome::Committed {
                message: format!("Committed {}", meta.label),
            };
        }
        ToolStepOutcome::Continue {
            prompt: meta.prompt.into(),
            message: Some(format!("Recorded value {value}")),
        }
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
        if self.kind == Sketch3DCommandKind::Circle && self.scalar.is_none() {
            return Err(format!("{id}: missing radius (expected <x,y,z> <radius>)"));
        }
        Ok(())
    }
}

impl InteractiveTool for Sketch3DInteractiveTool {
    fn command_id(&self) -> &str {
        let idx = self.kind as usize;
        let meta = SKETCH3D_META
            .get(idx)
            .expect("Sketch3DCommandKind index within SKETCH3D_META");
        meta.id
    }

    fn launch_mode(&self) -> ToolLaunchMode {
        match self.mode {
            ToolLaunchMode::Create => ToolLaunchMode::Create,
            ToolLaunchMode::Edit { target_id } => ToolLaunchMode::Edit { target_id },
        }
    }

    fn prompt(&self) -> &str {
        let idx = self.kind as usize;
        let meta = SKETCH3D_META
            .get(idx)
            .expect("Sketch3DCommandKind index within SKETCH3D_META");
        meta.prompt
    }

    fn options(&self) -> &[&str] {
        if self.kind.accepts_repl_commit() {
            &["Done"]
        } else {
            &[]
        }
    }

    fn panel_spec(&self) -> PropertyPanelSpec {
        let meta = SKETCH3D_META[self.kind as usize];
        let mut spec = build_minimal_spec(meta);
        spec.command_id = meta.id.into();
        spec
    }

    fn on_command_token(&mut self, token: &CommandToken) -> ToolStepOutcome {
        let meta = SKETCH3D_META[self.kind as usize];
        match token {
            CommandToken::Coord(c) => self.push_point(self.resolve_coord(c)),
            CommandToken::Keyword(k) if k.eq_ignore_ascii_case("Done") => self.on_enter(),
            CommandToken::Value(v) => self.push_scalar(*v),
            CommandToken::Keyword(other) => ToolStepOutcome::Rejected {
                reason: format!(
                    "{}: unexpected token {other:?} (expected 3D coordinate x,y,z or Done)",
                    meta.id
                ),
            },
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

    fn on_panel_edit(&mut self, _field_id: &str, _value: PanelValue) -> ToolStepOutcome {
        let prompt = SKETCH3D_META[self.kind as usize].prompt;
        ToolStepOutcome::Continue {
            prompt: prompt.into(),
            message: None,
        }
    }

    fn on_enter(&mut self) -> ToolStepOutcome {
        if let Err(reason) = self.validate_enter() {
            return ToolStepOutcome::Rejected { reason };
        }
        let label = SKETCH3D_META[self.kind as usize].label;
        ToolStepOutcome::Committed {
            message: format!("Committed {label}"),
        }
    }

    fn on_escape(&mut self) -> ToolStepOutcome {
        let label = SKETCH3D_META[self.kind as usize].label;
        ToolStepOutcome::Cancelled {
            message: format!("Cancelled {label}"),
        }
    }

    fn commit_values(&self) -> BTreeMap<String, PanelValue> {
        let mut out = BTreeMap::new();
        let encoded = self
            .points
            .iter()
            .map(|p| format!("{},{},{}", p[0], p[1], p[2]))
            .collect::<Vec<_>>()
            .join(";");
        out.insert("points".into(), PanelValue::Text(encoded));
        if let Some(radius) = self.scalar {
            out.insert("radius".into(), PanelValue::Expression(radius.to_string()));
        }
        out
    }
}
