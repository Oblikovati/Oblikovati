// SPDX-License-Identifier: GPL-2.0-only
//! Dockable Properties dialog for Freeform Weld Vertices (#3918).
pub mod types;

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

impl crate::dockable_window::DockableWindow for FreeformWeldVerticesDialog {}
crate::feature_properties::part_dialog_macros::impl_part_dockable!(
    FreeformWeldVerticesDialog,
    WINDOW_TITLE
);

impl FreeformWeldVerticesDialog {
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

use crate::feature_properties::freeform::toggle_button;

pub(crate) fn parse_tolerance_mm(raw: &str) -> Option<f64> {
    let cleaned = raw.trim().trim_end_matches("mm").trim().replace(',', ".");
    let value: f64 = cleaned.parse().ok()?;
    (value.is_finite() && value > 0.0).then_some(value)
}

crate::feature_properties::part_dialog_macros::impl_part_close!(
    FreeformWeldVerticesDialog,
    GuiShellAction::Freeform(GuiFreeformAction::CancelWeldVertices,)
);

crate::feature_properties::part_dialog_macros::impl_part_panel!(
    FreeformWeldVerticesDialog,
    |this, ui, state, ctx, actions| {
        let (area, icons) = ctx;
        if this.document != state.document || state.authoring != GuiAuthoringContext::Freeform {
            this.close(actions);
            return;
        }
        let selected_count = state
            .freeform_weld
            .as_ref()
            .filter(|w| w.mode.is_some())
            .map_or(0, |w| w.selected_vertex_count);
        let parsed_tolerance = parse_tolerance_mm(&this.tolerance_text);
        let ok_enabled =
            selected_count >= 2 && (!this.mode.tolerance_editable() || parsed_tolerance.is_some());
        let mut accepted = false;
        let mut cancelled = false;
        let mut presets_shown = this.presets_shown;
        let open =
            crate::feature_properties::freeform::draw_freeform_panel::<FreeformWeldVerticesDialog>(
                ui,
                WINDOW_TITLE,
                "##freeform-weld-adv",
                (area, icons),
                (276.0, 276.0, 220.0),
                &mut presets_shown,
                |ui| {
                    this.draw_mode_section(ui, actions);
                    ui.separator();
                    draw_selection_collector(ui, selected_count);
                    this.draw_tolerance_section(ui, actions);
                    let (ok_clicked, cancel_clicked) =
                        crate::feature_properties::freeform::draw_ok_cancel_footer(ui, ok_enabled);
                    accepted = ok_clicked && ok_enabled;
                    cancelled = cancel_clicked;
                },
            );
        this.presets_shown = presets_shown;

        if accepted {
            this.document = None;
            this.dock.set_open(false);
            actions.push(GuiShellAction::Freeform(
                GuiFreeformAction::CommitWeldVertices,
            ));
        } else if cancelled || !open {
            this.close(actions);
        }
    }
);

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
