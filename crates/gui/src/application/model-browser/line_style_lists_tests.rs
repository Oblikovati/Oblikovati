// SPDX-License-Identifier: GPL-2.0-only
//! The lists of a line style, without a host.
use super::*;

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
fn a_type_from_a_file_shows_its_name() {
    assert_eq!(type_label(None), DEFAULT);
    assert_eq!(type_label(Some("dashed")), "Dashed");
    assert_eq!(type_label(Some("BORDER")), "BORDER");
}

#[test]
fn a_sample_shows_the_strokes_of_its_type() {
    assert_eq!(drawn_parts(&[SAMPLE_WIDTH, 0.]), [[0., SAMPLE_WIDTH]]);
    let dashes = drawn_parts(&[40., 10.]);
    assert_eq!(dashes, [[0., 40.], [50., SAMPLE_WIDTH]]);
}

#[test]
fn a_choice_ends_the_difference_of_the_selected_lines() {
    let varies = GuiStyleVaries {
        color: true,
        line_type: true,
        weight: true,
    };
    let mut lists = StyleLists::new(GuiSketchLineStyle::default(), varies);
    lists.set_color(None);
    lists.set_line_type(Some("Dashed"));
    lists.set_weight(Some(0.61));
    assert_eq!(lists.varies, GuiStyleVaries::default());
    assert_eq!(lists.style.line_type.as_deref(), Some("Dashed"));
}

/// Draw one frame with a list that opens in the first frame; the result is the answer to Escape.
fn frame(ctx: &mut imgui::Context, escape: &mut ListEscape, [open, press]: [bool; 2]) -> bool {
    ctx.io_mut().add_key_event(Key::Escape, press);
    let ui = ctx.new_frame();
    let mut closes = false;
    // A new focus in a later frame would close the list.
    ui.window("lists").focused(open).build(|| {
        if open {
            ui.open_popup("list");
        }
        ui.popup("list", || ui.text("row"));
        closes = escape.closes_window(ui);
    });
    ctx.render();
    closes
}

#[test]
fn the_first_escape_closes_the_list_and_the_second_one_the_window() {
    let mut ctx = crate::test_context::create();
    ctx.io_mut().display_size = [800., 600.];
    ctx.io_mut().config_flags |= imgui::ConfigFlags::NAV_ENABLE_KEYBOARD;
    ctx.fonts().build_rgba32_texture();
    let mut escape = ListEscape::default();
    let presses = [
        [true, false],
        [false, false],
        [false, true],
        [false, false],
        [false, true],
    ];
    let closed = presses.map(|press| frame(&mut ctx, &mut escape, press));
    assert_eq!(closed, [false, false, false, false, true]);
}
