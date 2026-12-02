// SPDX-License-Identifier: GPL-2.0-only
//! Step bindings for Sketch Text scenarios `text-19`, `text-20`, `text-23`, and `text-37`.
use super::*;
use oblikovati_api::types::{Color, OVERRIDE_COLOR_SOURCE, SketchTextRun};
use text_format_choices::{choose_font, choose_format, glyph_pixels};
use text_fraction::{assert_stacked, replace_with_fraction, stack_selected_fraction};

const BLUE: [u8; 3] = [0, 128, 255];

// --- text-19 Accept underline, color and width formatting ---

#[given("the selected Text preview and its formatting controls")]
#[given("the user entered lowercase ab in Format Text, selected the content and left width at 100")]
fn text19_open_selected_preview(world: &mut ApplicationWorld) {
    start_text_from_part(world);
    open_editor(world, [900, 580]);
    type_content(world, b'a');
    x11_input::press_keysym(u32::from(b'b'));
    world.pump(Vec::new());
    focus_content(world);
    x11_input::press_control_a();
    world.pump(Vec::new());
    world.observed_counts = vec![100];
}

#[when("the user enables Underline and open Color")]
fn text19_enable_underline_open_color(world: &mut ApplicationWorld) {
    click_editor_button(world, "Underline");
    let draft = world.state().sketch_text.unwrap();
    let [run] = draft.formatting.runs.as_deref().unwrap() else {
        panic!("expected one underlined run");
    };
    assert!(run.underline);
    focus_content(world);
    x11_input::press_control_a();
    world.pump(Vec::new());
    click_editor_button(world, "Color");
    world.expect_text("Basic colors");
}

#[when("the user selects a blue basic swatch and accept Color")]
fn text19_choose_blue_and_accept_color(world: &mut ApplicationWorld) {
    let swatch = blue_swatch_pixel(world);
    x11_input::click(swatch);
    world.pump(Vec::new());
    let confirm = world.run("OK").center();
    x11_input::click(diagnostics::pointer_pixels(confirm));
    world.pump(Vec::new());
    world.expect_no_text("Basic colors");
}

#[then("Format Text shows a blue swatch")]
fn text19_blue_swatch_shown(world: &mut ApplicationWorld) {
    let draft = world.state().sketch_text.unwrap();
    let color = oblikovati_model::sketch::uniform_sketch_text_color(
        &draft.content,
        draft.formatting.runs.as_deref().unwrap_or_default(),
    )
    .flatten()
    .expect("expected uniform blue color");
    assert_eq!([color.r, color.g, color.b], BLUE);
    let [r, g, b, _] = world.pixel_left_of("Color");
    assert!(b > r && b > g, "expected blue swatch, got RGB {r},{g},{b}");
}

#[when("the user replaces width 100 with separately entered digits 5 and 0 and press Tab")]
fn text19_replace_width_with_50(world: &mut ApplicationWorld) {
    world.sketch_baseline = Some(super::super::super::capture_framebuffer(
        &mut world.app().window.native,
    ));
    text_fraction::set_fraction_width(world, b"50");
}

#[then("width is 50 and the preview changes")]
fn text19_width_50_preview_changed(world: &mut ApplicationWorld) {
    let draft = world.state().sketch_text.unwrap();
    let width = oblikovati_model::sketch::uniform_sketch_text_width(
        &draft.content,
        draft.formatting.runs.as_deref().unwrap_or_default(),
    );
    assert_eq!(width, Some(50.));
    world.run_in_window("Format Text", "50");
    assert_ne!(
        glyph_pixels(world),
        text_format_choices::glyph_region(world.sketch_baseline.as_ref().unwrap())
    );
}

#[when("the user accepts Format Text")]
fn accept_format_text_dialog(world: &mut ApplicationWorld) {
    click_editor_button(world, "OK");
    if !world.state().sketch_at_ready {
        x11_input::press_escape();
        world.pump(Vec::new());
    }
}

#[then("blue underlined characters remain on canvas")]
fn text19_blue_underlined_remain(world: &mut ApplicationWorld) {
    world.expect_ready();
    let geometry = world.edited_geometry();
    let [text] = geometry.texts() else {
        panic!("expected one committed blue underlined text");
    };
    let [run] = text.style.formatting_runs.as_deref().unwrap() else {
        panic!("expected one formatting run");
    };
    assert!(run.underline);
    let color = run.color.as_deref().unwrap();
    assert_eq!([color.r, color.g, color.b], BLUE);
}

// --- text-20 Inspect actual formatting after saved document reopening ---

#[given("the formatted Text and model-value Text were finished and saved")]
#[given("the user accepts the formatting, finishes Sketch2 and saves the disposable document")]
fn text20_create_and_save_part6(world: &mut ApplicationWorld) {
    setup_two_text_sketch2(world);
    world.finish_sketch();
    x11_input::press_control_letter(b's');
    world.pump(Vec::new());
    let path = world.accept_save_as();
    world.saved_path = Some(path);
}

#[when("the user closes Part6, reopen it and edit Sketch2 in the same application session")]
#[when(
    "the user closes the disposable document, reopens it and edits Sketch2 in the same application session"
)]
fn text20_close_reopen_edit_sketch2(world: &mut ApplicationWorld) {
    let document = world.active_id();
    world.close_active_tab();
    assert!(!world.document_is_open(document));
    let path = world.saved_path.clone().unwrap();
    world.reopen_through_dialog(&path);
    world.expect_text("Sketch2");
    text_expanded_reopen::open_sketch_two_editor(world);
}

#[then("both text objects remain and the sketch shows 38 dimensions needed")]
fn text20_both_remain_with_38_dof(world: &mut ApplicationWorld) {
    assert_eq!(world.edited_geometry().texts().len(), 2);
    assert_eq!(world.dimensions_needed(), 38);
    world.expect_dimensions_needed(38);
}

#[when("the user reopens the blue Text editor and observe its settled state")]
fn text20_reopen_blue_text(world: &mut ApplicationWorld) {
    text_edit::open_accepted_text(world, 0);
}

#[then("height is 6.10 mm, width is 50 and the color swatch is blue")]
fn text20_height_width_color(world: &mut ApplicationWorld) {
    let draft = world.state().sketch_text.unwrap();
    assert_eq!(draft.height_mm, "6.10");
    let runs = draft.formatting.runs.as_deref().unwrap_or_default();
    assert_eq!(
        oblikovati_model::sketch::uniform_sketch_text_width(&draft.content, runs),
        Some(50.)
    );
    let color = oblikovati_model::sketch::uniform_sketch_text_color(&draft.content, runs)
        .flatten()
        .unwrap();
    assert_eq!([color.r, color.g, color.b], BLUE);
    world.run_in_window("Format Text", "6.10");
    world.run_in_window("Format Text", "50");
}

#[then("Bold, Italic and Underline are highlighted")]
fn text20_bold_italic_underline(world: &mut ApplicationWorld) {
    let draft = world.state().sketch_text.unwrap();
    let [run] = draft.formatting.runs.as_deref().unwrap() else {
        panic!("expected one uniform run");
    };
    assert!(run.bold && run.italic && run.underline);
}

#[then("the font field shows Tahoma rather than the earlier Arial preview")]
fn text20_font_is_tahoma(world: &mut ApplicationWorld) {
    let draft = world.state().sketch_text.unwrap();
    assert_eq!(draft.family, text_cancel_defaults::TAHOMA);
    world.run_in_window("Format Text", text_cancel_defaults::TAHOMA);
}

#[then("the saved text remains")]
fn text20_saved_text_remains(world: &mut ApplicationWorld) {
    world.expect_ready();
    assert_eq!(
        &world.edited_geometry(),
        world.text_creation_baseline.as_ref().unwrap()
    );
}

// --- text-23 Cancel the combined paragraph and symbol edits ---

#[given("alignment, spacing, numbering and diameter insertion are only previewed")]
#[given("those paragraph and symbol edits have not been accepted")]
fn text23_preview_paragraph_and_symbol(world: &mut ApplicationWorld) {
    setup_two_text_sketch2(world);
    text_edit::open_accepted_text(world, 0);
    focus_content(world);
    x11_input::press_control_a();
    world.pump(Vec::new());
    choose_format(world, "Left", "Center");
    choose_format(world, "Baseline", "Middle");
    choose_format(world, "Single", "Double");
    choose_format(world, "Numbering", "Numeric");
    focus_content(world);
    x11_input::press_keysym(0xff57);
    world.pump(Vec::new());
    choose_format(world, "Symbols", "Diameter");
    assert!(world.state().sketch_text.unwrap().content.contains('⌀'));
}

#[when("the user clicks Cancel in Format Text")]
fn text23_click_cancel(world: &mut ApplicationWorld) {
    click_editor_button(world, "Cancel");
}

#[then("the saved unnumbered character content and placement return")]
fn text23_saved_content_returns(world: &mut ApplicationWorld) {
    world.expect_ready();
    assert_eq!(
        &world.edited_geometry(),
        world.text_creation_baseline.as_ref().unwrap()
    );
    assert_eq!(world.edited_geometry().texts()[0].style.content, "ab");
}

#[then("the blue underline and linked 10.000 remain")]
fn text23_blue_underline_and_linked_remain(world: &mut ApplicationWorld) {
    let geometry = world.edited_geometry();
    let run = &geometry.texts()[0]
        .style
        .formatting_runs
        .as_deref()
        .unwrap()[0];
    assert!(run.underline);
    let color = run.color.as_deref().unwrap();
    assert_eq!([color.r, color.g, color.b], BLUE);
    assert_eq!(
        text_expanded_reopen::reopened_scene_text(world)[1],
        "10.000"
    );
}

// (`Ready shows 38 dimensions needed` is handled by `spline-control-vertex/move_steps.rs`)

// --- text-37 Reject zero height and cancel the edit ---

#[given("the existing fraction editor shows height 6.10 mm")]
#[given("the fraction editor shows height 6.10 mm")]
fn text37_open_fraction_height_610(world: &mut ApplicationWorld) {
    text_fraction::open_blue_text_with_freedoms(world, 47);
    replace_with_fraction(world);
    stack_selected_fraction(world);
    choose_font(world, "Arial");
    choose_format(world, "Choose height", "6.10 mm");
    click_editor_button(world, "OK");
    world.text_creation_baseline = Some(world.edited_geometry());
    text_edit::open_existing(world);
    assert_eq!(world.state().sketch_text.unwrap().height_mm, "6.10");
    world.run_in_window("Format Text", "6.10");
}

#[when("the user selects height, enter 0, and press Tab")]
fn text37_enter_zero_height(world: &mut ApplicationWorld) {
    focus_height_input(world);
    x11_input::press_control_a();
    world.pump(Vec::new());
    x11_input::press_keysym(u32::from(b'0'));
    world.pump(Vec::new());
    x11_input::press_keysym(0xff09);
    world.pump(Vec::new());
}

#[then("the application requests a size greater than .01 mm")]
fn text37_height_warning_shown(world: &mut ApplicationWorld) {
    world.expect_text("Text Height");
    world.expect_text("0.01 mm");
}

#[when("the user acknowledges the message, enter 6, and press Tab")]
fn text37_acknowledge_and_enter_6(world: &mut ApplicationWorld) {
    let ok = world.run_in_window("Text Height", "OK").center();
    x11_input::click(diagnostics::pointer_pixels(ok));
    world.pump(Vec::new());
    world.expect_no_text("Text Height");
    x11_input::press_keysym(u32::from(b'6'));
    world.pump(Vec::new());
    x11_input::press_keysym(0xff09);
    world.pump(Vec::new());
    choose_format(world, "Choose height", "6.10 mm");
}

#[then("the height display returns to 6.10 mm")]
fn text37_height_is_610(world: &mut ApplicationWorld) {
    assert_eq!(world.state().sketch_text.unwrap().height_mm, "6.10");
    world.run_in_window("Format Text", "6.10");
}

#[then("the font field shows Arial")]
fn text37_font_is_arial(world: &mut ApplicationWorld) {
    assert_eq!(world.state().sketch_text.unwrap().family, "Arial");
    world.run_in_window("Format Text", "Arial");
}

#[then("the fraction remains and Ready shows 47 dimensions needed")]
fn text37_fraction_remains_47_dof(world: &mut ApplicationWorld) {
    world.expect_ready();
    assert_eq!(world.dimensions_needed(), 47);
    world.expect_dimensions_needed(47);
    let geometry = world.edited_geometry();
    assert_eq!(&geometry, world.text_creation_baseline.as_ref().unwrap());
    assert_stacked(&geometry.texts()[0].style);
}

// --- Shared helpers ---

fn setup_two_text_sketch2(world: &mut ApplicationWorld) {
    use oblikovati_api::{
        client::Client,
        types::{
            SKETCH_TEXT_FIELD_MODEL_PARAMETER, SKETCH_TEXT_FIELD_PLACEHOLDER, SketchTextField,
        },
        wire::AddTextArgs,
    };
    world.add_part();
    world.add_finished_sketch();
    world.start_sketch();
    super::super::super::sketch::dimension_label_overlap::place_midpoint_dimensions(world, "10");
    let ab_anchor = world.sketch_point_of([880, 560]).to_vec();
    let linked_anchor = world.sketch_point_of([1100, 680]).to_vec();
    let blue_ab = AddTextArgs {
        sketch_index: 1,
        anchor: Some(ab_anchor),
        text: "ab".into(),
        font: text_cancel_defaults::TAHOMA.into(),
        height: "6.10 mm".into(),
        formatting_runs: Some(vec![SketchTextRun {
            start: 0,
            end: 2,
            bold: true,
            italic: true,
            underline: true,
            width_percent: Some(Box::new(50.)),
            color: Some(Box::new(Color {
                r: BLUE[0],
                g: BLUE[1],
                b: BLUE[2],
                opacity: 1.,
                source: OVERRIDE_COLOR_SOURCE,
            })),
            ..Default::default()
        }]),
        ..Default::default()
    };
    let linked = AddTextArgs {
        sketch_index: 1,
        anchor: Some(linked_anchor),
        text: SKETCH_TEXT_FIELD_PLACEHOLDER.into(),
        font: text_cancel_defaults::TAHOMA.into(),
        height: "3.05 mm".into(),
        linked_fields: Some(vec![SketchTextField {
            at: 0,
            kind: SKETCH_TEXT_FIELD_MODEL_PARAMETER,
            parameter: "d0".into(),
            precision: None,
        }]),
        ..Default::default()
    };
    let client = Client::new(world.app().owner.document_host());
    client.sketch().add_text(&blue_ab).unwrap();
    client.sketch().add_text(&linked).unwrap();
    world.pump(Vec::new());
    world.seed_dimensions_needed(38);
    world.text_creation_baseline = Some(world.edited_geometry());
}

fn focus_height_input(world: &mut ApplicationWorld) {
    let label = world.run_in_window("Format Text", "Height(mm)").clone();
    let x = label.minimum[0] - 40.;
    let y = label.center()[1];
    x11_input::click(diagnostics::pointer_pixels([x, y]));
    world.pump(Vec::new());
}

fn blue_swatch_pixel(world: &mut ApplicationWorld) -> [i32; 2] {
    let capture = super::super::super::capture_framebuffer(&mut world.app().window.native);
    let [x, _] = diagnostics::window_geometry("Color")
        .unwrap()
        .0
        .map(|v| v as usize);
    let top = world.run("Basic colors").maximum[1] as usize;
    let bottom = world.run("Custom colors").minimum[1] as usize;
    let stride = capture.extent[0] as usize;
    for row in top..bottom {
        for column in x..x + 230 {
            let start = (row * stride + column) * 4;
            if capture.rgba[start..start + 3] == BLUE {
                return [column as i32 + 3, row as i32 + 3];
            }
        }
    }
    panic!("expected the blue basic swatch in the Color dialog");
}
