// SPDX-License-Identifier: GPL-2.0-only
//! Draw the sections of an appearance or of a texture. The owner of the assets describes them.

use super::{number_field, picture, types::GuiAppearanceAction};
use crate::GuiAccessibleRole as Role;
use crate::accessibility::record_last_item;
use crate::accessible_controls::AccessibleControls;
use crate::application::model_browser::color_dialog::{ColorAnswer, ColorDialog, TITLE};
use crate::declarative::accessible_values::{name_hidden_caption, record_last_value};
use imgui::{Condition, Ui, WindowFlags};
use oblikovati_command_core::{SurfaceControl, SurfaceField, SurfaceSection, SurfaceValue};
use std::collections::BTreeMap;

const CAPTION_WIDTH: f32 = 170.;
const SWATCH: [f32; 2] = [36., 18.];
const STRIP: [f32; 2] = [200., 16.];

/// What the user asked with one control.
#[derive(Clone, Debug, PartialEq)]
pub(super) enum FormRequest {
    Change(String, SurfaceValue),
    EditTexture(String),
    ChoosePicture(String),
}

impl FormRequest {
    /// The request for the appearance, or for the texture in `slot`.
    pub(super) fn of(self, slot: Option<&str>) -> GuiAppearanceAction {
        let slot = slot.map(str::to_owned);
        match self {
            Self::Change(field, value) => GuiAppearanceAction::Change { slot, field, value },
            Self::EditTexture(slot) => GuiAppearanceAction::OpenTexture(slot),
            Self::ChoosePicture(slot) => GuiAppearanceAction::ChoosePicture(slot),
        }
    }
}

/// The part of the form that the host does not need: open sections and text that is not complete.
#[derive(Default)]
pub(super) struct FormUi {
    open: BTreeMap<String, bool>,
    pub(super) typing: Option<(String, String)>,
    /// The wheel belongs to the number below the pointer, thus the form does not scroll.
    pub(super) wheel_on_number: bool,
    pub(super) refusal: String,
    colors: ColorDialog,
    color_field: Option<String>,
    color_opens: bool,
}

/// One field, the name of its section, and the place for requests.
pub(super) struct FieldPen<'a> {
    pub ui: &'a Ui,
    pub field: &'a SurfaceField,
    /// The section and the caption, because "Amount" alone is in more than one section.
    pub name: String,
    pub asked: &'a mut Vec<FormRequest>,
}

impl FieldPen<'_> {
    pub(super) fn change(&mut self, value: SurfaceValue) {
        let id = self.field.id.clone();
        self.asked.push(FormRequest::Change(id, value));
    }
}

impl FormUi {
    /// Draw `sections` in a region that leaves `footer` pixels free below it.
    pub(super) fn draw(
        &mut self,
        ui: &Ui,
        sections: &[SurfaceSection],
        footer: f32,
    ) -> Vec<FormRequest> {
        let mut asked = Vec::new();
        let flags = self.scroll_flags();
        let region = crate::widget_abi::child_region(ui, "##form", [0., -footer], 0., flags);
        if region.visible {
            sections
                .iter()
                .for_each(|s| self.section(ui, s, &mut asked));
        }
        drop(region);
        self.color_question(ui, &mut asked);
        asked
    }

    fn scroll_flags(&mut self) -> WindowFlags {
        if std::mem::take(&mut self.wheel_on_number) {
            WindowFlags::NO_SCROLL_WITH_MOUSE
        } else {
            WindowFlags::empty()
        }
    }

    fn section(&mut self, ui: &Ui, section: &SurfaceSection, asked: &mut Vec<FormRequest>) {
        let _scope = ui.push_id(&section.id);
        self.section_switch(ui, section, asked);
        if !self.header(ui, &section.id, &section.title, section.is_open) {
            return;
        }
        for field in &section.fields {
            self.field(ui, section, field, asked);
        }
    }

    fn section_switch(&mut self, ui: &Ui, section: &SurfaceSection, asked: &mut Vec<FormRequest>) {
        let Some(mut is_on) = section.switch else {
            return;
        };
        let _name = name_hidden_caption(&section.title);
        if ui.check_row("##switch", &mut is_on) {
            asked.push(FormRequest::Change(
                section.id.clone(),
                SurfaceValue::Flag(is_on),
            ));
            if is_on {
                self.open.insert(section.id.clone(), true);
            }
        }
        ui.same_line();
    }

    /// A header that opens and closes the rows below it; the answer tells that they show.
    pub(super) fn header(&mut self, ui: &Ui, id: &str, title: &str, first: bool) -> bool {
        let is_open = self.open.entry(id.to_owned()).or_insert(first);
        let node = ui.tree_node_config(format!("{title}###header"));
        let node = node.framed(true).opened(*is_open, Condition::Always);
        *is_open = node.tree_push_on_open(false).push().is_some();
        let state = if *is_open { "Expanded" } else { "Collapsed" };
        record_last_value(ui, Role::TreeItem, title, state, true);
        *is_open
    }

    fn field(
        &mut self,
        ui: &Ui,
        section: &SurfaceSection,
        field: &SurfaceField,
        asked: &mut Vec<FormRequest>,
    ) {
        let _scope = ui.push_id(&field.id);
        let _disabled = ui.begin_disabled(!field.enabled);
        ui.align_text_to_frame_padding();
        ui.plain_text(&field.label);
        ui.same_line_with_pos(CAPTION_WIDTH);
        let name = format!("{} {}", section.title, field.label);
        self.control(&mut FieldPen {
            ui,
            field,
            name,
            asked,
        });
    }

    fn control(&mut self, pen: &mut FieldPen<'_>) {
        use SurfaceControl as C;
        match &pen.field.control {
            C::Choice { options, selected } => choice(pen, options, selected),
            C::Color(color) => self.color(pen, *color),
            C::Number(number) => number_field::draw(self, pen, number),
            C::Preset {
                options,
                selected,
                number,
            } => self.preset(pen, options, selected, number),
            C::Flag(is_on) => flag(pen, *is_on),
            C::Strip(strip) => draw_strip(pen, strip),
            C::Image {
                shown,
                is_file,
                kinds,
            } => picture::slot(pen, shown.as_ref(), *is_file, kinds),
        }
    }

    fn preset(
        &mut self,
        pen: &mut FieldPen<'_>,
        options: &[String],
        selected: &str,
        number: &oblikovati_command_core::SurfaceNumber,
    ) {
        choice(pen, options, selected);
        pen.ui
            .set_cursor_pos([CAPTION_WIDTH, pen.ui.cursor_pos()[1]]);
        pen.name.push_str(" Value");
        number_field::text(self, pen, number);
    }

    fn color(&mut self, pen: &mut FieldPen<'_>, [r, g, b]: [u8; 3]) {
        let ui = pen.ui;
        let origin = ui.cursor_screen_pos();
        crate::widget_abi::dummy(ui, SWATCH);
        let end = [origin[0] + SWATCH[0], origin[1] + SWATCH[1]];
        let fill = imgui::ImColor32::from_rgba(r, g, b, 255);
        crate::widget_abi::filled_rect(ui, origin, end, fill);
        ui.same_line();
        let text = format!("RGB {r} {g} {b}");
        if ui.sign_button(format!("{text}##color"), &pen.name, [0.; 2]) {
            self.color_field = Some(pen.field.id.clone());
            self.colors.begin();
            self.color_opens = true;
        }
        record_last_value(ui, Role::Button, &pen.name, &text, true);
    }

    /// The color dialog is below the window and not below its field, which can scroll away.
    fn color_question(&mut self, ui: &Ui, asked: &mut Vec<FormRequest>) {
        let Some(field) = self.color_field.clone() else {
            return;
        };
        if std::mem::take(&mut self.color_opens) {
            ui.open_popup(TITLE);
        }
        let Some(answer) = self.colors.panel(ui) else {
            return;
        };
        self.color_field = None;
        if let ColorAnswer::Chosen(color) = answer {
            asked.push(FormRequest::Change(field, SurfaceValue::Color(color)));
        }
    }
}

fn choice(pen: &mut FieldPen<'_>, options: &[String], selected: &str) {
    pen.ui.set_next_item_width(-1.);
    let first = options.iter().position(|it| it == selected);
    let mut chosen = first.unwrap_or(usize::MAX);
    let list = pen
        .ui
        .drop_list("##list", selected)
        .name(&pen.name)
        .flags(imgui::ComboBoxFlags::HEIGHT_LARGE);
    if list.choose(&mut chosen, options)
        && let Some(option) = options.get(chosen)
    {
        pen.change(SurfaceValue::Choice(option.clone()));
    }
}

fn draw_strip(pen: &FieldPen<'_>, strip: &oblikovati_command_core::SurfacePicture) {
    picture::draw(pen.ui, strip, STRIP);
    record_last_item(pen.ui, Role::StaticText, &pen.name, true);
}

fn flag(pen: &mut FieldPen<'_>, mut is_on: bool) {
    let _name = name_hidden_caption(&pen.name);
    if pen.ui.check_row("##flag", &mut is_on) {
        pen.change(SurfaceValue::Flag(is_on));
    }
}
