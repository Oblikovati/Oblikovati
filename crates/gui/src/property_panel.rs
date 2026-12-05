// SPDX-License-Identifier: GPL-2.0-only
//! Generic declarative `PropertyPanelRenderer` rendering Create and Edit Feature Properties
//! panels directly from `PropertyPanelSpec` (eliminating bespoke per-feature dialogs) (T10 #4273).

use oblikovati_command_core::{CustomViewId, PanelMode, PropertyControlSpec, PropertyPanelSpec};
use serde::{Deserialize, Serialize};

/// Rendered control entry emitted by `PropertyPanelRenderer`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct RenderedControl {
    pub id: String,
    pub label: String,
    pub widget_kind: String,
    pub display_value: String,
}

/// Rendered grouped section inside a declarative property panel.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct RenderedSection {
    pub title: String,
    pub collapsed: bool,
    pub controls: Vec<RenderedControl>,
}

/// Complete rendered snapshot of a `PropertyPanelSpec` ready for ImGui / AccessKit / tests.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct RenderedPropertyPanel {
    pub command_id: String,
    pub title: String,
    pub mode: PanelMode,
    pub sections: Vec<RenderedSection>,
    pub custom_view: Option<CustomViewId>,
    pub show_apply_and_new: bool,
    pub has_errors: bool,
    pub diagnostic_messages: Vec<String>,
}

/// Generic renderer converting ANY `PropertyPanelSpec` into a `RenderedPropertyPanel`.
pub struct PropertyPanelRenderer;

impl PropertyPanelRenderer {
    pub fn render(spec: &PropertyPanelSpec) -> RenderedPropertyPanel {
        let sections = spec
            .sections
            .iter()
            .map(|sec| RenderedSection {
                title: sec.title.clone(),
                collapsed: sec.collapsed_by_default,
                controls: sec.controls.iter().map(render_control).collect(),
            })
            .collect();
        let diagnostic_messages = spec
            .diagnostics
            .iter()
            .map(|d| format!("[{}] {}", d.code, d.message))
            .collect();
        RenderedPropertyPanel {
            command_id: spec.command_id.clone(),
            title: spec.title.clone(),
            mode: spec.mode,
            sections,
            custom_view: spec.custom_view.clone(),
            show_apply_and_new: spec.supports_apply_and_new && spec.mode == PanelMode::Create,
            has_errors: spec.has_errors(),
            diagnostic_messages,
        }
    }
}

fn render_control(ctrl: &PropertyControlSpec) -> RenderedControl {
    match ctrl {
        PropertyControlSpec::Selector {
            id,
            label,
            selected,
            ..
        } => RenderedControl {
            id: id.clone(),
            label: label.clone(),
            widget_kind: "selector".into(),
            display_value: format!("{} selected", selected.len()),
        },
        PropertyControlSpec::QuantityExpression {
            id,
            label,
            expression,
            ..
        } => RenderedControl {
            id: id.clone(),
            label: label.clone(),
            widget_kind: "quantity_expression".into(),
            display_value: expression.clone(),
        },
        PropertyControlSpec::EnumChoice {
            id,
            label,
            options,
            selected,
        } => RenderedControl {
            id: id.clone(),
            label: label.clone(),
            widget_kind: "enum_choice".into(),
            display_value: options.get(*selected).cloned().unwrap_or_default(),
        },
        PropertyControlSpec::Toggle { id, label, value } => RenderedControl {
            id: id.clone(),
            label: label.clone(),
            widget_kind: "toggle".into(),
            display_value: if *value { "true" } else { "false" }.into(),
        },
        PropertyControlSpec::Preset {
            id, label, active, ..
        } => RenderedControl {
            id: id.clone(),
            label: label.clone(),
            widget_kind: "preset".into(),
            display_value: active.clone().unwrap_or_default(),
        },
        PropertyControlSpec::Text { id, label, value } => RenderedControl {
            id: id.clone(),
            label: label.clone(),
            widget_kind: "text".into(),
            display_value: value.clone(),
        },
    }
}
