// SPDX-License-Identifier: GPL-2.0-only
//! Declarative headless `PropertyPanelSpec` and `InteractiveTool` contracts (ADR-0048).

use oblikovati_foundation::{Diagnostic, DomainError, FeatureId, ReferenceKey, Vec3};
use serde::{Deserialize, Serialize};

/// Registered custom view identifier for specialized non-generic editors.
#[derive(Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd, Serialize, Deserialize)]
pub enum CustomViewId {
    SketchRichText,
    AppearanceEditor,
    ThemeEditor,
    ModelStateTable,
    Custom(String),
}

/// Lifecycle mode of a declarative property panel.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub enum PanelMode {
    Create,
    Edit(FeatureId),
}

/// Typed control specification rendered generically by `oblikovati-gui`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum PropertyControlSpec {
    Selector {
        id: String,
        label: String,
        accepted_kinds: Vec<String>,
        min_count: usize,
        max_count: Option<usize>,
        selected: Vec<ReferenceKey>,
    },
    QuantityExpression {
        id: String,
        label: String,
        expression: String,
        unit: String,
        allow_parameter_menu: bool,
    },
    EnumChoice {
        id: String,
        label: String,
        options: Vec<String>,
        selected: usize,
    },
    Toggle {
        id: String,
        label: String,
        value: bool,
    },
    Preset {
        id: String,
        label: String,
        presets: Vec<String>,
        active: Option<String>,
    },
    Text {
        id: String,
        label: String,
        value: String,
    },
}

/// Grouped section of property panel controls.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct PropertySectionSpec {
    pub title: String,
    pub collapsed_by_default: bool,
    pub controls: Vec<PropertyControlSpec>,
}

/// Declarative, GUI-free description of a Create/Edit Feature Properties panel.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct PropertyPanelSpec {
    pub title: String,
    pub command_id: String,
    pub mode: PanelMode,
    pub sections: Vec<PropertySectionSpec>,
    pub supports_apply_and_new: bool,
    pub custom_view: Option<CustomViewId>,
    pub diagnostics: Vec<Diagnostic>,
}

impl PropertyPanelSpec {
    pub fn new(command_id: impl Into<String>, title: impl Into<String>, mode: PanelMode) -> Self {
        Self {
            title: title.into(),
            command_id: command_id.into(),
            mode,
            sections: Vec::new(),
            supports_apply_and_new: true,
            custom_view: None,
            diagnostics: Vec::new(),
        }
    }

    pub fn with_section(
        mut self,
        title: impl Into<String>,
        controls: Vec<PropertyControlSpec>,
    ) -> Self {
        self.sections.push(PropertySectionSpec {
            title: title.into(),
            collapsed_by_default: false,
            controls,
        });
        self
    }

    pub fn with_custom_view(mut self, view: CustomViewId) -> Self {
        self.custom_view = Some(view);
        self
    }

    pub fn has_errors(&self) -> bool {
        self.diagnostics.iter().any(Diagnostic::is_error)
    }
}

/// Parsed command-line token forwarded identically into `InteractiveTool`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum CommandToken {
    Word(String),
    CoordAbs(Vec3),
    CoordRel(Vec3),
    Quantity { value: f64, unit: Option<String> },
    OptionKeyword(String),
}

/// Unified input event driving an `InteractiveTool` from viewport picks, panel edits, or REPL tokens.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum ToolInput {
    ViewportPick(ReferenceKey),
    PanelFieldEdit { field: String, value: String },
    CommandToken(CommandToken),
    Confirm,
    Cancel,
}

/// Step outcome returned by `InteractiveTool::apply_input`.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub enum ToolStepOutcome {
    Continue {
        prompt: String,
        dimension_box_focused: bool,
    },
    Commit {
        summary: String,
    },
    Cancelled,
}

/// Stateful interactive tool driven identically by viewport picks, panel controls, and Command Bar.
pub trait InteractiveTool: Send {
    fn command_id(&self) -> &str;
    fn panel_spec(&self) -> PropertyPanelSpec;
    fn prompt(&self) -> &str;
    fn is_dimension_input_focused(&self) -> bool;
    fn apply_input(&mut self, input: ToolInput) -> Result<ToolStepOutcome, DomainError>;
}

#[cfg(test)]
mod tests {
    use super::*;
    use oblikovati_foundation::DiagnosticSeverity;

    #[test]
    fn property_panel_spec_tracks_controls_custom_views_and_diagnostics() {
        let mut spec = PropertyPanelSpec::new("Create.Extrude", "Extrude", PanelMode::Create)
            .with_section(
                "Input Geometry",
                vec![
                    PropertyControlSpec::Selector {
                        id: "profiles".into(),
                        label: "Profiles".into(),
                        accepted_kinds: vec!["SketchProfile".into()],
                        min_count: 1,
                        max_count: None,
                        selected: vec![],
                    },
                    PropertyControlSpec::QuantityExpression {
                        id: "distance".into(),
                        label: "Distance".into(),
                        expression: "10 mm".into(),
                        unit: "mm".into(),
                        allow_parameter_menu: true,
                    },
                ],
            )
            .with_custom_view(CustomViewId::SketchRichText);
        assert!(!spec.has_errors());
        assert_eq!(spec.sections.len(), 1);
        assert_eq!(spec.custom_view, Some(CustomViewId::SketchRichText));
        spec.diagnostics.push(Diagnostic::new(
            DiagnosticSeverity::Error,
            "E01",
            "profiles",
            "select at least one profile",
        ));
        assert!(spec.has_errors());
    }
}
