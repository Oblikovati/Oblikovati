// SPDX-License-Identifier: GPL-2.0-only
//! Dockable Format Text dialog for editing a drawing dimension member's text template.
use crate::declarative::view_models::drawing::GuiDrawingDimensionDefinition as DrawingDimensionDefinition;
use crate::dockable_lifecycle::DockableState;
use crate::dockable_window::DockableWindow;
use crate::{GuiDrawingDimensionAction, GuiShellAction};
use imgui::Ui;

pub(crate) const DIM_FORMAT_TEXT_WINDOW: &str = "Format Text###drawing-dim-format-text";
const WINDOW_WIDTH: f32 = 420.0;
const WINDOW_HEIGHT: f32 = 310.0;

/// Owns the dockable Format Text editor opened from a baseline dimension set member's Text action.
pub(crate) struct DimensionFormatTextDialog {
    dock_state: DockableState,
    open: bool,
    document: Option<u64>,
    working: Option<DrawingDimensionDefinition>,
    preset: usize,
    font: usize,
    size: usize,
    bold: bool,
    italic: bool,
    underline: bool,
    prop_type: usize,
    prop_name: usize,
}

impl Default for DimensionFormatTextDialog {
    fn default() -> Self {
        Self {
            dock_state: DockableState::default(),
            open: false,
            document: None,
            working: None,
            preset: 0,
            font: 0,
            size: 1,
            bold: false,
            italic: false,
            underline: false,
            prop_type: 0,
            prop_name: 0,
        }
    }
}

macro_rules! impl_dim_dock_dialog {
    ($ty:ty, $window:expr) => {
        impl $ty {
            pub(crate) fn register_dockable(
                &self,
                registry: &mut crate::dockable_lifecycle::DockRegistry,
            ) -> Result<(), String> {
                registry.register::<Self>($window, &self.dock_state)
            }

            pub(crate) fn is_open(&self) -> bool {
                self.open && self.working.is_some()
            }

            pub(crate) fn sync_before_docking(&mut self, state: &crate::GuiCommandState) {
                if self.open && self.document != state.document {
                    self.close();
                }
                self.dock_state.set_open(self.is_open());
            }

            pub(crate) fn close(&mut self) {
                self.open = false;
                self.working = None;
                self.document = None;
            }
        }
    };
}
pub(super) use impl_dim_dock_dialog;

impl crate::dockable_window::DockableWindow for DimensionFormatTextDialog {}
impl_dim_dock_dialog!(DimensionFormatTextDialog, DIM_FORMAT_TEXT_WINDOW);

impl DimensionFormatTextDialog {
    pub(crate) fn open_for(&mut self, document: u64, mut dimension: DrawingDimensionDefinition) {
        if dimension.text_template.is_empty() {
            dimension.text_template = "<<>>".into();
        }
        self.document = Some(document);
        self.working = Some(dimension);
        self.open = true;
    }

    pub(crate) fn draw(&mut self, ui: &Ui, actions: &mut Vec<GuiShellAction>) -> bool {
        if !self.is_open() {
            return false;
        }
        let Some(doc_id) = self.document else {
            return false;
        };
        let mut keep_open = true;
        let mut closed = false;
        let _token = Self::dockable_window(ui, DIM_FORMAT_TEXT_WINDOW, &mut keep_open)
            .size(
                [WINDOW_WIDTH, WINDOW_HEIGHT],
                imgui::Condition::FirstUseEver,
            )
            .begin();
        if let Some(_win) = _token {
            crate::accessibility::record_dialog(ui, DIM_FORMAT_TEXT_WINDOW);
            super::leader_text::format_text_dialog::draw_format_text_toolbar(
                ui,
                &mut self.preset,
                &mut self.font,
                &mut self.size,
                &mut self.bold,
                &mut self.italic,
                &mut self.underline,
                &mut self.prop_type,
                &mut self.prop_name,
                self.working.as_mut().map(|d| &mut d.text_template),
            );
            ui.separator();
            if let Some(dim) = self.working.as_mut() {
                ui.input_text_multiline(
                    "##dim-format-text-body",
                    &mut dim.text_template,
                    [396.0, 92.0],
                )
                .build();
                crate::accessibility::record_input(ui, "Format Text Body", true);
            }
            ui.separator();
            if crate::accessibility::button(ui, "OK", [0., 0.], true) {
                if let Some(dim) = self.working.clone() {
                    actions.push(GuiShellAction::DrawingDimension(
                        GuiDrawingDimensionAction::Update {
                            drawing: doc_id,
                            dimension: Box::new(dim),
                        },
                    ));
                }
                self.close();
                closed = true;
            }
            ui.same_line();
            if crate::accessibility::button(ui, "Cancel", [0., 0.], true)
                || (!ui.io().want_capture_keyboard && ui.is_key_pressed(imgui::Key::Escape))
            {
                self.close();
                closed = true;
            }
        }
        if !keep_open && self.open {
            self.close();
            closed = true;
        }
        closed
    }
}
