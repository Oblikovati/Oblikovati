// SPDX-License-Identifier: GPL-2.0-only
use crate::accessible_controls::AccessibleControls;
use crate::dockable_window::DockableWindow;
use crate::{GuiAtlas, GuiCommandState, GuiFrameRequest, GuiShellAction};
use imgui::{Context, FontConfig, FontGlyphRanges, FontId, FontSource, TextureId, Ui};
use oblikovati_command_core::UiScaleOptions;

// ImGui's default font is 13 pixels. Refuse unbounded atlas allocations at the input boundary.
const DEFAULT_FONT_PIXELS: f32 = 13.;
const MAX_FONT_PIXELS: f32 = 256.;
const INTER_REGULAR: &[u8] = include_bytes!("../assets/fonts/Inter-Regular.ttf");
const INTER_MEDIUM: &[u8] = include_bytes!("../assets/fonts/Inter-Medium.ttf");
const INTER_SEMIBOLD: &[u8] = include_bytes!("../assets/fonts/Inter-SemiBold.ttf");
const NUMERIC_FACE: &[u8] = include_bytes!("../assets/fonts/JetBrainsMono-Medium.ttf");
const CHROME_GLYPH_RANGES: &[u32] = &[
    0x0020, 0x007E, // Basic Latin
    0x00A0, 0x00FF, // Latin-1 Supplement (·, °, ±, ×, Ø, ÷, accented letters)
    0x03B8, 0x03B8, // Greek small letter theta θ
    0x03C6, 0x03C6, // Greek small letter phi φ
    0x2010, 0x2027, // General Punctuation (–, —, ‘, ’, “, ”, •, …)
    0x2039, 0x203A, // single angle quotes ‹ ›
    0x2190, 0x21FF, // Arrows (←, ↑, →, ↓, ↔, ↵, ↩)
    0x2200, 0x22FF, // Mathematical Operators (−, ≠, ≤, ≥, ≈, ∞, ⋮)
    0x2300, 0x2300, // diameter ⌀
    0x25A0, 0x25FF, // geometric shapes (■, □, ▴, ▸, ▼, ▾, ●, ○, ◆)
    0x26A0, 0x26A1, // warning ⚠, high voltage ⚡
    0x2713, 0x2718, // check/cross marks ✓ ✔ ✕ ✖ ✗ ✘
    0,
];
pub(crate) fn font_raster_scale(request: &GuiFrameRequest) -> Result<f32, String> {
    let scale = request.layout_scale().into_iter().fold(0., f32::max);
    check_font_pixels(scale)?;
    Ok(scale)
}
/// Refuse a scale that gives no usable font; example: `check_font_pixels(1.5)?`.
pub(crate) fn check_font_pixels(scale: f32) -> Result<(), String> {
    let pixels = DEFAULT_FONT_PIXELS * scale;
    if pixels.is_finite() && pixels > 0. && pixels <= MAX_FONT_PIXELS {
        return Ok(());
    }
    Err(format!(
        "GUI font size {pixels} pixels for layout scale {scale}: expected finite size in (0, {MAX_FONT_PIXELS}]"
    ))
}
pub(crate) fn rebuild_font_atlas(context: &mut Context, scale: f32) -> GuiAtlas {
    context.fonts().clear();
    install_editor_fonts(context, scale);
    context.io_mut().font_global_scale = scale.recip();
    let atlas = crate::engine::copy_atlas(context);
    // imgui-rs rebuild clears TexID; bind the new owned atlas before the next frame (#3850).
    context.fonts().tex_id = TextureId::new(crate::snapshot::FONT_TEXTURE_ID);
    atlas
}
fn chrome_font_config(size_pixels: f32, glyph_ranges: FontGlyphRanges) -> FontConfig {
    FontConfig {
        size_pixels,
        oversample_h: if size_pixels <= 26. { 2 } else { 1 },
        oversample_v: 1,
        pixel_snap_h: true,
        glyph_ranges,
        ..FontConfig::default()
    }
}
const UI_SYMBOL_FALLBACK_RANGES: &[u32] = &[
    0x2190, 0x21FF, // arrows
    0x2200, 0x22FF, // mathematical operators (⋮, ≠, ≤, ≥, ≈)
    0x25A0, 0x25FF, // geometric shapes (●, ○, ▴, ▸, ▾, ◆)
    0x26A0, 0x26A1, // warning ⚠, high voltage ⚡
    0x2713, 0x2718, // check/cross marks ✓ ✕ ✗
    0,
];
fn ui_symbol_fallback(size_pixels: f32) -> FontSource<'static> {
    FontSource::TtfData {
        data: NUMERIC_FACE,
        size_pixels,
        config: Some(chrome_font_config(
            size_pixels,
            FontGlyphRanges::from_slice(UI_SYMBOL_FALLBACK_RANGES),
        )),
    }
}
const SKETCH_CONTENT_FACES: [&[u8]; 4] = [
    include_bytes!("../assets/fonts/LiberationSans-Regular.ttf").as_slice(),
    include_bytes!("../assets/fonts/LiberationSans-Bold.ttf").as_slice(),
    include_bytes!("../assets/fonts/LiberationSans-Italic.ttf").as_slice(),
    include_bytes!("../assets/fonts/LiberationSans-BoldItalic.ttf").as_slice(),
];

fn install_editor_fonts(context: &mut Context, scale: f32) {
    let base_pixels = DEFAULT_FONT_PIXELS * scale;
    let content = plain_font_config(base_pixels);
    let chrome_ranges = FontGlyphRanges::from_slice(CHROME_GLYPH_RANGES);
    let base_chrome = chrome_font_config(base_pixels, chrome_ranges.clone());
    let symbols = FontConfig {
        glyph_ranges: FontGlyphRanges::from_slice(&[0x2022, 0x2022, 0x2300, 0x2300, 0]),
        ..content.clone()
    };
    install_primary_and_sketch_fonts(context, base_pixels, (&base_chrome, &content, &symbols));
    install_chrome_variant_fonts(context, scale, base_pixels, &base_chrome, &chrome_ranges);
}

fn plain_font_config(size_pixels: f32) -> FontConfig {
    FontConfig {
        size_pixels,
        oversample_h: 1,
        oversample_v: 1,
        pixel_snap_h: true,
        ..Default::default()
    }
}

fn ttf_source(data: &'static [u8], size_pixels: f32, config: FontConfig) -> FontSource<'static> {
    FontSource::TtfData {
        data,
        size_pixels,
        config: Some(config),
    }
}

fn install_primary_and_sketch_fonts(
    context: &mut Context,
    px: f32,
    (base_chrome, content, symbols): (&FontConfig, &FontConfig, &FontConfig),
) {
    let fonts = context.fonts();
    // Slot 0: Primary UI (Inter Regular 400)
    fonts.add_font(&[
        ttf_source(INTER_REGULAR, px, base_chrome.clone()),
        ui_symbol_fallback(px),
        sketch_symbols(symbols.clone()),
    ]);
    // Slots 1..=4: Sketch content faces (Liberation Sans Regular/Bold/Italic/BoldItalic)
    for face in SKETCH_CONTENT_FACES {
        add_sketch_font(fonts, face, px, content, symbols);
    }
    // Slot 5: Numeric / parameter value face (JetBrains Mono Medium 500)
    add_sketch_font(fonts, NUMERIC_FACE, px, base_chrome, symbols);
}

fn add_sketch_font(
    fonts: &mut imgui::FontAtlas,
    face: &'static [u8],
    px: f32,
    cfg: &FontConfig,
    symbols: &FontConfig,
) {
    fonts.add_font(&[
        ttf_source(face, px, cfg.clone()),
        sketch_symbols(symbols.clone()),
    ]);
}

fn install_chrome_variant_fonts(
    context: &mut Context,
    scale: f32,
    px: f32,
    base_chrome: &FontConfig,
    ranges: &FontGlyphRanges,
) {
    let cfg = |pt: f32| chrome_font_config(pt * scale, ranges.clone());
    // Slot 6: Ribbon group caption (Inter Medium 500, 10px)
    add_ui_font(context, INTER_MEDIUM, 10. * scale, cfg(10.));
    // Slot 7: Status & key-tip micro monospace (JetBrains Mono Medium 500, 11px min)
    add_single_font(context, NUMERIC_FACE, 11. * scale, cfg(11.));
    // Slot 8: Inter Medium 500 (active tabs, buttons, filenames)
    add_ui_font(context, INTER_MEDIUM, px, base_chrome.clone());
    install_heading_fonts(context, scale, px, base_chrome, ranges);
}

fn install_heading_fonts(
    context: &mut Context,
    scale: f32,
    px: f32,
    base_chrome: &FontConfig,
    ranges: &FontGlyphRanges,
) {
    // Slot 9: Inter SemiBold 600 (section headings, breadcrumbs)
    add_ui_font(context, INTER_SEMIBOLD, px, base_chrome.clone());
    // Slot 10: Inter SemiBold 600 14px (dialog titles)
    let title_cfg = chrome_font_config(14. * scale, ranges.clone());
    add_ui_font(context, INTER_SEMIBOLD, 14. * scale, title_cfg);
    // Slot 11: Inter SemiBold 600 20px (Home display heading)
    let display = plain_font_config(20. * scale);
    add_single_font(context, INTER_SEMIBOLD, 20. * scale, display);
}

fn add_single_font(context: &mut Context, face: &'static [u8], px: f32, cfg: FontConfig) {
    context.fonts().add_font(&[ttf_source(face, px, cfg)]);
}

fn add_ui_font(context: &mut Context, face: &'static [u8], px: f32, cfg: FontConfig) {
    context
        .fonts()
        .add_font(&[ttf_source(face, px, cfg), ui_symbol_fallback(px)]);
}

fn sketch_symbols(config: FontConfig) -> FontSource<'static> {
    FontSource::TtfData {
        data: include_bytes!("../assets/fonts/OblikovatiSketchSymbols.ttf"),
        size_pixels: config.size_pixels,
        config: Some(config),
    }
}

/// Pick the editor face, for example `sketch_content_font(ui, true, true)` for Bold Italic.
pub(crate) fn sketch_content_font(ui: &Ui, bold: bool, italic: bool) -> Option<FontId> {
    // Atlas installation adds the chrome face first, then the four content faces in this order.
    let index = 1 + usize::from(bold) + 2 * usize::from(italic);
    ui.fonts().fonts().get(index).copied()
}

pub(crate) fn numeric_font(ui: &Ui) -> Option<imgui::FontStackToken<'_>> {
    ui.fonts().fonts().get(5).map(|font| ui.push_font(*font))
}

pub(crate) fn group_caption_font(ui: &Ui) -> Option<imgui::FontStackToken<'_>> {
    ui.fonts().fonts().get(6).map(|font| ui.push_font(*font))
}

pub(crate) fn mono_micro_font(ui: &Ui) -> Option<imgui::FontStackToken<'_>> {
    ui.fonts().fonts().get(7).map(|font| ui.push_font(*font))
}

pub(crate) fn ui_medium_font(ui: &Ui) -> Option<imgui::FontStackToken<'_>> {
    ui.fonts().fonts().get(8).map(|font| ui.push_font(*font))
}

pub(crate) fn ui_semibold_font(ui: &Ui) -> Option<imgui::FontStackToken<'_>> {
    ui.fonts().fonts().get(9).map(|font| ui.push_font(*font))
}

pub(crate) fn dialog_title_font(ui: &Ui) -> Option<imgui::FontStackToken<'_>> {
    ui.fonts().fonts().get(10).map(|font| ui.push_font(*font))
}

pub(crate) fn display_font(ui: &Ui) -> Option<imgui::FontStackToken<'_>> {
    ui.fonts().fonts().get(11).map(|font| ui.push_font(*font))
}

#[derive(Default)]
pub(crate) struct GuiScalePreferences {
    open: crate::dockable_lifecycle::DockableState,
    part_draft: crate::part_options_ui::PartOptionsDraft,
    prompts_draft: crate::prompts_options_ui::PromptsOptionsDraft,
    #[cfg(test)]
    pub(crate) scale_200_bounds: Option<[[f32; 2]; 2]>,
}
impl DockableWindow for GuiScalePreferences {}
impl GuiScalePreferences {
    pub(crate) fn register_dockable(
        &self,
        registry: &mut crate::dockable_lifecycle::DockRegistry,
    ) -> Result<(), String> {
        registry.register::<Self>("Application Options", &self.open)
    }
    /// Open the scale panel; example: the File menu's Options entry.
    pub(crate) fn request(&mut self) {
        self.open.set_open(true);
    }
    pub(crate) fn validate_constraint_settings(
        &self,
        _action: &GuiShellAction,
    ) -> Result<(), String> {
        Ok(())
    }
    pub(crate) fn acknowledge_constraint_settings(
        &mut self,
        _action: &GuiShellAction,
        _active_document: Option<u64>,
        _result: Result<(), String>,
    ) {
    }
    pub(crate) fn sync_before_docking(&mut self, _state: &GuiCommandState, _home_active: bool) {}
    pub(crate) fn panel(
        &mut self,
        ui: &Ui,
        state: &GuiCommandState,
        actions: &mut Vec<GuiShellAction>,
        _home: bool,
        _icons: &crate::icons::GuiRibbonIcons,
    ) {
        let Some(options) = state.ui_scale.filter(|_| self.open.is_open()) else {
            return self.clear_drafts();
        };
        preference_geometry(ui);
        let mut open = self.open.is_open();
        let close = Self::dockable_window(ui, "Application Options", &mut open)
            .without_scroll()
            .build(|| self.draw_options_contents(ui, state, options, actions));
        if close.unwrap_or(false) || !open {
            self.close_options();
        }
    }

    fn close_options(&mut self) {
        self.open.set_open(false);
        self.clear_drafts();
    }

    fn clear_drafts(&mut self) {
        self.part_draft.clear();
        self.prompts_draft.clear();
    }

    fn draw_options_contents(
        &mut self,
        ui: &Ui,
        state: &GuiCommandState,
        options: UiScaleOptions,
        actions: &mut Vec<GuiShellAction>,
    ) -> bool {
        self.draw_options_body(ui, state, options, actions);
        ui.separator();
        ui.dummy([0., 2.]);
        let closed = self.draw_options_footer(ui, state, actions);
        let esc = ui
            .is_window_focused_with_flags(imgui::WindowFocusedFlags::ROOT_AND_CHILD_WINDOWS)
            && ui.is_key_pressed_no_repeat(imgui::Key::Escape);
        closed || esc
    }

    fn draw_options_body(
        &mut self,
        ui: &Ui,
        state: &GuiCommandState,
        options: UiScaleOptions,
        actions: &mut Vec<GuiShellAction>,
    ) {
        let flags = imgui::WindowFlags::empty();
        let body = crate::widget_abi::child_region(
            ui,
            "##application-options-body",
            [0., -48.],
            0.,
            flags,
        );
        if body.visible {
            self.draw_options_body_items(ui, state, options, actions);
        }
    }

    fn draw_options_body_items(
        &mut self,
        ui: &Ui,
        state: &GuiCommandState,
        options: UiScaleOptions,
        actions: &mut Vec<GuiShellAction>,
    ) {
        draw_options_heading(ui, "UI");
        ui.colored_text(crate::theme::text_secondary(ui), "Text size");
        scale_choices(
            ui,
            options,
            actions,
            #[cfg(test)]
            &mut self.scale_200_bounds,
        );
        self.part_draft.draw(ui, state.part_options);
        self.prompts_draft.draw(ui, state.prompts);
    }

    fn draw_options_footer(
        &mut self,
        ui: &Ui,
        state: &GuiCommandState,
        actions: &mut Vec<GuiShellAction>,
    ) -> bool {
        let dirty = self.part_draft.has_changes(state.part_options)
            || self.prompts_draft.has_changes(state.prompts);
        let conflict = self.part_draft.has_conflict(state.part_options);
        let mut close = false;
        if crate::theme::property_accept(ui, !conflict) {
            self.apply_drafts(state, actions);
            close = true;
        }
        self.draw_apply_button(ui, state, actions, !dirty || conflict);
        close || self.draw_dismiss_button(ui, dirty)
    }

    fn apply_drafts(&mut self, state: &GuiCommandState, actions: &mut Vec<GuiShellAction>) {
        self.part_draft.apply(state.part_options, actions);
        self.prompts_draft.apply(state.prompts, actions);
    }

    fn draw_apply_button(
        &mut self,
        ui: &Ui,
        state: &GuiCommandState,
        actions: &mut Vec<GuiShellAction>,
        disabled: bool,
    ) {
        ui.same_line_with_spacing(0., 6.);
        let _disabled = ui.begin_disabled(disabled);
        if crate::theme::secondary_button(ui, "Apply", [68., 28.]) {
            self.apply_drafts(state, actions);
        }
    }

    fn draw_dismiss_button(&mut self, ui: &Ui, dirty: bool) -> bool {
        ui.same_line_with_spacing(0., 6.);
        let dismiss = if dirty {
            crate::theme::property_cancel(ui)
        } else {
            crate::theme::secondary_button(ui, "Close", [68., 28.])
        };
        if dismiss {
            self.clear_drafts();
        }
        dismiss
    }
}
fn preference_geometry(ui: &Ui) {
    let [width, height] = ui.io().display_size;
    let size = [
        (width - 32.).clamp(1., 420.),
        (height - 32.).clamp(1., 660.),
    ];
    GuiScalePreferences::fit_dockable(
        ui,
        "Application Options",
        [(width - size[0]) * 0.5, (height - size[1]) * 0.5],
        size,
    );
}
fn draw_options_heading(ui: &Ui, title: &str) {
    {
        let _semi = ui_semibold_font(ui);
        ui.plain_text(title);
    }
    ui.separator();
}
fn scale_choices(
    ui: &Ui,
    options: UiScaleOptions,
    actions: &mut Vec<GuiShellAction>,
    #[cfg(test)] scale_200_bounds: &mut Option<[[f32; 2]; 2]>,
) {
    if ui.radio_row("Automatic", options.saved_font().is_none()) {
        actions.push(GuiShellAction::SetUiScale(options.with_automatic_font()));
    }
    for percent in [75_u16, 100, 125, 150, 175, 200] {
        scale_percent_row(
            ui,
            options,
            percent,
            actions,
            #[cfg(test)]
            scale_200_bounds,
        );
    }
}

fn scale_percent_row(
    ui: &Ui,
    options: UiScaleOptions,
    percent: u16,
    actions: &mut Vec<GuiShellAction>,
    #[cfg(test)] scale_200_bounds: &mut Option<[[f32; 2]; 2]>,
) {
    let scale = f32::from(percent) / 100.;
    let chosen = ui.radio_row(format!("{percent}%"), options.saved_font() == Some(scale));
    #[cfg(test)]
    if percent == 200 {
        *scale_200_bounds = Some([ui.item_rect_min(), ui.item_rect_max()]);
    }
    if chosen && let Ok(updated) = UiScaleOptions::new(scale, options.icon()) {
        actions.push(GuiShellAction::SetUiScale(updated));
    }
}

#[cfg(test)]
#[path = "ui_scale_tests.rs"]
mod glyph_tests;
