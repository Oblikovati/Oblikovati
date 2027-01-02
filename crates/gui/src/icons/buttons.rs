// SPDX-License-Identifier: GPL-2.0-only
//! Go chrome_ribbon.go button styles through the existing scalar widget ABI.
use super::{GuiRibbonIcons, IconGlyph, IconSize, action_glyph};
use crate::accessible_controls::AccessibleControls;
use crate::{GuiCommandState, GuiShellAction};
use imgui::Ui;

pub(crate) const FLYOUT_ROW_HEIGHT: f32 = 28.;

struct TransparentCommandChrome<'a> {
    _bg: Option<imgui::ColorStackToken<'a>>,
    _border: Option<imgui::StyleStackToken<'a>>,
}

fn transparent_command_chrome(ui: &Ui) -> TransparentCommandChrome<'_> {
    let active = ui.style_color(imgui::StyleColor::Button)
        == ui.style_color(imgui::StyleColor::ButtonActive);
    if active {
        return TransparentCommandChrome {
            _bg: None,
            _border: None,
        };
    }
    TransparentCommandChrome {
        _bg: Some(ui.push_style_color(imgui::StyleColor::Button, [0.; 4])),
        _border: Some(ui.push_style_var(imgui::StyleVar::FrameBorderSize(0.))),
    }
}

/// A command that cannot run now also shows its help.
fn hovered(ui: &Ui) -> bool {
    ui.is_item_hovered_with_flags(imgui::ItemHoveredFlags::ALLOW_WHEN_DISABLED)
}

impl GuiRibbonIcons {
    pub(crate) fn flyout_button(&self, ui: &Ui, label: &str, glyph: IconGlyph) -> bool {
        let size = [ui.content_region_avail()[0].max(1.), FLYOUT_ROW_HEIGHT];
        self.cell_button(ui, label, glyph, size, true)
    }

    /// A small icon in a cell of a fixed size; example: one direction of the marking menu.
    pub(crate) fn cell_button(
        &self,
        ui: &Ui,
        label: &str,
        glyph: IconGlyph,
        size: [f32; 2],
        show_caption: bool,
    ) -> bool {
        let _chrome = transparent_command_chrome(ui);
        let pres = crate::widget_abi::IconButtonPresentation {
            texture: self.key(glyph, IconSize::Small),
            size,
            icon: [16.; 2],
            large: false,
            show_caption,
        };
        crate::widget_abi::icon_button(ui, label, pres)
    }

    pub(crate) fn brand_mark(&self, ui: &Ui, beside_toolbar: bool) {
        let texture = imgui::TextureId::new(self.key(IconGlyph::BrandMark, IconSize::Small).raw());
        let [start_x, start_y] = ui.cursor_pos();
        if beside_toolbar {
            crate::widget_abi::cursor_position(ui, [start_x, start_y + 4.]);
        }
        imgui::Image::new(texture, [16.; 2]).build(ui);
        if beside_toolbar {
            draw_brand_divider(ui, start_y);
        } else {
            ui.same_line();
        }
    }

    pub(crate) fn brand_wordmark(&self, ui: &Ui, available: f32) {
        let width = available.min(216.);
        let texture =
            imgui::TextureId::new(self.key(IconGlyph::BrandWordmark, IconSize::Large).raw());
        imgui::Image::new(texture, [width, width * 40. / 216.]).build(ui);
    }

    pub(crate) fn navigation_button(
        &self,
        ui: &Ui,
        label: &str,
        glyph: IconGlyph,
        size: [f32; 2],
    ) -> bool {
        let pressed = self.cell_button(ui, label, glyph, size, false);
        if ui.is_item_hovered() {
            ui.tip_text(label);
        }
        pressed
    }
    pub(crate) fn navigation_toggle_button(
        &self,
        ui: &Ui,
        label: &str,
        glyph: IconGlyph,
        size: [f32; 2],
        checked: bool,
    ) -> bool {
        let pressed = self.cell_button(ui, label, glyph, size, false);
        let role = crate::GuiAccessibleRole::Button;
        crate::accessibility::record_last_item_checked(ui, role, label, true, Some(checked));
        if ui.is_item_hovered() {
            ui.tip_text(label);
        }
        pressed
    }
    pub(crate) fn layout_factor(&self) -> f32 {
        self.logical
            .iter()
            .zip([18., 40.])
            .flat_map(|(axes, base)| axes.iter().map(move |edge| edge / base))
            .fold(1., f32::max)
    }
    pub(crate) fn cell(&self, authored: [f32; 2]) -> [f32; 2] {
        authored.map(|length| length * self.layout_factor())
    }
    pub(crate) fn cursor(&self, ui: &Ui, origin: [f32; 2], offset: [f32; 2]) {
        let offset = self.cell(offset);
        crate::widget_abi::cursor_position(
            ui,
            std::array::from_fn(|axis| origin[axis] + offset[axis]),
        );
    }
    pub(crate) fn button(&self, ui: &Ui, label: &str, glyph: IconGlyph, size: [f32; 2]) -> bool {
        let presentation = self.presentation(ui, label, glyph, size);
        let show_caption = presentation.show_caption;
        let _chrome = transparent_command_chrome(ui);
        let pressed = crate::widget_abi::icon_button(ui, label, presentation);
        if !show_caption && ui.is_item_hovered() {
            ui.tip_text(label);
        }
        pressed
    }
    /// Draw an icon-only application-bar command with its accessible tooltip.
    /// Example: `icons.compact_button(ui, "Open", IconGlyph::Open)`.
    pub(crate) fn compact_button(&self, ui: &Ui, label: &str, glyph: IconGlyph) -> bool {
        let _chrome = transparent_command_chrome(ui);
        let pres = crate::widget_abi::IconButtonPresentation {
            texture: self.key(glyph, IconSize::Small),
            size: self.cell([24., 24.]),
            icon: self.logical[IconSize::Small.index()],
            large: false,
            show_caption: false,
        };
        let pressed = crate::widget_abi::icon_button(ui, label, pres);
        if hovered(ui) {
            ui.tooltip(|| {
                ui.plain_text(format!("{label} "));
                ui.dummy([0., 2.]);
            });
        }
        pressed
    }
    fn presentation(
        &self,
        ui: &Ui,
        label: &str,
        glyph: IconGlyph,
        size: [f32; 2],
    ) -> crate::widget_abi::IconButtonPresentation {
        let style = self.icon_style(size[1]);
        let show_caption =
            self.appearance == crate::ribbon_command_layout::RibbonAppearance::Normal;
        let size = self.button_cell_size(ui, label, size, style, show_caption);
        crate::widget_abi::IconButtonPresentation {
            texture: self.key(glyph, style),
            size,
            icon: self.logical[style.index()],
            large: style == IconSize::Large,
            show_caption,
        }
    }

    fn button_cell_size(
        &self,
        ui: &Ui,
        label: &str,
        size: [f32; 2],
        style: IconSize,
        show_caption: bool,
    ) -> [f32; 2] {
        let mut cell = self.cell(size);
        if show_caption {
            cell[0] = cell[0].max(self.caption_width(ui, label, style));
        }
        cell
    }

    fn icon_style(&self, height: f32) -> IconSize {
        use crate::ribbon_command_layout::RibbonAppearance;
        match self.appearance {
            RibbonAppearance::Normal => IconSize::for_height(height),
            RibbonAppearance::TextOff | RibbonAppearance::Large => IconSize::Large,
            _ => IconSize::Small,
        }
    }

    pub(crate) fn normal_button_width(&self, ui: &Ui, label: &str, size: [f32; 2]) -> f32 {
        self.cell(size)[0].max(self.caption_width(ui, label, IconSize::for_height(size[1])))
    }

    fn caption_width(&self, ui: &Ui, label: &str, style: IconSize) -> f32 {
        let caption = ui.calc_text_size_with_opts(label, true, -1.)[0];
        let inset = if style == IconSize::Large {
            10.
        } else {
            self.logical[style.index()][0] + 18.
        };
        caption + inset
    }
    pub(crate) fn command_button(
        &self,
        ui: &Ui,
        label: &str,
        action: GuiShellAction,
        state: &GuiCommandState,
        size: [f32; 2],
        actions: &mut Vec<GuiShellAction>,
    ) {
        let draw = || match action_glyph(&action) {
            Some(glyph) => self.button(ui, label, glyph, size),
            None => crate::widget_abi::button(ui, label, self.cell(size)),
        };
        crate::chrome::command_control(ui, label, action.clone(), state, actions, draw);
        show_command_help_tip(ui, &action);
    }
    pub(crate) fn command_toggle_button(
        &self,
        ui: &Ui,
        (label, action): (&str, GuiShellAction),
        (state, size, checked): (&GuiCommandState, [f32; 2], bool),
        actions: &mut Vec<GuiShellAction>,
    ) {
        let active = ui.style_color(imgui::StyleColor::ButtonActive);
        let _lit = checked.then(|| ui.push_style_color(imgui::StyleColor::Button, active));
        let draw = || self.draw_action_button(ui, label, &action, size);
        crate::chrome::command_toggle_control(
            ui,
            label,
            action.clone(),
            (state, checked),
            actions,
            draw,
        );
        show_command_help_tip(ui, &action);
    }

    fn draw_action_button(
        &self,
        ui: &Ui,
        label: &str,
        action: &GuiShellAction,
        size: [f32; 2],
    ) -> bool {
        match action_glyph(action) {
            Some(glyph) => self.button(ui, label, glyph, size),
            None => crate::widget_abi::button(ui, label, self.cell(size)),
        }
    }
}

fn show_command_help_tip(ui: &Ui, action: &GuiShellAction) {
    let key = match action {
        GuiShellAction::Command(cmd) => *cmd,
        GuiShellAction::ToggleCenterPointFormat => "Sketch3D.CenterPoint",
        _ => return,
    };
    show_help_of(ui, key);
}

/// Show the help of `command` while the pointer is on the last button.
///
/// # Example
/// `show_help_of(ui, "Assembly.Joint")`
pub(crate) fn show_help_of(ui: &Ui, command: &str) {
    use crate::declarative::{command_help::command_help, command_illustration as picture};
    let Some(help) = command_help(command) else {
        return;
    };
    match picture::illustration(command) {
        Some(shown) => picture::draw(ui, &help, &shown, hovered(ui)),
        None if hovered(ui) => ui.tip_text(help),
        None => {}
    }
}

fn draw_brand_divider(ui: &Ui, start_y: f32) {
    let x = (ui.item_rect_max()[0] + 5.).floor() + 0.5;
    let top = ui.item_rect_min()[1];
    let color = crate::theme::border_subtle(ui);
    ui.get_window_draw_list()
        .add_line([x, top + 1.], [x, top + 15.], color)
        .build();
    ui.same_line_with_spacing(0., 0.);
    ui.dummy([10., 16.]);
    ui.same_line_with_spacing(0., 0.);
    crate::widget_abi::cursor_position(ui, [ui.cursor_pos()[0], start_y]);
}
