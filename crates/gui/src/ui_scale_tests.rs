// SPDX-License-Identifier: GPL-2.0-only
//! Verify that bundled chrome and status bar fonts expose common Unicode symbols.

use super::*;

#[test]
fn chrome_fonts_contain_common_status_and_unicode_glyphs() {
    let mut ctx = crate::test_context::create();
    ctx.io_mut().display_size = [1280., 720.];
    let _atlas = rebuild_font_atlas(&mut ctx, 1.0);
    let fonts = ctx.fonts().fonts();
    let primary = fonts[0];
    let mono_micro = fonts[7];
    let ui = ctx.frame();
    // Verify primary UI font (status bar prompt, chrome, add-ins) has real glyphs, not '?'.
    for ch in [
        '•', '·', '—', '–', '…', '●', '○', '✓', '✗', '°', '±', '×', '→', '←', '−', '≠', '≤', '≥',
        '⚠', '⌀',
    ] {
        let _token = ui.push_font(primary);
        assert!(
            crate::widget_abi::current_font_has_glyph(ui, ch),
            "primary UI font missing glyph U+{:04X} ({ch})",
            ch as u32
        );
    }
    // Verify mono micro font (status bar telemetry) also has common punctuation and symbols.
    for ch in ['•', '·', '—', '–', '…', '●', '✓', '°', '±', '×', '→', '≠'] {
        let _token = ui.push_font(mono_micro);
        assert!(
            crate::widget_abi::current_font_has_glyph(ui, ch),
            "mono micro font missing glyph U+{:04X} ({ch})",
            ch as u32
        );
    }
}
