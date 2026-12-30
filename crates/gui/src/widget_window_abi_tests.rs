// SPDX-License-Identifier: GPL-2.0-only
//! The application behind a modal window shows its own colors while the window asks for it (#4429).

use super::ModalVeil;
use imgui::StyleColor::ModalWindowDimBg;

#[test]
fn the_veil_goes_away_and_the_color_of_the_theme_comes_back() {
    let mut context = crate::test_context::create();
    context.io_mut().display_size = [640., 480.];
    context.fonts().build_rgba32_texture();
    let theme = context.style()[ModalWindowDimBg];
    assert_ne!(theme, [0.; 4], "a theme without a veil has nothing to test");
    let mut veil = ModalVeil::default();
    for is_lifted in [true, true, false, false] {
        veil.lift(context.frame(), is_lifted);
        context.render();
        let wanted = if is_lifted { [0.; 4] } else { theme };
        assert_eq!(context.style()[ModalWindowDimBg], wanted);
    }
    // A new theme brings its own color while the window is open.
    let next = [0.1, 0.2, 0.3, 0.4];
    veil.lift(context.frame(), true);
    context.render();
    context.style_mut()[ModalWindowDimBg] = next;
    for is_lifted in [true, false] {
        veil.lift(context.frame(), is_lifted);
        context.render();
    }
    assert_eq!(context.style()[ModalWindowDimBg], next);
}
