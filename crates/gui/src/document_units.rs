// SPDX-License-Identifier: GPL-2.0-only
//! Document unit controls send partial updates through the public units contract.
use crate::dockable_window::DockableWindow;
use crate::{GuiCommandState, GuiShellAction};
use imgui::{Key, TabItemFlags, Ui};
use oblikovati_api::wire::DocumentUnitsInfo;

#[derive(Default)]
pub(crate) struct GuiDocumentUnits {
    document: Option<u64>,
    dock_state: crate::dockable_lifecycle::DockableState,
    draft: Option<crate::document_units_draft::UnitDraft>,
    sketch_draft: Option<crate::document_sketch_settings::SketchGridDraft>,
    select_standard: bool,
}
impl DockableWindow for GuiDocumentUnits {}
impl GuiDocumentUnits {
    pub(crate) fn register_dockable(
        &self,
        registry: &mut crate::dockable_lifecycle::DockRegistry,
    ) -> Result<(), String> {
        registry.register::<Self>("Document Settings", &self.dock_state)
    }
    fn set_document(&mut self, document: Option<u64>) {
        self.document = document;
        self.draft = None;
        self.sketch_draft = None;
        self.select_standard = document.is_some();
        self.dock_state.set_open(document.is_some());
    }
    pub(crate) fn request(&mut self, document: u64) {
        if self.document == Some(document) {
            return;
        }
        self.set_document(Some(document));
    }
    pub(crate) fn sync_before_docking(&mut self, state: &GuiCommandState, home_active: bool) {
        if self.document != state.document || home_active {
            self.set_document(None);
        }
    }
    pub(crate) fn panel(
        &mut self,
        ui: &Ui,
        state: &GuiCommandState,
        actions: &mut Vec<GuiShellAction>,
        home_active: bool,
    ) {
        self.sync_before_docking(state, home_active);
        let (Some(document), Some(units)) = (self.document, state.document_units.as_ref()) else {
            return;
        };
        let draft = self
            .draft
            .get_or_insert_with(|| crate::document_units_draft::UnitDraft::new(units));
        draft.sync(units);
        if let Some(settings) = state.document_sketch_settings.as_ref() {
            let sketch_draft = self.sketch_draft.get_or_insert_with(|| {
                crate::document_sketch_settings::SketchGridDraft::new(settings, units)
            });
            sketch_draft.sync(settings, units);
        } else {
            self.sketch_draft = None;
        }
        Self::center_dockable(ui, "Document Settings", [640., 340.]);
        let mut open = true;
        let mut done = false;
        Self::dockable_window(ui, "Document Settings", &mut open)
            .scroll_bar(false)
            .scrollable(false)
            .build(|| {
                let body = crate::widget_abi::child_region(
                    ui,
                    "##document-settings-body",
                    [0., -48.],
                    0.,
                    imgui::WindowFlags::empty(),
                );
                if body.visible {
                    settings_tabs(
                        ui,
                        state,
                        units,
                        draft,
                        self.sketch_draft.as_mut(),
                        &mut self.select_standard,
                    );
                    let sketch_stale = self
                        .sketch_draft
                        .as_ref()
                        .zip(state.document_sketch_settings.as_ref())
                        .is_some_and(|(sd, current)| sd.stale(current));
                    if draft.stale(units) || sketch_stale {
                        ui.text_colored(
                            crate::theme::error_accent(ui),
                            "Settings changed elsewhere. Cancel and reopen.",
                        );
                    }
                    if let Some(error) = draft
                        .error
                        .as_deref()
                        .or_else(|| self.sketch_draft.as_ref().and_then(|s| s.error.as_deref()))
                    {
                        ui.text_colored(crate::theme::error_accent(ui), error);
                    }
                }
                drop(body);
                ui.separator();
                ui.dummy([0., 2.]);
                done = unit_actions(
                    ui,
                    document,
                    units,
                    state.document_sketch_settings.as_ref(),
                    draft,
                    self.sketch_draft.as_mut(),
                    actions,
                    state.transaction_open,
                );
                let has_warning = self
                    .sketch_draft
                    .as_ref()
                    .is_some_and(|sketch| sketch.has_warning());
                done |= !has_warning
                    && ui.is_window_focused_with_flags(
                        imgui::WindowFocusedFlags::ROOT_AND_CHILD_WINDOWS,
                    )
                    && ui.is_key_pressed_no_repeat(Key::Escape);
            });
        if !open || done {
            self.set_document(None);
        }
    }
    pub(crate) fn acknowledge(&mut self, document: u64, result: Result<(), String>) {
        if self.document != Some(document) {
            return;
        }
        if let Some(draft) = &mut self.draft
            && draft.pending()
        {
            draft.acknowledge(result.clone());
        }
        if let Some(sketch) = &mut self.sketch_draft
            && sketch.pending()
        {
            sketch.acknowledge(result);
        }
    }
}
fn settings_tabs(
    ui: &Ui,
    state: &GuiCommandState,
    units: &DocumentUnitsInfo,
    draft: &mut crate::document_units_draft::UnitDraft,
    sketch_draft: Option<&mut crate::document_sketch_settings::SketchGridDraft>,
    select_standard: &mut bool,
) {
    let Some(_tabs) = ui.tab_bar("##document-settings-pages") else {
        return;
    };
    let flags = if std::mem::take(select_standard) {
        TabItemFlags::SET_SELECTED
    } else {
        TabItemFlags::empty()
    };
    if let Some(_standard) = ui.tab_item_with_flags("Standard", None, flags) {
        crate::ribbon_part_assets::document_asset_summary(ui, state);
    }
    if let Some(_units) = ui.tab_item("Units") {
        unit_page(ui, draft, state.transaction_open);
    }
    if let Some(sketch) = sketch_draft {
        if let Some(_sketch_tab) = ui.tab_item("Sketch") {
            sketch.draw_tab(ui, state, units);
        }
    } else {
        let _disabled = ui.begin_disabled(true);
        let _tab = ui.tab_item("Sketch");
    }
    unavailable_settings_tabs(ui);
}

fn unavailable_settings_tabs(ui: &Ui) {
    let _disabled = ui.begin_disabled(true);
    for label in ["Modeling", "Bill of Materials", "Default Tolerance"] {
        let _tab = ui.tab_item(label);
    }
}

fn unit_page(ui: &Ui, draft: &mut crate::document_units_draft::UnitDraft, transaction_open: bool) {
    let disabled = ui.begin_disabled(transaction_open || draft.pending());
    unit_controls(ui, &mut draft.value);
    precision_controls(ui, &mut draft.value);
    drop(disabled);
    ui.text_disabled("Angle as DMS: unavailable");
}

fn unit_controls(ui: &Ui, units: &mut DocumentUnitsInfo) {
    edit_unit(
        ui,
        "Length",
        &mut units.length_unit,
        &["µm", "mm", "cm", "m", "in", "ft"],
    );
    edit_unit(ui, "Angle", &mut units.angle_unit, &["deg", "rad"]);
    edit_unit(ui, "Mass", &mut units.mass_unit, &["kg", "g", "lb"]);
    edit_unit(ui, "Time", &mut units.time_unit, &["s", "ms", "min", "hr"]);
    edit_unit(
        ui,
        "Length format",
        &mut units.length_display_format,
        &["decimal", "fractional", "architectural"],
    );
}
fn edit_unit(ui: &Ui, label: &str, value: &mut String, options: &[&str]) {
    if let Some(selected) = select_unit(ui, label, value, options) {
        *value = selected.to_string();
    }
}
fn select_unit<'a>(ui: &Ui, label: &str, current: &str, options: &'a [&str]) -> Option<&'a str> {
    crate::theme::property_label(ui, label);
    let _combo = ui.begin_combo(format!("##unit-{label}"), current)?;
    options.iter().copied().find(|name| {
        ui.selectable_config(name)
            .selected(*name == current)
            .build()
            && *name != current
    })
}
fn precision_controls(ui: &Ui, units: &mut DocumentUnitsInfo) {
    for (label, current) in [
        ("Length precision", &mut units.length_display_precision),
        ("Angle precision", &mut units.angle_display_precision),
    ] {
        let Ok(mut value) = i32::try_from(*current) else {
            ui.text_disabled(format!("{label}: {current}"));
            continue;
        };
        crate::theme::property_label(ui, label);
        let _numeric = crate::ui_scale::numeric_font(ui);
        if ui.input_int(&format!("##prec-{label}"), &mut value).build() {
            *current = i64::from(value);
        }
    }
}
#[allow(clippy::too_many_arguments)]
fn unit_actions(
    ui: &Ui,
    document: u64,
    units: &DocumentUnitsInfo,
    sketch_current: Option<&oblikovati_api::types::SketchSettings>,
    draft: &mut crate::document_units_draft::UnitDraft,
    mut sketch_draft: Option<&mut crate::document_sketch_settings::SketchGridDraft>,
    actions: &mut Vec<GuiShellAction>,
    transaction_open: bool,
) -> bool {
    let sketch_ready = sketch_draft
        .as_deref()
        .zip(sketch_current)
        .is_some_and(|(sketch, current)| sketch.ready(current));
    let sketch_dirty = sketch_draft.as_deref().is_some_and(|sketch| sketch.dirty());
    let sketch_pending = sketch_draft
        .as_deref()
        .is_some_and(|sketch| sketch.pending());
    let any_dirty = draft.dirty() || sketch_dirty;
    let any_pending = draft.pending() || sketch_pending;
    let apply_ready = !transaction_open && (draft.ready(units) || sketch_ready);
    let apply = {
        let _disabled = ui.begin_disabled(!apply_ready);
        crate::theme::primary_button(ui, "Apply", [72., 28.])
    };
    if apply {
        if let Some(request) = draft.submit(units) {
            actions.push(GuiShellAction::SetDocumentUnits { document, request });
        }
        if let (Some(sketch), Some(current)) = (sketch_draft.as_deref_mut(), sketch_current)
            && let Some(action) = sketch.submit(document, current, units)
        {
            actions.push(action);
        }
    }
    ui.same_line_with_spacing(0., 6.);
    let close_disabled = ui.begin_disabled(any_dirty || any_pending);
    let close = crate::theme::secondary_button(ui, "Close", [68., 28.]);
    drop(close_disabled);
    ui.same_line_with_spacing(0., 6.);
    let cancel_disabled = ui.begin_disabled(any_pending);
    let cancel = crate::theme::property_cancel(ui);
    drop(cancel_disabled);
    close || cancel
}

#[cfg(test)]
mod dock_tests {
    use super::*;
    #[test]
    fn document_change_closes_settings_before_docking() {
        let mut dialog = GuiDocumentUnits::default();
        dialog.request(7);
        dialog.sync_before_docking(&GuiCommandState::default(), false);
        assert!(dialog.document.is_none());
        dialog.request(7);
        let state = GuiCommandState {
            document: Some(7),
            ..Default::default()
        };
        dialog.sync_before_docking(&state, true);
        assert!(dialog.document.is_none());
    }
    #[test]
    fn reopening_same_document_preserves_draft() {
        let mut dialog = GuiDocumentUnits::default();
        dialog.request(7);
        let units = DocumentUnitsInfo::default();
        let mut draft = crate::document_units_draft::UnitDraft::new(&units);
        draft.value.length_unit = "cm".into();
        dialog.draft = Some(draft);
        dialog.request(7);
        assert_eq!(dialog.draft.unwrap().value.length_unit, "cm");
    }
}
