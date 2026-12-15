// SPDX-License-Identifier: GPL-2.0-only
//! Geometry-Text dialog: path-bound sketch text controls, validation modals, and nested Format Text.
use crate::declarative::view_models::sketch::{
    GuiGeometryTextCharacterRun as GeometryTextCharacterRun,
    GuiGeometryTextDirection as GeometryTextDirection,
    GuiGeometryTextPosition as GeometryTextPosition,
};
use crate::{
    GuiCommandState, GuiShellAction, GuiSketchTextDraft, GuiSketchTextFormatting,
    dockable_lifecycle::DockableState, dockable_window::DockableWindow,
};
use imgui::{Key, Ui};
use oblikovati_api::types::{TEXT_ALIGN_LEFT, TextHorizontalAlign};
use std::cell::{Cell, RefCell};

#[path = "geometry_text_content.rs"]
mod geometry_text_content;
#[path = "geometry_text_controls.rs"]
mod geometry_text_controls;
use super::text::text_number;

const TITLE: &str = "Geometry-Text";
const NESTED_FORMAT_TITLE: &str = "Format Text";

/// Editable values in the Geometry-Text dialog.
#[derive(Clone, Debug, PartialEq)]
pub struct GuiSketchGeometryTextDraft {
    pub path_is_arc: bool,
    pub path_pick_active: bool,
    pub content: String,
    pub family: String,
    pub height_mm: String,
    pub h_align: TextHorizontalAlign,
    pub direction: GeometryTextDirection,
    pub position: GeometryTextPosition,
    pub fit_to_path: bool,
    pub offset_mm: String,
    pub stretch_percent: String,
    pub start_angle_degrees: String,
    pub formatting: Box<GuiSketchTextFormatting>,
    pub character_runs: Vec<GeometryTextCharacterRun>,
    pub nested_format_open: bool,
    pub nested_format_draft: Option<GuiSketchTextDraft>,
}

impl Default for GuiSketchGeometryTextDraft {
    fn default() -> Self {
        Self {
            path_is_arc: false,
            path_pick_active: false,
            content: String::new(),
            family: "Tahoma".into(),
            height_mm: "3.05".into(),
            h_align: TEXT_ALIGN_LEFT,
            direction: GeometryTextDirection::Forward,
            position: GeometryTextPosition::First,
            fit_to_path: false,
            offset_mm: "0".into(),
            stretch_percent: "100".into(),
            start_angle_degrees: "0".into(),
            formatting: Box::default(),
            character_runs: Vec::new(),
            nested_format_open: false,
            nested_format_draft: None,
        }
    }
}

/// Actions emitted by the Geometry-Text dialog.
#[derive(Clone, Debug, PartialEq)]
pub enum GuiSketchGeometryTextAction {
    DraftChanged(Box<GuiSketchGeometryTextDraft>),
    Update(Box<GuiSketchGeometryTextDraft>),
    Accept(Box<GuiSketchGeometryTextDraft>),
    Cancel,
    SelectGeometry,
    OpenNestedFormat,
    AcceptNestedFormat(Box<GuiSketchTextDraft>),
    CancelNestedFormat,
}

impl GuiSketchGeometryTextAction {
    pub(crate) fn enabled(&self, state: &GuiCommandState) -> bool {
        !state.transaction_open && state.sketch_geometry_text.is_some()
    }
}

#[derive(Default)]
pub(crate) struct SketchGeometryTextDialog {
    dock_state: DockableState,
    font_filter: RefCell<String>,
    size_input: RefCell<text_number::TextNumberInput>,
    stretch_input: RefCell<text_number::TextNumberInput>,
    content: RefCell<geometry_text_content::GeometryTextContentEditor>,
    escape_consumed: Cell<bool>,
}

impl DockableWindow for SketchGeometryTextDialog {}

impl SketchGeometryTextDialog {
    pub(crate) fn register_dockable(
        &self,
        registry: &mut crate::dockable_lifecycle::DockRegistry,
    ) -> Result<(), String> {
        registry.register::<Self>(TITLE, &self.dock_state)
    }

    pub(crate) fn synchronize(&self, state: &GuiCommandState) {
        self.escape_consumed.set(false);
        let open = state.sketch_geometry_text.is_some();
        self.dock_state.set_open(open);
        if !open {
            *self.font_filter.borrow_mut() = String::new();
            *self.size_input.borrow_mut() = Default::default();
            *self.stretch_input.borrow_mut() = Default::default();
            *self.content.borrow_mut() = Default::default();
        }
    }

    pub(crate) fn panel(
        &self,
        ui: &Ui,
        state: &GuiCommandState,
        actions: &mut Vec<GuiShellAction>,
    ) {
        let Some(draft) = state.sketch_geometry_text.clone() else {
            return;
        };
        let nested_open = draft.nested_format_open;
        let nested_draft = draft.nested_format_draft.clone();
        Self::fit_dockable(ui, TITLE, [240.0, 120.0], [450.0, 440.0]);
        let mut open = true;
        let action = Self::dockable_window(ui, TITLE, &mut open)
            .build(|| self.draw_body(ui, draft, state))
            .flatten();
        if !open {
            self.dock_state.set_open(false);
            actions.push(GuiShellAction::SketchGeometryText(
                GuiSketchGeometryTextAction::Cancel,
            ));
        } else if let Some(action) = action {
            actions.push(GuiShellAction::SketchGeometryText(action));
        }
        if nested_open && let Some(nested_action) = self.draw_nested_format_text(ui, nested_draft) {
            actions.push(GuiShellAction::SketchGeometryText(nested_action));
        }
    }

    pub(crate) fn escape_consumed(&self) -> bool {
        self.escape_consumed.get()
    }

    fn draw_body(
        &self,
        ui: &Ui,
        mut draft: GuiSketchGeometryTextDraft,
        state: &GuiCommandState,
    ) -> Option<GuiSketchGeometryTextAction> {
        let mut font_filter = self.font_filter.borrow_mut();
        let mut size_input = self.size_input.borrow_mut();
        let mut stretch_input = self.stretch_input.borrow_mut();
        let mut content = self.content.borrow_mut();
        let families = state.sketch_text_font_families.as_deref().unwrap_or(&[]);

        let ctrl = geometry_text_controls::draw(
            ui,
            &mut draft,
            families,
            &mut font_filter,
            &mut size_input,
            &mut stretch_input,
            &mut content,
        );
        let content_changed = content.draw(ui, &mut draft);

        let can_commit = !draft.content.trim().is_empty();
        let update_clicked = {
            let _disabled = ui.begin_disabled(!can_commit);
            ui.button("Update")
        };
        ui.same_line();
        let ok_clicked = {
            let _disabled = ui.begin_disabled(!can_commit);
            ui.button("OK")
        };
        ui.same_line();
        let escape_pressed = !draft.nested_format_open
            && ui.is_window_focused()
            && ui.is_key_pressed_no_repeat(Key::Escape);
        self.escape_consumed.set(escape_pressed);
        if ui.button("Cancel") || escape_pressed {
            return Some(GuiSketchGeometryTextAction::Cancel);
        }

        if let Some(immediate) = ctrl.immediate {
            return Some(immediate);
        }

        if update_clicked || ok_clicked {
            let mut shown_size = content.displayed_height_mm(&draft);
            if size_input.apply(&mut shown_size, &geometry_text_controls::SIZE_SPEC) {
                content.apply_height_mm(&mut draft, shown_size);
            }
            if !draft.fit_to_path {
                stretch_input.apply(
                    &mut draft.stretch_percent,
                    &geometry_text_controls::STRETCH_SPEC,
                );
            }
            if !size_input.blocked() && !stretch_input.blocked() {
                return Some(if ok_clicked {
                    GuiSketchGeometryTextAction::Accept(Box::new(draft))
                } else {
                    GuiSketchGeometryTextAction::Update(Box::new(draft))
                });
            }
        }

        size_input.warning(ui, &geometry_text_controls::SIZE_SPEC);
        if !size_input.blocked() {
            stretch_input.warning(ui, &geometry_text_controls::STRETCH_SPEC);
        }

        (ctrl.changed || content_changed)
            .then(|| GuiSketchGeometryTextAction::DraftChanged(Box::new(draft)))
    }

    fn draw_nested_format_text(
        &self,
        ui: &Ui,
        draft: Option<GuiSketchTextDraft>,
    ) -> Option<GuiSketchGeometryTextAction> {
        let mut nested = draft.unwrap_or_default();
        let mut open = true;
        let mut result = None;
        ui.window(NESTED_FORMAT_TITLE)
            .opened(&mut open)
            .position([290.0, 160.0], imgui::Condition::Appearing)
            .size([360.0, 220.0], imgui::Condition::Appearing)
            .build(|| {
                ui.input_text_multiline(
                    "##NestedFormatContent",
                    &mut nested.content,
                    [320.0, 110.0],
                )
                .build();
                if ui.button("OK") {
                    result = Some(GuiSketchGeometryTextAction::AcceptNestedFormat(Box::new(
                        nested.clone(),
                    )));
                }
                ui.same_line();
                if ui.button("Cancel") {
                    result = Some(GuiSketchGeometryTextAction::CancelNestedFormat);
                }
            });
        if !open && result.is_none() {
            return Some(GuiSketchGeometryTextAction::CancelNestedFormat);
        }
        result
    }
}
