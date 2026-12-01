// SPDX-License-Identifier: GPL-2.0-only
//! Geometry Properties: line style for sketches, block instances, and block definitions.
#[path = "geometry_properties_controls.rs"]
mod controls;
use super::color_dialog::{ColorAnswer, ColorDialog, TITLE as COLOR_TITLE};
use crate::dockable_window::DockableWindow;
use crate::{GuiCommandState, GuiShellAction, GuiSketchLineStyle};
use controls::{AnswerOutcome, color_row, scale_row, type_row, weight_row};
use imgui::Ui;
use oblikovati_model::{document_sketch::DocumentSketchId, sketch::SketchEntityId};

const TITLE: &str = "Geometry Properties";
const WARNING_TITLE: &str = "Warning";
const WARNING_MESSAGE: &str = "The expression evaluates out of the expected range.";
const SIZE: [f32; 2] = [420., 260.];

#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum PropertiesTarget {
    Sketch(DocumentSketchId),
    BlockInstance {
        sketch: DocumentSketchId,
        instance: SketchEntityId,
    },
    BlockDefinition(String),
}

#[derive(Debug)]
pub(super) struct Editing {
    pub(super) target: PropertiesTarget,
    pub(super) applied: GuiSketchLineStyle,
    pub(super) style: GuiSketchLineStyle,
    pub(super) applied_mixed_color: bool,
    pub(super) mixed_color: bool,
    pub(super) mixed_scale: bool,
    pub(super) scale_checked: bool,
    pub(super) scale_shown: f32,
    pub(super) scale_text: String,
    pub(super) refocus_scale: bool,
    pub(super) weight_focused: bool,
    pub(super) weight_popup_pos: Option<[f32; 2]>,
}

impl Editing {
    fn new(
        target: PropertiesTarget,
        style: GuiSketchLineStyle,
        mixed_color: bool,
        mixed_scale: bool,
    ) -> Self {
        let scale_checked = !mixed_scale && style.scale.is_some();
        let scale_shown = style.scale.unwrap_or(1.);
        Self {
            target,
            applied: style.clone(),
            style,
            applied_mixed_color: mixed_color,
            mixed_color,
            mixed_scale,
            scale_checked,
            scale_shown,
            scale_text: format!("{scale_shown:.2}"),
            refocus_scale: false,
            weight_focused: false,
            weight_popup_pos: None,
        }
    }
}

#[derive(Debug, Default)]
pub(crate) struct GeometryProperties {
    editing: Option<Editing>,
    opening: bool,
    color_opening: bool,
    scale_warning_opening: bool,
    colors: ColorDialog,
    document: Option<u64>,
    dock_state: crate::dockable_lifecycle::DockableState,
}
impl DockableWindow for GeometryProperties {}
impl GeometryProperties {
    pub(crate) fn register_dockable(
        &self,
        registry: &mut crate::dockable_lifecycle::DockRegistry,
    ) -> Result<(), String> {
        registry.register::<Self>(TITLE, &self.dock_state)
    }
    /// Open on a sketch's present style; example: from its row's Properties.
    pub(crate) fn request(&mut self, sketch: DocumentSketchId, style: GuiSketchLineStyle) {
        self.open_target(PropertiesTarget::Sketch(sketch), style, false, false);
    }
    /// Open on a placed block instance's present style.
    pub(crate) fn request_block_instance(
        &mut self,
        sketch: DocumentSketchId,
        instance: SketchEntityId,
        style: GuiSketchLineStyle,
    ) {
        self.open_target(
            PropertiesTarget::BlockInstance { sketch, instance },
            style,
            false,
            false,
        );
    }
    /// Open on a block definition's present properties, including mixed instance states.
    pub(crate) fn request_block_definition(
        &mut self,
        props: crate::GuiBlockDefinitionProperties,
        mut style: GuiSketchLineStyle,
    ) {
        if props.color.is_some() {
            style.color = props.color;
        }
        if props.scale.is_some() {
            style.scale = props.scale;
        }
        let mixed_scale = props.mixed_color && style.scale.is_none();
        self.open_target(
            PropertiesTarget::BlockDefinition(props.name),
            style,
            props.mixed_color,
            mixed_scale,
        );
    }
    fn open_target(
        &mut self,
        target: PropertiesTarget,
        style: GuiSketchLineStyle,
        mixed_color: bool,
        mixed_scale: bool,
    ) {
        self.editing = Some(Editing::new(target, style, mixed_color, mixed_scale));
        self.opening = true;
        self.scale_warning_opening = false;
        self.dock_state.set_open(true);
    }
    /// A frame must follow so the dialog opens without waiting for an event.
    pub(crate) fn needs_frame(&self) -> bool {
        self.opening || self.color_opening || self.scale_warning_opening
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
        self.color_opening = false;
        self.scale_warning_opening = false;
    }
    pub(crate) fn panel(
        &mut self,
        ui: &Ui,
        state: &GuiCommandState,
        actions: &mut Vec<GuiShellAction>,
    ) {
        if std::mem::take(&mut self.opening) {
            self.document = state.document;
        }
        if self.document.is_none() || self.document != state.document {
            self.clear();
        }
        if self.editing.is_none() {
            return;
        }
        Self::center_dockable(ui, TITLE, SIZE);
        let mut open = true;
        let mut closed = false;
        Self::dockable_window(ui, TITLE, &mut open).build(|| {
            let Some(editing) = self.editing.as_mut() else {
                return;
            };
            self.color_opening |= color_row(ui, editing);
            type_row(ui, editing);
            weight_row(ui, editing);
            scale_row(ui, editing);
            ui.separator();
            match controls::answer_row(ui, state, editing, actions) {
                AnswerOutcome::Close => closed = true,
                AnswerOutcome::InvalidScale => self.scale_warning_opening = true,
                AnswerOutcome::Stay => {}
            }
            if !closed
                && !crate::widget_abi::any_popup_open(ui)
                && ui.is_window_focused()
                && ui.is_key_pressed_no_repeat(imgui::Key::Escape)
            {
                closed = true;
            }
            self.color_popup(ui);
            self.scale_warning_popup(ui);
        });
        if closed || !open {
            self.clear();
        }
    }
    fn color_popup(&mut self, ui: &Ui) {
        if std::mem::take(&mut self.color_opening) {
            self.colors.begin();
            ui.open_popup(COLOR_TITLE);
        }
        if let (Some(ColorAnswer::Chosen(color)), Some(editing)) =
            (self.colors.panel(ui), &mut self.editing)
        {
            editing.style.color = Some(color);
            editing.mixed_color = false;
        }
    }
    fn scale_warning_popup(&mut self, ui: &Ui) {
        if std::mem::take(&mut self.scale_warning_opening) {
            ui.open_popup(WARNING_TITLE);
        }
        let Some(_modal) = ui.begin_modal_popup(WARNING_TITLE) else {
            return;
        };
        ui.text(WARNING_MESSAGE);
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
    use controls::{DEFAULT, VARIES, color_label, parse_scale, weight_label};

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
    fn labels_name_a_style_as_its_lists_do() {
        let mut style = GuiSketchLineStyle::default();
        assert_eq!(color_label(&style, false), DEFAULT);
        assert_eq!(color_label(&style, true), VARIES);
        style.color = Some([255, 0, 0]);
        assert_eq!(color_label(&style, false), "Red");
        style.color = Some([255, 128, 64]);
        assert_eq!(color_label(&style, false), "(255)(128)(64)");
        assert_eq!(weight_label(None), DEFAULT);
        assert_eq!(weight_label(Some(0.25)), "0.25 mm");
        assert_eq!(weight_label(Some(0.61)), "0.61 mm");
        assert_eq!(weight_label(Some(1.19)), "1.19 mm");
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
