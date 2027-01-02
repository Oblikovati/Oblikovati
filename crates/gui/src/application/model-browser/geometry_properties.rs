// SPDX-License-Identifier: GPL-2.0-only
//! Geometry Properties: line style for sketches, block instances, block definitions, and curves of
//! the open sketch.
#[path = "geometry_properties_controls.rs"]
mod controls;
#[cfg(test)]
#[path = "geometry_properties_tests.rs"]
mod geometry_properties_tests;
use super::line_style_lists::{ColorPick, ListEscape, StyleLists, type_row, weight_row};
use crate::accessible_controls::AccessibleControls;
use crate::dockable_window::DockableWindow;
use crate::{
    GuiBlockTarget, GuiCommandState, GuiShellAction, GuiSketchLineStyle, GuiSpatialCurveStyle,
    GuiStyleVaries,
};
use controls::{AnswerOutcome, scale_row};
use imgui::Ui;
use oblikovati_foundation::{DocumentSketchId, SketchLocalEntityId};

const TITLE: &str = "Geometry Properties";
const WARNING_TITLE: &str = "Warning";
const WARNING_MESSAGE: &str = "The expression evaluates out of the expected range.";
const SIZE: [f32; 2] = [420., 260.];

#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum PropertiesTarget {
    Sketch(DocumentSketchId),
    Block(GuiBlockTarget),
    Curves(Vec<SketchLocalEntityId>),
}

#[derive(Debug)]
pub(super) struct Editing {
    pub(super) target: PropertiesTarget,
    pub(super) applied: GuiSketchLineStyle,
    pub(super) lists: StyleLists,
    pub(super) applied_varies: GuiStyleVaries,
    pub(super) mixed_scale: bool,
    pub(super) scale_checked: bool,
    pub(super) scale_shown: f32,
    pub(super) scale_text: String,
    pub(super) refocus_scale: bool,
}

impl Editing {
    fn new(
        target: PropertiesTarget,
        style: GuiSketchLineStyle,
        mixed: (GuiStyleVaries, bool),
    ) -> Self {
        let (varies, mixed_scale) = mixed;
        let scale_shown = style.scale.unwrap_or(1.);
        Self {
            target,
            applied: style.clone(),
            scale_checked: !mixed_scale && style.scale.is_some(),
            lists: StyleLists::new(style, varies),
            applied_varies: varies,
            mixed_scale,
            scale_shown,
            scale_text: format!("{scale_shown:.2}"),
            refocus_scale: false,
        }
    }
}

#[derive(Debug, Default)]
pub(crate) struct GeometryProperties {
    editing: Option<Editing>,
    opening: bool,
    scale_warning_opening: bool,
    colors: ColorPick,
    escape: ListEscape,
    document: Option<u64>,
    dock_state: crate::dockable_lifecycle::DockableState,
}
impl crate::dockable_window::DockableWindow for GeometryProperties {}
crate::feature_properties::part_dialog_macros::impl_part_dockable!(
    @reg GeometryProperties,
    TITLE,
    dock_state
);
impl GeometryProperties {
    /// Open on a sketch's present style; example: from its row's Properties.
    pub(crate) fn request(&mut self, sketch: DocumentSketchId, style: GuiSketchLineStyle) {
        self.open_target(PropertiesTarget::Sketch(sketch), style, Default::default());
    }
    /// Open on a block. The properties of a definition vary when only its instances have some.
    pub(crate) fn request_block(
        &mut self,
        block: GuiBlockTarget,
        style: GuiSketchLineStyle,
        varies: bool,
    ) {
        let parts = GuiStyleVaries {
            color: varies,
            ..Default::default()
        };
        self.open_target(PropertiesTarget::Block(block), style, (parts, varies));
    }
    /// Open on curves of the open sketch.
    pub(crate) fn request_curves(&mut self, shown: GuiSpatialCurveStyle) {
        let target = PropertiesTarget::Curves(shown.curves);
        self.open_target(target, shown.style, (shown.varies, false));
    }
    fn open_target(
        &mut self,
        target: PropertiesTarget,
        style: GuiSketchLineStyle,
        mixed: (GuiStyleVaries, bool),
    ) {
        self.editing = Some(Editing::new(target, style, mixed));
        self.opening = true;
        self.scale_warning_opening = false;
        self.dock_state.set_open(true);
    }
    /// A frame must follow so the dialog opens without waiting for an event.
    pub(crate) fn needs_frame(&self) -> bool {
        self.opening || self.colors.is_opening() || self.scale_warning_opening
    }
    pub(crate) fn sync_before_docking(&mut self, state: &GuiCommandState, suspended: bool) {
        if !self.opening && self.document.is_some() && self.document != state.document {
            self.clear();
        }
        self.dock_state.set_suspended(suspended);
    }
    fn clear(&mut self) {
        self.editing = None;
        self.dock_state.set_open(false);
        self.document = None;
        self.colors.forget_request();
        self.scale_warning_opening = false;
    }
    pub(crate) fn panel(
        &mut self,
        ui: &Ui,
        state: &GuiCommandState,
        actions: &mut Vec<GuiShellAction>,
    ) {
        if !self.sync_active_document(state.document) {
            return;
        }
        Self::center_dockable(ui, TITLE, SIZE);
        let (mut open, mut closed) = (true, false);
        Self::dockable_window(ui, TITLE, &mut open).build(|| {
            closed = self.draw_panel_body(ui, state, actions);
        });
        if closed || !open {
            self.clear();
        }
    }

    fn sync_active_document(&mut self, document: Option<u64>) -> bool {
        if std::mem::take(&mut self.opening) {
            self.document = document;
        }
        if self.document.is_none() || self.document != document {
            self.clear();
        }
        self.editing.is_some()
    }

    fn draw_panel_body(
        &mut self,
        ui: &Ui,
        state: &GuiCommandState,
        actions: &mut Vec<GuiShellAction>,
    ) -> bool {
        let Some(editing) = self.editing.as_mut() else {
            return false;
        };
        self.colors.row(ui, &mut editing.lists);
        type_row(ui, &mut editing.lists);
        weight_row(ui, &mut editing.lists);
        scale_row(ui, editing);
        ui.separator();
        let closed = self.handle_answer(ui, state, actions);
        self.nested_dialogs(ui);
        closed
    }

    /// The dialogs above the window come after its controls.
    fn nested_dialogs(&mut self, ui: &Ui) {
        if let Some(editing) = self.editing.as_mut() {
            self.colors.dialog(ui, &mut editing.lists);
        }
        self.scale_warning_popup(ui);
    }

    fn handle_answer(
        &mut self,
        ui: &Ui,
        state: &GuiCommandState,
        actions: &mut Vec<GuiShellAction>,
    ) -> bool {
        let Some(editing) = self.editing.as_mut() else {
            return false;
        };
        let outcome = controls::answer_row(ui, state, editing, actions);
        if matches!(outcome, AnswerOutcome::InvalidScale) {
            self.scale_warning_opening = true;
        }
        let escaped = self.escape.closes_window(ui);
        matches!(outcome, AnswerOutcome::Close) || escaped
    }
    fn scale_warning_popup(&mut self, ui: &Ui) {
        if std::mem::take(&mut self.scale_warning_opening) {
            ui.open_popup(WARNING_TITLE);
        }
        let Some(_modal) = ui.modal_dialog(WARNING_TITLE) else {
            return;
        };
        ui.plain_text(WARNING_MESSAGE);
        ui.separator();
        if crate::widget_abi::button(ui, "OK##scale-warning", [80., 0.]) {
            ui.close_current_popup();
            if let Some(editing) = self.editing.as_mut() {
                editing.refocus_scale = true;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use controls::parse_scale;

    #[test]
    fn document_change_closes_nested_window_before_docking() {
        let mut dialog = GeometryProperties::default();
        dialog.request(DocumentSketchId(1), GuiSketchLineStyle::default());
        dialog.opening = false;
        dialog.document = Some(1);
        dialog.sync_before_docking(
            &GuiCommandState {
                document: Some(2),
                ..Default::default()
            },
            false,
        );
        assert!(dialog.editing.is_none());
        assert!(!dialog.dock_state.is_requested());
    }

    #[test]
    fn scale_parser_accepts_zero_and_decimals_and_rejects_negative() {
        assert_eq!(parse_scale("0"), Some(0.0));
        assert_eq!(parse_scale("0,00"), Some(0.0));
        assert_eq!(parse_scale("1.00"), Some(1.0));
        assert_eq!(parse_scale("-1"), None);
        assert_eq!(parse_scale(""), None);
    }

    #[test]
    fn a_request_starts_from_what_the_sketch_already_has() {
        let mut dialog = GeometryProperties::default();
        let style = GuiSketchLineStyle {
            scale: Some(2.),
            ..Default::default()
        };
        dialog.request(DocumentSketchId(1), style.clone());
        assert!(dialog.needs_frame());
        let editing = dialog.editing.as_ref().unwrap();
        assert_eq!(editing.scale_shown, 2.);
        assert_eq!(editing.scale_text, "2.00");
        assert_eq!(editing.applied, style);
    }
}
