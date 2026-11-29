// SPDX-License-Identifier: GPL-2.0-only
//! Dockable Properties dialog for Freeform Weld Vertices (#3918).
pub mod types;

use crate::dockable_window::DockableWindow;
use crate::feature_properties::draw_properties_header;
use crate::icons::GuiRibbonIcons;
use crate::widget_abi;
use crate::{GuiAuthoringContext, GuiCommandState, GuiFreeformAction, GuiShellAction};
use imgui::Ui;
pub use types::{GuiFreeformWeldMode, GuiFreeformWeldState};

const WINDOW_TITLE: &str = "Weld Vertices";
const DEFAULT_TOLERANCE_TEXT: &str = "0,010 mm";
const DEFAULT_TOLERANCE_MM: f64 = 0.010;

pub(crate) struct FreeformWeldVerticesDialog {
    dock: crate::dockable_lifecycle::DockableState,
    document: Option<u64>,
    mode: GuiFreeformWeldMode,
    tolerance_text: String,
    presets_shown: bool,
}

impl Default for FreeformWeldVerticesDialog {
    fn default() -> Self {
        Self {
            dock: crate::dockable_lifecycle::DockableState::default(),
            document: None,
            mode: GuiFreeformWeldMode::VertexToVertex,
            tolerance_text: DEFAULT_TOLERANCE_TEXT.to_string(),
            presets_shown: false,
        }
    }
}

impl DockableWindow for FreeformWeldVerticesDialog {}

impl FreeformWeldVerticesDialog {
    pub(crate) fn register_dockable(
        &self,
        registry: &mut crate::dockable_lifecycle::DockRegistry,
    ) -> Result<(), String> {
        registry.register::<Self>(WINDOW_TITLE, &self.dock)
    }

    pub(crate) fn status_prompt(&self) -> Option<&'static str> {
        self.document?;
        Some(self.mode.status_prompt())
    }

    pub(crate) fn open(&mut self, state: &GuiCommandState, actions: &mut Vec<GuiShellAction>) {
        if state.document.is_none() || state.authoring != GuiAuthoringContext::Freeform {
            return;
        }
        self.document = state.document;
        self.mode = GuiFreeformWeldMode::VertexToVertex;
        self.tolerance_text = DEFAULT_TOLERANCE_TEXT.to_string();
        self.dock.set_open(true);
        actions.push(GuiShellAction::Freeform(
            GuiFreeformAction::BeginWeldVertices(self.mode, DEFAULT_TOLERANCE_MM),
        ));
    }

    pub(crate) fn close(&mut self, actions: &mut Vec<GuiShellAction>) {
        if self.document.take().is_some() {
            self.dock.set_open(false);
            actions.push(GuiShellAction::Freeform(
                GuiFreeformAction::CancelWeldVertices,
            ));
        }
    }

    pub(crate) fn panel(
        &mut self,
        ui: &Ui,
        state: &GuiCommandState,
        (area, icons): (
            crate::application::document_creation::workspaces::WorkspaceArea,
            &GuiRibbonIcons,
        ),
        actions: &mut Vec<GuiShellAction>,
    ) {
        if self.document.is_none() {
            return;
        }
        if self.document != state.document || state.authoring != GuiAuthoringContext::Freeform {
            self.close(actions);
            return;
        }
        let height = 276.0_f32.min((area.bottom - area.top) - 12.0).max(220.0);
        widget_abi::fit_viewport_properties(ui, WINDOW_TITLE, area, [276.0, height]);
        let _border = crate::theme::property_window_border(ui);
        let mut open = true;
        let mut accepted = false;
        let mut cancelled = false;
        let selected_count = state
            .freeform_weld
            .as_ref()
            .filter(|w| w.mode.is_some())
            .map_or(0, |w| w.selected_vertex_count);
        let parsed_tolerance = parse_tolerance_mm(&self.tolerance_text);
        let ok_enabled =
            selected_count >= 2 && (!self.mode.tolerance_editable() || parsed_tolerance.is_some());

        Self::dockable_window(ui, WINDOW_TITLE, &mut open).build(|| {
            crate::theme::floating_property_shadow(ui);
            draw_properties_header(
                ui,
                icons,
                WINDOW_TITLE,
                "##freeform-weld-adv",
                &mut self.presets_shown,
                None,
                |_| {},
            );
            ui.separator();
            self.draw_mode_section(ui, actions);
            ui.separator();
            draw_selection_collector(ui, selected_count);
            self.draw_tolerance_section(ui, actions);
            ui.separator();
            let (ok_clicked, cancel_clicked) = draw_footer(ui, ok_enabled);
            accepted = ok_clicked;
            cancelled = cancel_clicked;
        });

        if accepted {
            self.document = None;
            self.dock.set_open(false);
            actions.push(GuiShellAction::Freeform(
                GuiFreeformAction::CommitWeldVertices,
            ));
        } else if cancelled || !open {
            self.close(actions);
        }
    }

    fn draw_mode_section(&mut self, ui: &Ui, actions: &mut Vec<GuiShellAction>) {
        let avail = ui.content_region_avail()[0].max(160.0);
        for mode in GuiFreeformWeldMode::ALL {
            let selected = self.mode == mode;
            if toggle_button(ui, mode.label(), selected, [avail, 22.0]) && !selected {
                self.mode = mode;
                let tol = parse_tolerance_mm(&self.tolerance_text).unwrap_or(DEFAULT_TOLERANCE_MM);
                actions.push(GuiShellAction::Freeform(GuiFreeformAction::SetWeldMode(
                    mode, tol,
                )));
            }
        }
    }

    fn draw_tolerance_section(&mut self, ui: &Ui, actions: &mut Vec<GuiShellAction>) {
        let editable = self.mode.tolerance_editable();
        ui.text("Tolerance");
        let _disabled = ui.begin_disabled(!editable);
        let _w = ui.push_item_width(-1.0);
        if ui
            .input_text("##freeform-weld-tolerance", &mut self.tolerance_text)
            .build()
            && let Some(tol) = parse_tolerance_mm(&self.tolerance_text)
        {
            actions.push(GuiShellAction::Freeform(GuiFreeformAction::SetWeldMode(
                self.mode, tol,
            )));
        }
    }
}

fn draw_selection_collector(ui: &Ui, selected_count: usize) {
    let status = if selected_count == 0 {
        "Vertices: Select vertices".to_string()
    } else {
        format!("Vertices: {selected_count} selected")
    };
    ui.text(status);
}

fn draw_footer(ui: &Ui, ok_enabled: bool) -> (bool, bool) {
    let avail = ui.content_region_avail()[0].max(120.0);
    let btn_w = ((avail - 6.0) * 0.5).floor().max(56.0);
    let ok = {
        let _disabled = ui.begin_disabled(!ok_enabled);
        widget_abi::button(ui, "OK", [btn_w, 24.0])
    };
    ui.same_line_with_spacing(0.0, 6.0);
    let cancel = widget_abi::button(ui, "Cancel", [btn_w, 24.0]);
    (ok && ok_enabled, cancel)
}

fn toggle_button(ui: &Ui, label: &str, selected: bool, size: [f32; 2]) -> bool {
    let color = if selected {
        ui.style_color(imgui::StyleColor::ButtonActive)
    } else {
        ui.style_color(imgui::StyleColor::Button)
    };
    let _c = widget_abi::push_style_color(ui, imgui::StyleColor::Button, color);
    widget_abi::button(ui, label, size)
}

pub(crate) fn parse_tolerance_mm(raw: &str) -> Option<f64> {
    let cleaned = raw.trim().trim_end_matches("mm").trim().replace(',', ".");
    let value: f64 = cleaned.parse().ok()?;
    (value.is_finite() && value > 0.0).then_some(value)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn freeform_state() -> GuiCommandState {
        GuiCommandState {
            document: Some(1),
            authoring: GuiAuthoringContext::Freeform,
            certified_part_feature_available: true,
            ..Default::default()
        }
    }

    #[test]
    fn opens_with_vertex_to_vertex_default_and_resets_on_reopen() {
        let mut dialog = FreeformWeldVerticesDialog::default();
        let state = freeform_state();
        let mut actions = Vec::new();

        dialog.open(&state, &mut actions);
        assert_eq!(dialog.mode, GuiFreeformWeldMode::VertexToVertex);
        assert_eq!(dialog.tolerance_text, "0,010 mm");
        assert!(!dialog.mode.tolerance_editable());
        assert_eq!(
            actions,
            vec![GuiShellAction::Freeform(
                GuiFreeformAction::BeginWeldVertices(
                    GuiFreeformWeldMode::VertexToVertex,
                    DEFAULT_TOLERANCE_MM
                )
            )]
        );

        dialog.mode = GuiFreeformWeldMode::WeldToTolerance;
        dialog.tolerance_text = "0,500 mm".to_string();
        assert!(dialog.mode.tolerance_editable());

        actions.clear();
        dialog.close(&mut actions);
        assert_eq!(
            actions,
            vec![GuiShellAction::Freeform(
                GuiFreeformAction::CancelWeldVertices
            )]
        );

        actions.clear();
        dialog.open(&state, &mut actions);
        assert_eq!(dialog.mode, GuiFreeformWeldMode::VertexToVertex);
        assert_eq!(dialog.tolerance_text, "0,010 mm");
    }

    #[test]
    fn tolerance_parser_accepts_comma_and_dot_mm_values() {
        assert_eq!(parse_tolerance_mm("0,010 mm"), Some(0.01));
        assert_eq!(parse_tolerance_mm("0.25 mm"), Some(0.25));
        assert_eq!(parse_tolerance_mm("0,000 mm"), None);
        assert_eq!(parse_tolerance_mm("abc"), None);
    }
}
