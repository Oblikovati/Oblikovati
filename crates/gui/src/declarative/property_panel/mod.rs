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
    ///
    /// # Example
    /// ```no_run
    /// # use oblikovati_command_core::PropertyPanelSpec;
    /// # use oblikovati_gui::{PropertyPanelEvent, PropertyPanelRenderer};
    /// # fn render(ui: &imgui::Ui) {
    /// let mut spec = PropertyPanelSpec::new("Part.Extrude", "Extrude");
    /// let mut active_selector = None;
    /// let mut events: Vec<PropertyPanelEvent> = Vec::new();
    /// PropertyPanelRenderer::draw_spec(ui, &mut spec, &mut active_selector, None, &mut events);
    /// # }
    /// ```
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
    ///
    /// # Example
    /// ```
    /// use oblikovati_command_core::PropertyPanelSpec;
    /// use oblikovati_gui::GenericPropertyPanel;
    /// let mut panel = GenericPropertyPanel::default();
    /// panel.open(PropertyPanelSpec::new("Part.Extrude", "Extrude"));
    /// assert!(panel.is_open());
    /// ```
    pub fn open(&mut self, spec: PropertyPanelSpec) {
        self.active_selector = first_selector_id(&spec);
        self.selected_preset = None;
        self.spec = Some(spec);
        self.open.set_open(true);
    }

    /// Synchronize the live [`PropertyPanelSpec`] from the owning tool without dropping dock placement.
    ///
    /// # Example
    /// ```
    /// use oblikovati_command_core::PropertyPanelSpec;
    /// use oblikovati_gui::GenericPropertyPanel;
    /// let mut panel = GenericPropertyPanel::default();
    /// panel.update_spec(PropertyPanelSpec::new("Part.Extrude", "Extrude"));
    /// assert!(panel.is_open());
    /// ```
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
    ///
    /// # Example
    /// ```
    /// use oblikovati_command_core::PropertyPanelSpec;
    /// use oblikovati_gui::GenericPropertyPanel;
    /// let mut panel = GenericPropertyPanel::default();
    /// panel.open(PropertyPanelSpec::new("Part.Extrude", "Extrude"));
    /// panel.close();
    /// assert!(!panel.is_open());
    /// ```
    pub fn close(&mut self) {
        self.spec = None;
        self.active_selector = None;
        self.selected_preset = None;
        self.open.set_open(false);
    }

    /// Return whether the property panel is currently open with an active spec.
    ///
    /// # Example
    /// ```
    /// use oblikovati_gui::GenericPropertyPanel;
    /// let panel = GenericPropertyPanel::default();
    /// assert!(!panel.is_open());
    /// ```
    pub fn is_open(&self) -> bool {
        self.open.is_open() && self.spec.is_some()
    }

    /// Return the currently loaded [`PropertyPanelSpec`], if any.
    ///
    /// # Example
    /// ```
    /// use oblikovati_gui::GenericPropertyPanel;
    /// let panel = GenericPropertyPanel::default();
    /// assert!(panel.active_spec().is_none());
    /// ```
    pub fn active_spec(&self) -> Option<&PropertyPanelSpec> {
        self.spec.as_ref()
    }

    /// Return the currently active viewport selector field ID, if any.
    ///
    /// # Example
    /// ```
    /// use oblikovati_gui::GenericPropertyPanel;
    /// let panel = GenericPropertyPanel::default();
    /// assert_eq!(panel.active_selector(), None);
    /// ```
    pub fn active_selector(&self) -> Option<&str> {
        self.active_selector.as_deref()
    }

    /// Set or clear the active viewport selector field ID.
    ///
    /// # Example
    /// ```
    /// use oblikovati_gui::GenericPropertyPanel;
    /// let mut panel = GenericPropertyPanel::default();
    /// panel.set_active_selector(Some("profile".into()));
    /// assert_eq!(panel.active_selector(), Some("profile"));
    /// ```
    pub fn set_active_selector(&mut self, id: Option<String>) {
        self.active_selector = id;
    }

    /// Attach a live diagnostic banner (e.g. rejected domain commit) onto the active spec.
    ///
    /// # Example
    /// ```
    /// use oblikovati_command_core::PropertyPanelSpec;
    /// use oblikovati_foundation::{Diagnostic, Severity};
    /// use oblikovati_gui::GenericPropertyPanel;
    /// let mut panel = GenericPropertyPanel::default();
    /// panel.open(PropertyPanelSpec::new("Part.Extrude", "Extrude"));
    /// panel.push_diagnostic(Diagnostic::new(Severity::Error, "validation", "Zero depth"));
    /// assert_eq!(panel.active_spec().unwrap().diagnostics.len(), 1);
    /// ```
    pub fn push_diagnostic(&mut self, diagnostic: oblikovati_foundation::Diagnostic) {
        if let Some(spec) = self.spec.as_mut() {
            controls::push_unique_diagnostic(spec, diagnostic);
        }
    }

    /// Clear transient diagnostics on the active spec so fixed edits re-enable `OK`/`Apply`.
    ///
    /// # Example
    /// ```
    /// use oblikovati_command_core::PropertyPanelSpec;
    /// use oblikovati_foundation::{Diagnostic, Severity};
    /// use oblikovati_gui::GenericPropertyPanel;
    /// let mut panel = GenericPropertyPanel::default();
    /// panel.open(PropertyPanelSpec::new("Part.Extrude", "Extrude"));
    /// panel.push_diagnostic(Diagnostic::new(Severity::Error, "validation", "Zero depth"));
    /// panel.clear_diagnostics();
    /// assert!(panel.active_spec().unwrap().diagnostics.is_empty());
    /// ```
    pub fn clear_diagnostics(&mut self) {
        if let Some(spec) = self.spec.as_mut() {
            spec.diagnostics.clear();
        }
    }

    /// Programmatically apply a named preset to the active spec, returning emitted events.
    ///
    /// # Example
    /// ```
    /// use oblikovati_gui::GenericPropertyPanel;
    /// let mut panel = GenericPropertyPanel::default();
    /// assert!(panel.apply_preset("Default").is_empty());
    /// ```
    pub fn apply_preset(&mut self, preset_name: &str) -> Vec<PropertyPanelEvent> {
        let Some(spec) = self.spec.as_mut() else {
            return Vec::new();
        };
        let Some(preset) = spec.presets.iter().find(|p| p.name == preset_name).cloned() else {
            return Vec::new();
        };
        self.selected_preset = Some(preset.name.clone());
        let mut events = vec![PropertyPanelEvent::PresetSelected(preset.name)];
        apply_preset_values(spec, preset.values, &mut events);
        events
    }

    /// Programmatically edit one control value (used by headless tests and automation).
    ///
    /// # Example
    /// ```
    /// use oblikovati_command_core::PanelValue;
    /// use oblikovati_gui::GenericPropertyPanel;
    /// let mut panel = GenericPropertyPanel::default();
    /// assert!(panel.edit_field("distance", PanelValue::Expression("10 mm".into())).is_none());
    /// ```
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
    ///
    /// # Example
    /// ```
    /// use oblikovati_command_core::PropertyPanelSpec;
    /// use oblikovati_gui::{GenericPropertyPanel, PropertyPanelEvent};
    /// let mut panel = GenericPropertyPanel::default();
    /// panel.open(PropertyPanelSpec::new("Part.Extrude", "Extrude"));
    /// assert_eq!(panel.trigger_ok(), Some(PropertyPanelEvent::Ok));
    /// ```
    pub fn trigger_ok(&mut self) -> Option<PropertyPanelEvent> {
        let spec = self.spec.as_ref()?;
        (spec.actions.can_ok && spec.is_valid()).then_some(PropertyPanelEvent::Ok)
    }

    /// Trigger `Apply` when valid and allowed, returning `Some(PropertyPanelEvent::Apply)`.
    ///
    /// # Example
    /// ```
    /// use oblikovati_command_core::PropertyPanelSpec;
    /// use oblikovati_gui::{GenericPropertyPanel, PropertyPanelEvent};
    /// let mut panel = GenericPropertyPanel::default();
    /// panel.open(PropertyPanelSpec::new("Part.Extrude", "Extrude"));
    /// assert_eq!(panel.trigger_apply(), Some(PropertyPanelEvent::Apply));
    /// ```
    pub fn trigger_apply(&mut self) -> Option<PropertyPanelEvent> {
        let spec = self.spec.as_ref()?;
        (spec.actions.can_apply && spec.is_valid()).then_some(PropertyPanelEvent::Apply)
    }

    /// Trigger `Cancel` when allowed, closing the panel.
    ///
    /// # Example
    /// ```
    /// use oblikovati_command_core::PropertyPanelSpec;
    /// use oblikovati_gui::{GenericPropertyPanel, PropertyPanelEvent};
    /// let mut panel = GenericPropertyPanel::default();
    /// panel.open(PropertyPanelSpec::new("Part.Extrude", "Extrude"));
    /// assert_eq!(panel.trigger_cancel(), Some(PropertyPanelEvent::Cancel));
    /// assert!(!panel.is_open());
    /// ```
    pub fn trigger_cancel(&mut self) -> Option<PropertyPanelEvent> {
        let spec = self.spec.as_ref()?;
        if !spec.actions.can_cancel {
            return None;
        }
        self.close();
        Some(PropertyPanelEvent::Cancel)
    }

    /// Draw the dockable generic Property Panel inside an active ImGui frame.
    ///
    /// # Example
    /// ```no_run
    /// # use oblikovati_gui::{GenericPropertyPanel, PropertyPanelEvent};
    /// # fn render(ui: &imgui::Ui) {
    /// let mut panel = GenericPropertyPanel::default();
    /// let mut events: Vec<PropertyPanelEvent> = Vec::new();
    /// panel.draw(ui, None, &mut events);
    /// # }
    /// ```
    pub fn draw(
        &mut self,
        ui: &Ui,
        custom_drawer: Option<CustomViewDrawer<'_>>,
        events: &mut Vec<PropertyPanelEvent>,
    ) {
        if !self.open.is_open() {
            return;
        }
        if !self.render_active_spec(ui, custom_drawer, events) {
            self.close();
            events.push(PropertyPanelEvent::Cancel);
        }
    }

    fn render_active_spec(
        &mut self,
        ui: &Ui,
        custom_drawer: Option<CustomViewDrawer<'_>>,
        events: &mut Vec<PropertyPanelEvent>,
    ) -> bool {
        let Some(spec) = self.spec.as_mut() else {
            self.open.set_open(false);
            return true;
        };
        let title = format!("{}###generic-property-panel", spec.title);
        let _ = self.open.set_title(&title);
        let mut open = true;
        crate::widget_abi::window_size(ui, [310., 420.], imgui::Condition::FirstUseEver);
        let sel = &mut self.active_selector;
        Self::dockable_window(ui, &title, &mut open).build(|| {
            crate::accessibility::record_current_window(
                ui,
                crate::GuiAccessibleRole::Dialog,
                &spec.title,
            );
            PropertyPanelRenderer::draw_spec(ui, spec, sel, custom_drawer, events);
        });
        open
    }
}

fn apply_preset_values(
    spec: &mut PropertyPanelSpec,
    values: Vec<(String, PanelValue)>,
    events: &mut Vec<PropertyPanelEvent>,
) {
    let changed = values.into_iter().filter_map(|(field_id, value)| {
        apply_value_to_spec(spec, &field_id, &value)
            .then_some(PropertyPanelEvent::FieldChanged { field_id, value })
    });
    events.extend(changed);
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
    apply_quantity(control, field_id, value)
        || apply_choice(control, field_id, value)
        || apply_text_value(control, field_id, value)
        || apply_selection(control, field_id, value)
        || apply_toggle(control, field_id, value)
}

fn apply_quantity(control: &mut PanelControlSpec, field_id: &str, value: &PanelValue) -> bool {
    let PanelControlSpec::QuantityInput { id, expression, .. } = control else {
        return false;
    };
    let PanelValue::Expression(expr) = value else {
        return false;
    };
    if id != field_id {
        return false;
    }
    *expression = expr.clone();
    true
}

fn apply_choice(control: &mut PanelControlSpec, field_id: &str, value: &PanelValue) -> bool {
    let PanelControlSpec::EnumChoice { id, selected, .. } = control else {
        return false;
    };
    let PanelValue::Choice(choice) = value else {
        return false;
    };
    if id != field_id {
        return false;
    }
    *selected = choice.clone();
    true
}

fn apply_text_value(control: &mut PanelControlSpec, field_id: &str, value: &PanelValue) -> bool {
    let PanelControlSpec::TextInput {
        id, value: text, ..
    } = control
    else {
        return false;
    };
    let PanelValue::Text(next) = value else {
        return false;
    };
    if id != field_id {
        return false;
    }
    *text = next.clone();
    true
}

fn apply_selection(control: &mut PanelControlSpec, field_id: &str, value: &PanelValue) -> bool {
    let PanelControlSpec::Selector {
        id, selected_count, ..
    } = control
    else {
        return false;
    };
    let PanelValue::Selection(items) = value else {
        return false;
    };
    if id != field_id {
        return false;
    }
    *selected_count = items.len();
    true
}

fn apply_toggle(control: &mut PanelControlSpec, field_id: &str, value: &PanelValue) -> bool {
    let PanelControlSpec::Toggle { id, checked, .. } = control else {
        return false;
    };
    let PanelValue::Toggle(on) = value else {
        return false;
    };
    if id != field_id {
        return false;
    }
    *checked = *on;
    true
}
