// SPDX-License-Identifier: GPL-2.0-only
//! Vertical `CommandSlice` registration and interactive REPL tool for 3D Sketch commands (#4303).

use super::sketch3d_meta::{Sketch3DMeta, meta_for};
use oblikovati_api::types::{LARGE_ICON_BUTTON, PART_RIBBON, SKETCH3_D_ENVIRONMENT};
use oblikovati_command_core::{
    BindableOperation, BindingError, BindingScope, CommandAvailability, CommandBarGrammar,
    CommandCatalog, CommandCoord, CommandDescriptor, CommandError, CommandRepl, CommandSlice,
    CommandToken, InteractiveTool, KeyboardRouter, PanelControlSpec, PanelSection, PanelValue,
    PropertyPanelSpec, Surface, ToolLaunchMode, ToolPick, ToolStepOutcome, TriggerMode,
    WireEndpoint,
};
use std::collections::BTreeMap;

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
}

/// Vertical [`CommandSlice`] wrapper for one [`Sketch3DCommandKind`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Sketch3DCommandSlice {
    kind: Sketch3DCommandKind,
}

impl Sketch3DCommandSlice {
    pub(super) const fn new(kind: Sketch3DCommandKind) -> Self {
        Self { kind }
    }

    pub(super) fn register_slices(catalog: &mut CommandCatalog) -> Result<(), CommandError> {
        for &kind in Sketch3DCommandKind::ALL {
            catalog.register_slice(&Self::new(kind))?;
        }
        Ok(())
    }

    pub(super) fn register_tool_factories(repl: &mut CommandRepl) {
        for &kind in Sketch3DCommandKind::ALL {
            let meta = meta_for(kind);
            repl.register_tool_factory(meta.id, move || {
                Box::new(Sketch3DInteractiveTool::new(kind, ToolLaunchMode::Create))
            });
        }
    }

    pub(super) fn register_bindings(router: &mut KeyboardRouter) -> Result<(), BindingError> {
        for &kind in Sketch3DCommandKind::ALL {
            router.register_slice(&Self::new(kind))?;
        }
        Ok(())
    }

    pub(super) fn start_by_id(
        command_id: &str,
        mode: ToolLaunchMode,
    ) -> Option<Box<dyn InteractiveTool>> {
        let trimmed = command_id.trim();
        for &kind in Sketch3DCommandKind::ALL {
            let meta = meta_for(kind);
            if meta.id.eq_ignore_ascii_case(trimmed)
                || meta.alias.eq_ignore_ascii_case(trimmed)
                || meta
                    .keywords
                    .iter()
                    .any(|k| k.eq_ignore_ascii_case(trimmed))
            {
                return Some(Box::new(Sketch3DInteractiveTool::new(kind, mode)));
            }
        }
        None
    }
}

impl CommandSlice for Sketch3DCommandSlice {
    fn command_descriptor(&self) -> Surface<CommandDescriptor> {
        let meta = meta_for(self.kind);
        let mut desc = CommandDescriptor::builtin(meta.id, meta.label);
        desc.ribbon = PART_RIBBON;
        desc.tab = "3D Sketch".into();
        desc.category = "3D Sketch".into();
        desc.alias = meta.alias.into();
        desc.button_style = LARGE_ICON_BUTTON;
        desc.availability = CommandAvailability::RequiresActiveDocument;
        desc.tooltip_title = meta.label.into();
        desc.keywords = meta.keywords.iter().map(|s| (*s).into()).collect();
        Surface::Provided(desc)
    }

    fn bindable_operations(&self) -> Surface<Vec<BindableOperation>> {
        let meta = meta_for(self.kind);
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
        let meta = meta_for(self.kind);
        let aliases = meta.keywords.iter().map(|s| (*s).into()).collect();
        Surface::Provided(CommandBarGrammar {
            primary_word: meta.alias.into(),
            aliases,
            syntax: meta.syntax.into(),
            prompt_options: vec!["Done".into()],
        })
    }

    fn ui_panel_spec(&self) -> Surface<PropertyPanelSpec> {
        let meta = meta_for(self.kind);
        Surface::Provided(build_minimal_spec(meta))
    }

    fn start_tool(&self, mode: ToolLaunchMode) -> Surface<Box<dyn InteractiveTool>> {
        let tool = Sketch3DInteractiveTool::new(self.kind, mode);
        Surface::Provided(Box::new(tool))
    }

    fn wire_handler(&self) -> Surface<Vec<WireEndpoint>> {
        let meta = meta_for(self.kind);
        let endpoint = WireEndpoint::host_command(meta.wire_method, meta.label);
        Surface::Provided(vec![endpoint])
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
}

impl Sketch3DInteractiveTool {
    fn new(kind: Sketch3DCommandKind, mode: ToolLaunchMode) -> Self {
        Self {
            kind,
            mode,
            points: Vec::new(),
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
        let meta = meta_for(self.kind);
        if meta.auto_commit_points == Some(self.points.len()) {
            return ToolStepOutcome::Committed {
                message: format!("Committed {}", meta.label),
            };
        }
        ToolStepOutcome::Continue {
            prompt: meta.prompt.into(),
            message: Some(format!("Recorded point {}", self.points.len())),
        }
    }
}

impl InteractiveTool for Sketch3DInteractiveTool {
    fn command_id(&self) -> &str {
        meta_for(self.kind).id
    }

    fn launch_mode(&self) -> ToolLaunchMode {
        self.mode
    }

    fn prompt(&self) -> &str {
        meta_for(self.kind).prompt
    }

    fn options(&self) -> &[&str] {
        &["Done"]
    }

    fn panel_spec(&self) -> PropertyPanelSpec {
        build_minimal_spec(meta_for(self.kind))
    }

    fn on_command_token(&mut self, token: &CommandToken) -> ToolStepOutcome {
        match token {
            CommandToken::Coord(c) => self.push_point(self.resolve_coord(c)),
            CommandToken::Keyword(k) if k.eq_ignore_ascii_case("Done") => self.on_enter(),
            CommandToken::Value(v) => ToolStepOutcome::Continue {
                prompt: meta_for(self.kind).prompt.into(),
                message: Some(format!("Recorded value {v}")),
            },
            CommandToken::Keyword(other) => ToolStepOutcome::Rejected {
                reason: format!(
                    "{}: unexpected token {other:?} (expected 3D coordinate x,y,z or Done)",
                    meta_for(self.kind).id
                ),
            },
        }
    }

    fn on_viewport_pick(&mut self, pick: ToolPick) -> ToolStepOutcome {
        match pick {
            ToolPick::Point3D(pt) => self.push_point(pt),
            ToolPick::Point2D([x, y]) => self.push_point([x, y, 0.0]),
            ToolPick::Entity { .. } => ToolStepOutcome::Continue {
                prompt: meta_for(self.kind).prompt.into(),
                message: None,
            },
        }
    }

    fn on_panel_edit(&mut self, _field_id: &str, _value: PanelValue) -> ToolStepOutcome {
        ToolStepOutcome::Continue {
            prompt: meta_for(self.kind).prompt.into(),
            message: None,
        }
    }

    fn on_enter(&mut self) -> ToolStepOutcome {
        let meta = meta_for(self.kind);
        if self.points.len() < meta.min_points {
            return ToolStepOutcome::Rejected {
                reason: format!(
                    "{}: expected >= {} 3D point(s), got {}",
                    meta.id,
                    meta.min_points,
                    self.points.len()
                ),
            };
        }
        ToolStepOutcome::Committed {
            message: format!("Committed {}", meta.label),
        }
    }

    fn on_escape(&mut self) -> ToolStepOutcome {
        let label = meta_for(self.kind).label;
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
        out
    }
}
