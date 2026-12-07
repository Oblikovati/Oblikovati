// SPDX-License-Identifier: GPL-2.0-only
//! Generic `PropertyPanelRenderer` driving Create & Edit feature panels from
//! `oblikovati_command_core::PropertyPanelSpec` with zero per-feature dialog structs.

mod controls;

use crate::dockable_lifecycle::{DockRegistry, DockableState};
use crate::dockable_window::DockableWindow;
use imgui::Ui;
use oblikovati_command_core::{
    CustomViewId, PanelControlSpec, PanelValue, PropertyPanelSpec, SelectorKind,
};

/// Stable ImGui window identity suffix so switching between Create/Edit feature specs preserves dock placement.
pub const GENERIC_PROPERTY_PANEL_ID: &str = "Properties###generic-property-panel";

/// Typed UI event emitted by [`PropertyPanelRenderer`] / [`GenericPropertyPanel`].
#[derive(Clone, Debug, PartialEq)]
pub enum PropertyPanelEvent {
    FieldChanged {
        field_id: String,
        value: PanelValue,
    },
    SelectorActivated {
        field_id: String,
        kind: SelectorKind,
    },
    PresetSelected(String),
    Apply,
    Ok,
    Cancel,
}

/// Optional callback invoked when a [`PanelControlSpec::CustomView`] is encountered.
pub type CustomViewDrawer<'a> = &'a mut dyn FnMut(&Ui, &CustomViewId);

/// Stateless ImGui renderer for any [`PropertyPanelSpec`].
pub struct PropertyPanelRenderer;

impl PropertyPanelRenderer {
    /// Render the interior controls, presets, diagnostics, and lifecycle actions of `spec`.
    pub fn draw_spec(
        ui: &Ui,
        spec: &mut PropertyPanelSpec,
        active_selector: &mut Option<String>,
        mut custom_drawer: Option<CustomViewDrawer<'_>>,
        events: &mut Vec<PropertyPanelEvent>,
    ) {
        controls::draw_presets(ui, &spec.presets, events);
        for section in &mut spec.sections {
            controls::draw_section(ui, section, active_selector, &mut custom_drawer, events);
        }
        let diagnostics = spec.validate();
        controls::draw_diagnostics(ui, &diagnostics);
        ui.separator();
        controls::draw_lifecycle_actions(ui, spec, &diagnostics, events);
    }
}

/// Dockable generic Property Panel owner registered with [`DockRegistry`].
#[derive(Default)]
pub struct GenericPropertyPanel {
    open: DockableState,
    spec: Option<PropertyPanelSpec>,
    active_selector: Option<String>,
    selected_preset: Option<String>,
}

impl DockableWindow for GenericPropertyPanel {}

impl GenericPropertyPanel {
    /// Register this dockable panel with the GUI-owned [`DockRegistry`].
    pub(crate) fn register_dockable(&self, registry: &mut DockRegistry) -> Result<(), String> {
        registry.register::<Self>(GENERIC_PROPERTY_PANEL_ID, &self.open)
    }

    /// Open (or replace) the panel with a fresh Create or Edit [`PropertyPanelSpec`].
    pub fn open(&mut self, spec: PropertyPanelSpec) {
        self.active_selector = first_selector_id(&spec);
        self.selected_preset = None;
        self.spec = Some(spec);
        self.open.set_open(true);
    }

    /// Synchronize the live [`PropertyPanelSpec`] from the owning tool without dropping dock placement.
    pub fn update_spec(&mut self, spec: PropertyPanelSpec) {
        if self
            .active_selector
            .as_deref()
            .is_none_or(|id| !spec_has_selector(&spec, id))
        {
            self.active_selector = first_selector_id(&spec);
        }
        self.spec = Some(spec);
        self.open.set_open(true);
    }

    /// Close the panel and clear the active specification.
    pub fn close(&mut self) {
        self.spec = None;
        self.active_selector = None;
        self.selected_preset = None;
        self.open.set_open(false);
    }

    pub fn is_open(&self) -> bool {
        self.open.is_open() && self.spec.is_some()
    }

    pub fn active_spec(&self) -> Option<&PropertyPanelSpec> {
        self.spec.as_ref()
    }

    pub fn active_selector(&self) -> Option<&str> {
        self.active_selector.as_deref()
    }

    pub fn set_active_selector(&mut self, id: Option<String>) {
        self.active_selector = id;
    }

    /// Attach a live diagnostic banner (e.g. rejected domain commit) onto the active spec.
    pub fn push_diagnostic(&mut self, diagnostic: oblikovati_foundation::Diagnostic) {
        if let Some(spec) = self.spec.as_mut() {
            spec.diagnostics.push(diagnostic);
        }
    }

    /// Programmatically apply a named preset to the active spec, returning emitted events.
    pub fn apply_preset(&mut self, preset_name: &str) -> Vec<PropertyPanelEvent> {
        let Some(spec) = self.spec.as_mut() else {
            return Vec::new();
        };
        let Some(preset) = spec.presets.iter().find(|p| p.name == preset_name).cloned() else {
            return Vec::new();
        };
        self.selected_preset = Some(preset.name.clone());
        let mut events = vec![PropertyPanelEvent::PresetSelected(preset.name)];
        for (field_id, value) in preset.values {
            if apply_value_to_spec(spec, &field_id, &value) {
                events.push(PropertyPanelEvent::FieldChanged { field_id, value });
            }
        }
        events
    }

    /// Programmatically edit one control value (used by headless tests and automation).
    pub fn edit_field(&mut self, field_id: &str, value: PanelValue) -> Option<PropertyPanelEvent> {
        let spec = self.spec.as_mut()?;
        if !apply_value_to_spec(spec, field_id, &value) {
            return None;
        }
        Some(PropertyPanelEvent::FieldChanged {
            field_id: field_id.to_owned(),
            value,
        })
    }

    /// Trigger `OK` when valid and allowed, returning `Some(PropertyPanelEvent::Ok)`.
    pub fn trigger_ok(&mut self) -> Option<PropertyPanelEvent> {
        let spec = self.spec.as_ref()?;
        (spec.actions.can_ok && spec.is_valid()).then_some(PropertyPanelEvent::Ok)
    }

    /// Trigger `Apply` when valid and allowed, returning `Some(PropertyPanelEvent::Apply)`.
    pub fn trigger_apply(&mut self) -> Option<PropertyPanelEvent> {
        let spec = self.spec.as_ref()?;
        (spec.actions.can_apply && spec.is_valid()).then_some(PropertyPanelEvent::Apply)
    }

    /// Trigger `Cancel` when allowed, closing the panel.
    pub fn trigger_cancel(&mut self) -> Option<PropertyPanelEvent> {
        let spec = self.spec.as_ref()?;
        if !spec.actions.can_cancel {
            return None;
        }
        self.close();
        Some(PropertyPanelEvent::Cancel)
    }

    /// Draw the dockable generic Property Panel inside an active ImGui frame.
    pub fn draw(
        &mut self,
        ui: &Ui,
        custom_drawer: Option<CustomViewDrawer<'_>>,
        events: &mut Vec<PropertyPanelEvent>,
    ) {
        if !self.open.is_open() {
            return;
        }
        let Some(spec) = self.spec.as_mut() else {
            self.open.set_open(false);
            return;
        };
        let title = format!("{}###generic-property-panel", spec.title);
        let _ = self.open.set_title(&title);
        let mut open = true;
        crate::widget_abi::window_size(ui, [310., 420.], imgui::Condition::FirstUseEver);
        Self::dockable_window(ui, &title, &mut open).build(|| {
            PropertyPanelRenderer::draw_spec(
                ui,
                spec,
                &mut self.active_selector,
                custom_drawer,
                events,
            );
        });
        if !open {
            self.close();
            events.push(PropertyPanelEvent::Cancel);
        }
    }
}

fn first_selector_id(spec: &PropertyPanelSpec) -> Option<String> {
    spec.sections
        .iter()
        .flat_map(|s| &s.controls)
        .find_map(|ctrl| match ctrl {
            PanelControlSpec::Selector { id, .. } => Some(id.clone()),
            _ => None,
        })
}

fn spec_has_selector(spec: &PropertyPanelSpec, target: &str) -> bool {
    spec.sections
        .iter()
        .flat_map(|s| &s.controls)
        .any(|ctrl| matches!(ctrl, PanelControlSpec::Selector { id, .. } if id == target))
}

fn apply_value_to_spec(spec: &mut PropertyPanelSpec, field_id: &str, value: &PanelValue) -> bool {
    spec.sections
        .iter_mut()
        .flat_map(|s| &mut s.controls)
        .any(|control| apply_value_to_control(control, field_id, value))
}

fn apply_value_to_control(
    control: &mut PanelControlSpec,
    field_id: &str,
    value: &PanelValue,
) -> bool {
    if apply_scalar_or_text_value(control, field_id, value) {
        return true;
    }
    apply_selection_or_toggle_value(control, field_id, value)
}

fn apply_scalar_or_text_value(
    control: &mut PanelControlSpec,
    field_id: &str,
    value: &PanelValue,
) -> bool {
    match (control, value) {
        (PanelControlSpec::QuantityInput { id, expression, .. }, PanelValue::Expression(expr))
            if id == field_id =>
        {
            *expression = expr.clone();
            true
        }
        (PanelControlSpec::EnumChoice { id, selected, .. }, PanelValue::Choice(choice))
            if id == field_id =>
        {
            *selected = choice.clone();
            true
        }
        (
            PanelControlSpec::TextInput {
                id, value: text, ..
            },
            PanelValue::Text(next),
        ) if id == field_id => {
            *text = next.clone();
            true
        }
        _ => false,
    }
}

fn apply_selection_or_toggle_value(
    control: &mut PanelControlSpec,
    field_id: &str,
    value: &PanelValue,
) -> bool {
    match (control, value) {
        (
            PanelControlSpec::Selector {
                id, selected_count, ..
            },
            PanelValue::Selection(items),
        ) if id == field_id => {
            *selected_count = items.len();
            true
        }
        (PanelControlSpec::Toggle { id, checked, .. }, PanelValue::Toggle(on))
            if id == field_id =>
        {
            *checked = *on;
            true
        }
        _ => false,
    }
}
