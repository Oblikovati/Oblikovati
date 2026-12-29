// SPDX-License-Identifier: GPL-2.0-only
//! Text and controls in a narrow row.

use super::{elided, field_width};

#[test]
fn text_and_fields_stay_in_the_room() {
    let mut context = crate::test_context::create();
    context.set_ini_filename(None);
    context.io_mut().display_size = [1280., 720.];
    context.fonts().build_rgba32_texture();
    let ui = context.frame();
    assert_eq!(elided(ui, "Brass", 500.), "Brass");
    let short = elided(ui, "Oblikovati Material Library", 80.);
    assert!(short.ends_with("..."), "{short}");
    assert!(ui.calc_text_size(&short)[0] <= 80.5, "{short}");
    let _panel = ui
        .window("panel")
        .size([200., 90.], imgui::Condition::Always)
        .begin();
    let field = field_width(ui, 210., 50.);
    assert!((60. ..150.).contains(&field), "{field}");
    assert!((field_width(ui, 90., 50.) - 90.).abs() < 0.1);
}
