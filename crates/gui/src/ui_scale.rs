// SPDX-License-Identifier: GPL-2.0-only
use crate::{GuiAtlas, GuiFrameRequest};
use imgui::{Context, FontConfig, FontGlyphRanges, FontId, FontSource, TextureId, Ui};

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

#[cfg(test)]
#[path = "ui_scale_tests.rs"]
mod glyph_tests;
