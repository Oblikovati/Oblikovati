// SPDX-License-Identifier: GPL-2.0-only
//! Generic `PropertyPanelRenderer` driving Create & Edit feature panels from
//! `oblikovati_command_core::PropertyPanelSpec` with zero per-feature dialog structs.

mod choices;
mod controls;
pub(super) mod diagnostics;
mod icons;
mod inputs;
mod layout_norm;
mod pages;
mod parameter_menu;
mod preset_row;
mod recent_values;
mod renderer;
mod table;
mod triggers;
mod values;

#[cfg(test)]
pub(crate) use inputs::fitted_width;
pub use renderer::PropertyPanelRenderer;

use crate::declarative::panel_presets::PresetAction;
use crate::dockable_lifecycle::{DockRegistry, DockableState};
use crate::dockable_window::DockableWindow;
use imgui::Ui;
use oblikovati_command_core::{CustomViewId, PanelValue, PropertyPanelSpec, SelectorKind};
use oblikovati_foundation::{Diagnostic, Severity};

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
    Preset(PresetAction),
    /// The user wants a choice field as a list, or as a row of icons. The panel keeps it.
    SelectorStyle {
        field_id: String,
        is_list: bool,
    },
    /// Show the table with the parameters of the document.
    OpenParameters,
    Apply,
    Ok,
    /// Enter in a field of a panel that can be accepted. A sketch tool uses Enter for its sizes,
    /// thus the host decides if it is OK.
    Confirm,
    Cancel,
}

impl PropertyPanelEvent {
    fn accepts(&self) -> bool {
        matches!(self, Self::Ok | Self::Apply | Self::Confirm)
    }

    fn changed(field: &str, value: PanelValue) -> Self {
        Self::FieldChanged {
            field_id: field.to_owned(),
            value,
        }
    }
}

/// Optional callback invoked when a [`PanelControlSpec::CustomView`] is encountered.
pub type CustomViewDrawer<'a> = &'a mut dyn FnMut(&Ui, &CustomViewId);

/// The code of the reason that [`GenericPropertyPanel::set_refusal`] gives.
const REFUSED_INPUT: &str = "panel.refused";

/// The distance of a new panel from the corner of the document area.
const DOCUMENT_MARGIN: f32 = 8.0;

/// Dockable generic Property Panel owner registered with [`DockRegistry`].
#[derive(Default)]
pub struct GenericPropertyPanel {
    open: DockableState,
    spec: Option<PropertyPanelSpec>,
    active_selector: Option<String>,
    presets: preset_row::PresetControls,
    first_corner: Option<[f32; 2]>,
    bounds: Option<[[f32; 2]; 2]>,
    /// The state of the Preview box; a panel that makes no feature has none.
    preview: Option<bool>,
    /// The choice fields that the user wants as a list, in the panels of all features.
    list_fields: std::collections::BTreeSet<String>,
    /// Mini-toolbar option toggles (Pin Mini-toolbar Position, Auto Fade).
    toolbar_options: [bool; 2],
    /// When true, Enter applies a field edit without emitting `Confirm` to finish the command.
    disable_single_enter: bool,
    /// The values that the user accepted before, for the menus of the fields.
    recent: recent_values::RecentValues,
    /// Whether an inline table text cell was actively being edited in the last rendered frame.
    table_cell_active: bool,
    /// The field that gets the keyboard in the next frame.
    pending_focus: Option<String>,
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

    /// The place of the open panel in the last frame.
    pub(crate) fn bounds(&self) -> Option<[[f32; 2]; 2]> {
        self.bounds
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
    pub fn open(&mut self, mut spec: PropertyPanelSpec) {
        layout_norm::normalize_spec(&mut spec);
        self.active_selector = pages::first_selector_id(&spec);
        self.presets = preset_row::PresetControls::default();
        self.preview = None;
        self.table_cell_active = false;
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
    ///
    /// # Example
    /// ```
    /// use oblikovati_gui::GenericPropertyPanel;
    /// let mut panel = GenericPropertyPanel::default();
    /// panel.offer_preview();
    /// assert!(panel.shows_preview());
    /// ```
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
    pub fn update_spec(&mut self, mut spec: PropertyPanelSpec) {
        layout_norm::normalize_spec(&mut spec);
        layout_norm::preserve_collapsed(self.spec.as_ref(), &mut spec);
        if self
            .active_selector
            .as_deref()
            .is_none_or(|id| !pages::spec_has_selector(&spec, id))
        {
            self.active_selector = pages::first_selector_id(&spec);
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
        self.bounds = None;
        self.active_selector = None;
        self.presets = preset_row::PresetControls::default();
        self.table_cell_active = false;
        self.open.set_open(false);
    }

    /// Consume and return whether an inline table cell was actively being edited.
    ///
    /// # Example
    /// ```
    /// use oblikovati_gui::GenericPropertyPanel;
    /// let mut panel = GenericPropertyPanel::default();
    /// assert!(!panel.take_active_table_cell());
    /// ```
    pub fn take_active_table_cell(&mut self) -> bool {
        std::mem::take(&mut self.table_cell_active)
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

    /// Stop OK and Apply with the reason why the values make no feature; `None` permits them again.
    ///
    /// # Example
    /// ```
    /// use oblikovati_command_core::PropertyPanelSpec;
    /// use oblikovati_gui::GenericPropertyPanel;
    /// let mut panel = GenericPropertyPanel::default();
    /// panel.open(PropertyPanelSpec::new("Surface.BoundaryPatch", "Boundary Patch"));
    /// panel.set_refusal(Some("two curves are no boundary"));
    /// assert!(!panel.active_spec().unwrap().is_valid());
    /// panel.set_refusal(None);
    /// assert!(panel.active_spec().unwrap().is_valid());
    /// ```
    pub fn set_refusal(&mut self, reason: Option<&str>) {
        let Some(spec) = self.spec.as_mut() else {
            return;
        };
        spec.diagnostics.retain(|told| told.code != REFUSED_INPUT);
        if let Some(reason) = reason {
            let refusal = Diagnostic::new(Severity::Error, REFUSED_INPUT, reason);
            controls::push_unique_diagnostic(spec, refusal);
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
        Some(PropertyPanelEvent::changed(field_id, value))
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
        let Some(title) = self.prepare_spec_window(ui) else {
            return true;
        };
        let mut open = true;
        Self::dockable_window(ui, &title, &mut open).build(|| {
            self.draw_panel_body(ui, custom_drawer, events);
        });
        choices::take_styles(events, &mut self.list_fields);
        open
    }

    fn prepare_spec_window(&mut self, ui: &Ui) -> Option<String> {
        let Some(spec) = self.spec.as_mut() else {
            self.open.set_open(false);
            return None;
        };
        let (window, size) = pages::window_for(spec);
        let title = format!("{}###{window}", spec.title);
        let _ = self.open.set_title(&title);
        spec.list_fields.clone_from(&self.list_fields);
        crate::widget_abi::window_size(ui, size, imgui::Condition::FirstUseEver);
        if let Some(corner) = self.first_corner {
            crate::widget_abi::window_position(ui, corner, imgui::Condition::FirstUseEver);
        }
        Some(title)
    }

    fn draw_panel_body(
        &mut self,
        ui: &Ui,
        custom_drawer: Option<CustomViewDrawer<'_>>,
        events: &mut Vec<PropertyPanelEvent>,
    ) {
        let Some(spec) = self.spec.as_mut() else {
            return;
        };
        self.bounds = Some(crate::widget_abi::window_bounds(ui));
        let c = (
            &mut self.preview,
            &mut self.presets,
            &mut self.toolbar_options,
            &mut self.disable_single_enter,
        );
        pages::draw_panel_chrome(ui, spec, c, events);
        self.draw_spec_body(ui, custom_drawer, events);
    }

    fn draw_spec_body(
        &mut self,
        ui: &Ui,
        custom_drawer: Option<CustomViewDrawer<'_>>,
        events: &mut Vec<PropertyPanelEvent>,
    ) {
        let Some(spec) = self.spec.as_mut() else {
            return;
        };
        table::reset_frame_cell_active();
        let sel = &mut self.active_selector;
        let focus = self.pending_focus.take();
        let hints = inputs::PanelHints {
            recent: self.recent.of(spec),
            focus: focus.as_deref(),
        };
        renderer::draw_with_hints(ui, spec, sel, (custom_drawer, hints), events);
        self.table_cell_active |= table::frame_cell_active();
        self.finish_events(events);
    }

    fn finish_events(&mut self, events: &mut Vec<PropertyPanelEvent>) {
        if self.disable_single_enter {
            events.retain(|event| *event != PropertyPanelEvent::Confirm);
        }
        let is_accepted = events.iter().any(PropertyPanelEvent::accepts);
        if let Some(spec) = self.spec.as_ref().filter(|_| is_accepted) {
            self.recent.keep(spec);
        }
    }
}
