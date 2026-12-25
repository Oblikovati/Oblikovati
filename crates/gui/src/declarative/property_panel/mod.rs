// SPDX-License-Identifier: GPL-2.0-only
//! Generic `PropertyPanelRenderer` driving Create & Edit feature panels from
//! `oblikovati_command_core::PropertyPanelSpec` with zero per-feature dialog structs.

mod controls;
mod diagnostics;
mod inputs;
mod table;
mod values;

#[cfg(test)]
pub(crate) use inputs::fitted_width;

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
    /// Enter in a field of a panel that can be accepted. A sketch tool uses Enter for its sizes,
    /// thus the host decides if it is OK.
    Confirm,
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
        let diagnostics = spec.validate();
        // A long panel scrolls above its buttons, thus the user always sees OK and Cancel.
        let spacing = ui.clone_style().item_spacing[1];
        let reasons = diagnostics::diagnostics_height(ui, &diagnostics);
        let buttons = ui.frame_height() + 2.0 * spacing + reasons;
        crate::widget_abi::scrolling_fields(ui, c"##panel-fields", buttons, || {
            controls::draw_presets(ui, &spec.presets, events);
            let mut sections = std::mem::take(&mut spec.sections);
            for section in &mut sections {
                controls::draw_section(
                    ui,
                    section,
                    &inputs::FieldStates::of(spec),
                    active_selector,
                    &mut custom_drawer,
                    events,
                );
            }
            spec.sections = sections;
        });
        diagnostics::draw_diagnostics(ui, &diagnostics);
        ui.separator();
        controls::draw_lifecycle_actions(ui, spec, &diagnostics, events);
    }
}

/// The distance of a new panel from the corner of the document area.
const DOCUMENT_MARGIN: f32 = 8.0;

/// Dockable generic Property Panel owner registered with [`DockRegistry`].
#[derive(Default)]
pub struct GenericPropertyPanel {
    open: DockableState,
    spec: Option<PropertyPanelSpec>,
    active_selector: Option<String>,
    selected_preset: Option<String>,
    first_corner: Option<[f32; 2]>,
    /// The state of the Preview box; a panel that makes no feature has none.
    preview: Option<bool>,
}

impl DockableWindow for GenericPropertyPanel {}

impl GenericPropertyPanel {
    /// Register this dockable panel with the GUI-owned [`DockRegistry`].
    pub(crate) fn register_dockable(&self, registry: &mut DockRegistry) -> Result<(), String> {
        registry.register::<Self>(GENERIC_PROPERTY_PANEL_ID, &self.open)
    }

    /// Give the corner of the document area. A panel that has no position yet opens there, thus it
    /// does not cover the ribbon and the Model Browser.
    pub(crate) fn set_document_corner(&mut self, corner: [f32; 2]) {
        self.first_corner = Some(corner.map(|value| value + DOCUMENT_MARGIN));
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
        self.preview = None;
        self.spec = Some(spec);
        self.open.set_open(true);
    }

    /// Give the open panel a Preview box. It starts on, and then the user has control of it.
    ///
    /// # Example
    /// ```
    /// use oblikovati_gui::GenericPropertyPanel;
    /// let mut panel = GenericPropertyPanel::default();
    /// assert!(!panel.shows_preview());
    /// panel.offer_preview();
    /// assert!(panel.shows_preview());
    /// ```
    pub fn offer_preview(&mut self) {
        self.preview.get_or_insert(true);
    }

    /// Whether the user wants to see the result in the view before OK.
    pub fn shows_preview(&self) -> bool {
        self.preview == Some(true)
    }

    /// Return the currently loaded [`PropertyPanelSpec`], if any.
    ///
    /// # Example
    /// ```
    /// use oblikovati_command_core::PropertyPanelSpec;
    /// use oblikovati_gui::GenericPropertyPanel;
    /// let mut panel = GenericPropertyPanel::default();
    /// assert!(panel.spec().is_none());
    /// panel.open(PropertyPanelSpec::new("Part.Extrude", "Extrude"));
    /// assert_eq!(panel.spec().map(|s| s.title.as_str()), Some("Extrude"));
    /// ```
    pub fn spec(&self) -> Option<&PropertyPanelSpec> {
        self.spec.as_ref()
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

    /// Give the values that the empty fields have now, such as a size that follows the pointer.
    ///
    /// # Example
    /// ```
    /// use oblikovati_command_core::PropertyPanelSpec;
    /// use oblikovati_gui::GenericPropertyPanel;
    /// let mut panel = GenericPropertyPanel::default();
    /// panel.open(PropertyPanelSpec::new("Sketch.Rectangle", "Two Point Rectangle"));
    /// panel.show_live_values([("primary".to_owned(), "6.000 mm".to_owned())].into());
    /// assert_eq!(panel.spec().unwrap().live_values["primary"], "6.000 mm");
    /// ```
    pub fn show_live_values(&mut self, values: std::collections::BTreeMap<String, String>) {
        if let Some(spec) = self.spec.as_mut() {
            spec.live_values = values;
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
        if !values::apply_value_to_spec(spec, field_id, &value) {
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
        let (window, size) = window_for(spec);
        let title = format!("{}###{window}", spec.title);
        let _ = self.open.set_title(&title);
        let mut open = true;
        crate::widget_abi::window_size(ui, size, imgui::Condition::FirstUseEver);
        if let Some(corner) = self.first_corner {
            crate::widget_abi::window_position(ui, corner, imgui::Condition::FirstUseEver);
        }
        let sel = &mut self.active_selector;
        let preview = &mut self.preview;
        Self::dockable_window(ui, &title, &mut open).build(|| {
            if let Some(shown) = preview {
                controls::draw_preview_switch(ui, shown);
            }
            PropertyPanelRenderer::draw_spec(ui, spec, sel, custom_drawer, events);
        });
        open
    }
}

/// A table needs more room, and the user can give its window a size of its own.
fn window_for(spec: &PropertyPanelSpec) -> (&'static str, [f32; 2]) {
    let mut controls = spec.sections.iter().flat_map(|section| &section.controls);
    let has_table = controls.any(|control| matches!(control, PanelControlSpec::Table { .. }));
    match has_table && !spec.has_small_tables {
        true => ("table-property-panel", [720., 560.]),
        false => ("generic-property-panel", [310., 420.]),
    }
}

fn apply_preset_values(
    spec: &mut PropertyPanelSpec,
    values: Vec<(String, PanelValue)>,
    events: &mut Vec<PropertyPanelEvent>,
) {
    let changed = values.into_iter().filter_map(|(field_id, value)| {
        values::apply_value_to_spec(spec, &field_id, &value)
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
